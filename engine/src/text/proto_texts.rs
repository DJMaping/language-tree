//! js/engine/text/proto-texts.js: a short text in a proto-language and as each living daughter says it, with what
//! became of each word. The texts are `proto_texts_data.json` (scripts/engine-parity/gen-sign-data.mjs). `say` is the
//! translator, a callback whose answer is its JSON (`{sentences, missing}`); an Err is a throw.
use crate::js::{slice16, JsStr};
use crate::phonology::romanise::Romanisation;
use crate::types::{truthy, Entry};
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

fn data() -> &'static Value {
    static D: OnceLock<Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("proto_texts_data.json")).expect("proto_texts_data.json"))
}
/// `SHORT_TEXTS`
pub fn short_texts() -> &'static Vec<Value> { data()["SHORT_TEXTS"].as_array().unwrap() }
/// `LONG_TEXTS`
pub fn long_texts() -> &'static Vec<Value> { data()["LONG_TEXTS"].as_array().unwrap() }

/// What proto-texts reads of a state: its entries and its spelling.
pub struct PtState<'a> { pub entries: &'a [Entry], pub romanisation: &'a Romanisation }

fn live<'a>(st: &PtState<'a>) -> Vec<(usize, &'a Entry)> {
    st.entries.iter().enumerate().filter(|(_, e)| !e.retired() && !truthy(e.get("paradigm")) && !e.form.is_empty()).collect()
}

/// The proto's concepts in a translation (indices into its entries): one per inherited content word.
fn concepts_of(proto: &PtState, sentences: &[Value]) -> Vec<usize> {
    let mut seen: Vec<String> = vec![];
    let mut out = vec![];
    for s in sentences {
        let words = match s.get("words").filter(|w| truthy(Some(w))).and_then(|w| w.as_array()) { Some(w) => w, None => continue };
        for w in words {
            let eid = match w.get("entryId") { Some(v) if truthy(Some(v)) => v.clone(), _ => continue };
            let key = crate::js::stringify(&eid);
            if seen.contains(&key) { continue; }
            let i = match proto.entries.iter().position(|x| eid.as_str() == Some(x.id.as_str())) { Some(i) => i, None => continue };
            let e = &proto.entries[i];
            if !["n", "v", "adj", "adv"].contains(&e.pos.as_str()) || e.gloss == "be" { continue; }
            seen.push(key);
            out.push(i);
        }
    }
    out
}

fn year_text(y: &Value) -> String {
    let n = y.as_f64().unwrap_or(f64::NAN);
    if n < 0.0 { format!("{} BFA", crate::js::num_to_string(-n)) } else { format!("{} AFA", y.js_str()) }
}

/// `fateOf(protoState, st, e)`: `{concept, proto, now, status, shifted, text}`.
pub fn fate_of(proto: &PtState, st: &PtState, e: &Entry) -> Value {
    let proto_said = json!({"ipa": e.ipa, "spelling": proto.romanisation.spell(&e.form)});
    let pool = live(st);
    let cur = pool.iter().find(|(_, x)| x.gloss == e.gloss && x.core).or_else(|| pool.iter().find(|(_, x)| x.gloss == e.gloss)).copied();
    let inherited = st.entries.iter().position(|x| x.id == e.id);
    let mut status = "lost";
    let mut shifted: Option<String> = None;
    let mut text: String;
    if let Some(ii) = inherited {
        if Some(ii) != cur.map(|c| c.0) {
            let inh = &st.entries[ii];
            if inh.retired() || inh.gloss.contains("archaic") { shifted = Some("the old word is archaic, found only in old texts".into()); }
            else if inh.gloss != e.gloss { shifted = Some(format!("the old word survives, now meaning \"{}\"", inh.gloss)); }
        }
    }
    let out = |now: Value, status: &str, shifted: &Option<String>, text: String| {
        let mut o = Map::new();
        o.insert("concept".into(), json!(e.gloss));
        o.insert("proto".into(), proto_said.clone());
        o.insert("now".into(), now);
        o.insert("status".into(), json!(status));
        o.insert("shifted".into(), shifted.as_ref().map_or(Value::Null, |s| json!(s)));
        o.insert("text".into(), json!(text));
        Value::Object(o)
    };
    let cur = match cur {
        Some((_, c)) => c,
        None => {
            let t = match &shifted { Some(s) => format!("{}; nothing now stands for it", s), None => "no word for it".into() };
            return out(Value::Null, status, &shifted, t);
        }
    };
    let now = json!({"ipa": cur.ipa, "spelling": st.romanisation.spell(&cur.form)});
    let id = cur.id.as_str();
    let name_of = |rid: &str| proto.entries.iter().find(|x| x.id == rid).map(|x| x.gloss.clone());
    let loan_from = cur.loan().and_then(|l| l.get("from")).filter(|f| truthy(Some(f)));
    if id == e.id {
        status = "kept";
        text = if cur.ipa == e.ipa { "kept, its sound unchanged".into() } else { "kept, its sound changed by the language's own sound laws".into() };
    } else if id.starts_with(&format!("{}+", e.id)) {
        status = "kept";
        let rest = slice16(id, crate::js::len16(&e.id) as isize + 1, None);
        text = format!("kept, with an affix added later ({})", rest.split('@').next().unwrap());
    } else if let Some(from) = loan_from {
        status = "replaced";
        let year = cur.loan().unwrap().get("year").filter(|y| !y.is_null());
        text = format!("replaced by a loan from {}{}", from.js_str(), year.map_or(String::new(), |y| format!(" (about {})", year_text(y))));
    } else if id.contains('~') {
        let base = rnum_prefix(id).unwrap_or("");
        status = "replaced";
        let who = match name_of(base).filter(|g| !g.is_empty()) { Some(g) => format!("the word for \"{}\"", g), None => "another word".into() };
        text = format!("replaced: {} stretched to take over the meaning", who);
    } else if id.starts_with("cmp:") && id.contains("loan:") {
        status = "replaced";
        text = "replaced by a compound that has a borrowed word in it".into();
    } else if id.starts_with("cmp:") {
        let parts: Vec<String> = slice16(id, 4, None).split('+').map(|p| p.split('@').next().unwrap().to_string()).filter(|p| rnum_prefix(p).is_some())
            .filter_map(|p| name_of(&p)).filter(|g| !g.is_empty()).collect();
        status = "replaced";
        text = if parts.is_empty() { "replaced by a compound".into() } else { format!("replaced by a compound of \"{}\"", parts.join("\" and \"")) };
    } else if cur.derived_from.is_some() {
        status = "replaced";
        text = "replaced by a word made from another".into();
    } else {
        status = "replaced";
        text = "replaced by a different word".into();
    }
    if let (Some(s), "replaced") = (&shifted, status) { text += &format!("; {}", s); }
    out(now, status, &shifted, text)
}

/// `/^r\d+/.exec(s)?.[0]` (ASCII digits, as JS `\d`).
fn rnum_prefix(s: &str) -> Option<&str> {
    let b = s.as_bytes();
    if b.first() != Some(&b'r') { return None; }
    let n = b[1..].iter().take_while(|c| c.is_ascii_digit()).count();
    if n == 0 { None } else { Some(&s[..1 + n]) }
}

/// One text as the proto and its daughters say it.
pub struct ProtoText {
    pub text: &'static Value,
    /// the proto's sentences, as the translator gave them
    pub sentences: Value,
    /// the proto's concepts, as indices into its entries
    pub concepts: Vec<usize>,
    pub daughters: Vec<Value>,
    pub kept_share: f64,
}

impl ProtoText {
    /// `{...t, proto: {sentences, state}, concepts, daughters, keptShare}`, the state and the concepts written as given.
    pub fn to_value(&self, state: Value, concepts: Value) -> Value {
        let mut o = self.text.as_object().unwrap().clone();
        o.insert("proto".into(), json!({"sentences": self.sentences, "state": state}));
        o.insert("concepts".into(), concepts);
        o.insert("daughters".into(), Value::Array(self.daughters.clone()));
        o.insert("keptShare".into(), crate::sign::num(self.kept_share));
        Value::Object(o)
    }
}

/// A leaf: `{id, name, state}`.
pub struct Leaf<'a> { pub id: Value, pub name: Value, pub state: PtState<'a> }

/// `protoTexts(protoState, leaves, say)`: (short, long). `say(None, en)` is the proto, `say(Some(i), en)` leaf i.
pub fn proto_texts(proto: &PtState, leaves: &[Leaf], say: &dyn Fn(Option<usize>, &str) -> Result<Value, String>) -> (Option<ProtoText>, Option<ProtoText>) {
    let make = |list: &'static Vec<Value>| -> Option<ProtoText> {
        for t in list {
            let en = t["en"].as_str().unwrap();
            let r = match say(None, en) { Ok(r) => r, Err(_) => continue };
            let sents = r.get("sentences").and_then(|s| s.as_array()).filter(|s| !s.is_empty());
            let missing = r.get("missing").map_or(false, |m| m.as_array().map_or(false, |a| !a.is_empty()));
            let sents = match sents { Some(s) if !missing => s, _ => continue };
            let concepts = concepts_of(proto, sents);
            let daughters: Vec<Value> = leaves.iter().enumerate().map(|(i, d)| {
                let dr = say(Some(i), en).ok();
                let fates: Vec<Value> = concepts.iter().map(|c| fate_of(proto, &d.state, &proto.entries[*c])).collect();
                let sentences = dr.as_ref().and_then(|r| r.get("sentences")).filter(|s| !s.is_null()).cloned().unwrap_or(json!([]));
                let missing = match &dr { Some(r) => r.get("missing").filter(|m| truthy(Some(m))).cloned().unwrap_or(json!([])), None => json!([]) };
                json!({"id": d.id, "name": d.name, "sentences": sentences, "missing": missing, "fates": fates})
            }).collect();
            let total = daughters.iter().map(|d| d["fates"].as_array().unwrap().len()).sum::<usize>();
            let total = if total == 0 { 1 } else { total } as f64;
            let kept = daughters.iter().map(|d| d["fates"].as_array().unwrap().iter().filter(|f| f["status"] == "kept").count()).sum::<usize>() as f64;
            return Some(ProtoText { text: t, sentences: Value::Array(sents.clone()), concepts, daughters, kept_share: kept / total });
        }
        None
    };
    (make(short_texts()), make(long_texts()))
}
