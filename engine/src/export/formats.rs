//! A language out of the tree as a CSV lexicon, a PolyGlot dictionary (XML, and the
//! .pgd zip around it), a Markdown grammar sketch and a JSON stage. Every function reads a language state
//! (project.stateOf) as plain JSON (`FState`: the parts other ports read typed, the rest as the JS reads it).
//!
//! Exports: getting a generated language out of this tool and into the ones DJ
//! already uses.
//!
//! A language that exists only inside its own generator is a demo. These four
//! formats are the ones that make it a working artefact:
//!
//!   CSV       a dictionary anything can read, including PolyGlot's importer
//!   PolyGlot  a .pgd the conlanging tool opens directly
//!   Markdown  a grammar sketch to read, print, or paste into the wiki
//!   JSON      the whole derived stage, for anything else
//!
//! Everything here is pure string-building, no filesystem — the caller decides
//! where bytes go, so the same code serves the CLI and a browser download.
use crate::js::{self, JsStr};
use crate::jsmath;
use crate::morphology::paradigm::format_paradigm;
use crate::phonology::phonotactics::PtView;
use crate::phonology::romanise::{orthographic_depth, spell_entry, DepthEntry, Romanisation};
use crate::text::sentence::{describe_language, render_sentence, sentences, SState};
use crate::types::{truthy, Entry, Inventory, Paradigm, Syntax};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};
use crate::fx::HashMap;

/// A language state for the exports.
pub struct FState {
    pub v: Value,
    pub entries: Vec<Entry>,
    pub inventory: Inventory,
    pub pt: PtView,
    pub rom: Romanisation,
    pub phonemic: Option<Romanisation>,
    pub spellings: Option<IndexMap<String, String>>,
    pub histories: HashMap<String, Value>,
    pub paradigm: Option<Paradigm>,
    pub syntax: Option<Syntax>,
}
fn pairs(v: Option<&Value>) -> Vec<(String, Value)> {
    v.and_then(|a| a.as_array()).map(|a| a.iter().filter_map(|p| Some((p.get(0)?.js_str(), p.get(1)?.clone()))).collect()).unwrap_or_default()
}
impl FState {
    /// From `plain(state)` (a Map as its `[key, value]` pairs).
    pub fn from_value(v: Value) -> FState {
        let entries: Vec<Entry> = v["entries"].as_array().map(|a| a.iter().map(|e| serde_json::from_value(e.clone()).expect("entry")).collect()).unwrap_or_default();
        let inventory: Inventory = serde_json::from_value(v["inventory"].clone()).expect("inventory");
        let pt = PtView::from_value(&v["phonotactics"]);
        let rom = Romanisation::from_value(&v["romanisation"]).expect("romanisation");
        let phonemic = v.get("phonemicRomanisation").and_then(Romanisation::from_value);
        let spellings = v.get("spellings").filter(|s| s.is_array()).map(|s| pairs(Some(s)).into_iter().filter_map(|(k, x)| Some((k, x.as_str()?.to_string()))).collect());
        let histories = pairs(v.get("histories")).into_iter().collect();
        let paradigm = v.get("paradigm").filter(|p| p.is_object()).map(|p| serde_json::from_value(p.clone()).expect("paradigm"));
        let syntax = v.get("syntax").filter(|p| p.is_object()).map(|p| serde_json::from_value(p.clone()).expect("syntax"));
        FState { v, entries, inventory, pt, rom, phonemic, spellings, histories, paradigm, syntax }
    }
    fn spell(&self, e: &Entry) -> String { spell_entry(self.spellings.as_ref(), &self.rom, &e.id, &e.form) }
    fn describe(&self) -> String {
        let surv = self.v.get("erosion").and_then(|e| e.get("survival")).filter(|s| !s.is_null()).map(|s| s.as_f64().unwrap_or(f64::NAN));
        describe_language(&self.inventory, &self.pt, &self.entries, surv)
    }
    /// `renderSentence(state, s)`.
    fn render(&self, s: &Value) -> Value {
        let st = SState { paradigm: self.paradigm.as_ref(), entries: &self.entries, phonotactics: Some(&self.pt), romanisation: &self.rom, syntax: self.syntax.as_ref() };
        render_sentence(&st, s, None, None)
    }
    /// `opts.name || state.node?.name || state.langId`.
    fn name(&self, opt: Option<&Value>) -> String {
        let node_name = self.v.get("node").and_then(|n| n.get("name"));
        if truthy(opt) { return opt.unwrap().js_str(); }
        if truthy(node_name) { return node_name.unwrap().js_str(); }
        t(self.v.get("langId"))
    }
}

/// `${v}`: undefined, null and the rest as String() writes them.
fn t(v: Option<&Value>) -> String { v.map_or("undefined".into(), |x| x.js_str()) }
/// `${n}` for a number the state holds: a NaN (an edge to a language still spoken) is null in its JSON.
fn tn(v: Option<&Value>) -> String { match v { Some(Value::Null) => "NaN".into(), _ => t(v) } }
/// A path of `?.` reads.
fn at<'a>(v: &'a Value, path: &[&str]) -> Option<&'a Value> { let mut x = v; for k in path { x = x.get(*k)?; } Some(x) }
/// `arr.join(sep)` (null and undefined elements are empty).
fn join(v: Option<&Value>, sep: &str) -> String {
    v.and_then(|a| a.as_array()).map(|a| a.iter().map(|x| if x.is_null() { String::new() } else { x.js_str() }).collect::<Vec<_>>().join(sep)).unwrap_or_default()
}
fn len_of(v: Option<&Value>) -> usize { v.and_then(|a| a.as_array()).map_or(0, |a| a.len()) }
/// `arr.slice(0, n)`'s length.
fn slice_end(len: usize, n: f64) -> usize {
    if n.is_nan() { return 0; }
    let n = n.trunc();
    if n < 0.0 { (len as f64 + n).max(0.0) as usize } else { (n as usize).min(len) }
}
/// `.sort((a, b) => a.rank - b.rank)`, stable.
fn by_rank(v: &mut [&Entry]) { v.sort_by(|a, b| js::ord(a.rank - b.rank)); }
fn applied_chain(h: &Value) -> Vec<String> {
    h.get("steps").and_then(|s| s.as_array()).map(|s| s.iter().filter(|x| truthy(x.get("applied"))).map(|x| t(x.get("to"))).collect()).unwrap_or_default()
}

fn csv_cell(v: &str) -> String {
    if v.contains('"') || v.contains(',') || v.contains('\n') { format!("\"{}\"", v.replace('"', "\"\"")) } else { v.to_string() }
}

/// `lexiconCsv(state, {includeArchaic})`.
pub fn lexicon_csv(s: &FState, include_archaic: bool) -> String {
    let mut rows: Vec<Vec<String>> = vec![["word", "ipa", "gloss", "pos", "domain", "class", "rank", "syllables", "origin", "etymology"].iter().map(|x| x.to_string()).collect()];
    let mut es: Vec<&Entry> = s.entries.iter().filter(|e| !truthy(e.get("paradigm"))).filter(|e| include_archaic || !e.retired()).collect();
    by_rank(&mut es);
    for e in es {
        let chain = match s.histories.get(&e.id) {
            Some(h) => { let mut c = vec![format!("*{}", t(h.get("protoForm")))]; c.extend(applied_chain(h)); c.join(" > ") }
            None => String::new(),
        };
        let origin = if truthy(e.get("loan")) { let l = e.get("loan").unwrap(); format!("loan ({}, c.{})", t(l.get("kind")), t(l.get("year"))) }
            else if truthy(e.get("replaced")) { format!("replaced \"{}\" ({})", t(e.get("formerGloss")), t(e.get("replaced").unwrap().get("strategy"))) }
            else if e.retired() { "archaic, displaced".into() }
            else if let Some(d) = &e.derived_from { format!("derived ({})", d.affix) }
            else { "inherited".into() };
        rows.push(vec![s.spell(e), e.ipa.clone(), e.gloss.clone(), e.pos.clone(), e.domain.clone(),
            match &e.class { Some(Some(c)) => c.clone(), _ => String::new() }, js::num_to_string(e.rank),
            e.syllables.map_or(String::new(), js::num_to_string), origin, chain]);
    }
    rows.iter().map(|r| r.iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join("\n")
}

fn xml_escape(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;") }
fn pos_name(p: &str) -> &str {
    match p {
        "n" => "noun", "v" => "verb", "adj" => "adjective", "adv" => "adverb", "pron" => "pronoun", "dem" => "demonstrative", "num" => "numeral",
        "quant" => "quantifier", "interrog" => "interrogative", "neg" => "negator", "adp" => "adposition", "conj" => "conjunction", "part" => "particle",
        _ => p,
    }
}

/// `polyglotXml(state, {name})`.
pub fn polyglot_xml(s: &FState, name: Option<&Value>) -> String {
    let name = s.name(name);
    let pos: Vec<String> = s.entries.iter().filter(|e| !truthy(e.get("paradigm"))).map(|e| e.pos.clone()).collect::<IndexSet<_>>().into_iter().filter(|p| !p.is_empty()).collect();
    let pos_id: HashMap<&str, usize> = pos.iter().enumerate().map(|(i, p)| (p.as_str(), i + 1)).collect();
    let mut l: Vec<String> = vec![];
    l.push("<?xml version=\"1.0\" encoding=\"UTF-8\"?>".into());
    l.push("<dictionary>".into());
    l.push("<languageProperties>".into());
    l.push(format!("<langName>{}</langName>", xml_escape(&name)));
    l.push("<localLangName>English</localLangName>".into());
    l.push(format!("<langPropAuthorCopyright>{}</langPropAuthorCopyright>", xml_escape(&format!("Generated by the Andah language tree. {}.", s.describe()))));
    for x in ["<langPropTypeMandatory>F</langPropTypeMandatory>", "<langPropLocalMandatory>F</langPropLocalMandatory>", "<langPropWordUniqueness>F</langPropWordUniqueness>",
        "<langPropLocalUniqueness>F</langPropLocalUniqueness>", "<langPropIgnoreCase>F</langPropIgnoreCase>", "</languageProperties>"] { l.push(x.into()); }
    for p in &pos {
        l.push("<partOfSpeech>".into());
        l.push(format!("<classId>{}</classId>", pos_id[p.as_str()]));
        l.push(format!("<className>{}</className>", xml_escape(pos_name(p))));
        l.push("<classNotes></classNotes>".into());
        l.push("</partOfSpeech>".into());
    }
    let mut es: Vec<&Entry> = s.entries.iter().filter(|x| !truthy(x.get("paradigm")) && !x.retired()).collect();
    by_rank(&mut es);
    for (i, e) in es.into_iter().enumerate() {
        l.push("<word>".into());
        l.push(format!("<wordId>{}</wordId>", i + 1));
        l.push(format!("<localWord>{}</localWord>", xml_escape(&e.gloss)));
        l.push(format!("<conWord>{}</conWord>", xml_escape(&s.spell(e))));
        l.push(format!("<wordTypeId>{}</wordTypeId>", pos_id.get(e.pos.as_str()).copied().unwrap_or(0)));
        l.push(format!("<pronunciation>{}</pronunciation>", xml_escape(&e.ipa)));
        let mut notes: Vec<String> = vec![];
        if let Some(lo) = e.get("loan").filter(|x| truthy(Some(x))) { notes.push(format!("Loan from {}, c.{} ({}).", t(lo.get("from")), t(lo.get("year")), t(lo.get("kind")))); }
        if let Some(r) = e.get("replaced").filter(|x| truthy(Some(x))) { notes.push(format!("Took over this meaning c.{}; formerly \"{}\".", t(r.get("year")), t(e.get("formerGloss")))); }
        if let Some(d) = &e.derived_from { notes.push(format!("Derived: {}.", d.affix)); }
        if let Some(h) = s.histories.get(&e.id) {
            if len_of(h.get("steps")) > 0 { notes.push(format!("From *{}: {}", t(h.get("protoForm")), applied_chain(h).join(" > "))); }
        }
        l.push(format!("<definition>{}</definition>", xml_escape(&notes.join(" "))));
        l.push("</word>".into());
    }
    l.push("</dictionary>".into());
    l.join("\n")
}

fn crc_table() -> &'static [u32; 256] {
    static T: std::sync::OnceLock<[u32; 256]> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut t = [0u32; 256];
        for n in 0..256u32 {
            let mut c = n;
            for _ in 0..8 { c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 }; }
            t[n as usize] = c;
        }
        t
    })
}
/// `crc32(bytes)`.
pub fn crc32(bytes: &[u8]) -> u32 {
    let t = crc_table();
    let mut c: u32 = 0xFFFFFFFF;
    for b in bytes { c = t[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8); }
    c ^ 0xFFFFFFFF
}

/// `zip(files)`: stored (uncompressed) entries, names and contents as UTF-8, in `Object.entries` order.
pub fn zip(files: &[(String, String)]) -> Vec<u8> {
    let order = js::object_key_order(files.iter().map(|(k, _)| k.as_str()));
    let mut seen: IndexMap<&str, &str> = IndexMap::default();
    for (k, v) in files { seen.insert(k.as_str(), v.as_str()); }
    let u16 = |n: usize| [(n & 0xFF) as u8, ((n >> 8) & 0xFF) as u8];
    let u32 = |n: u32| [(n & 0xFF) as u8, ((n >> 8) & 0xFF) as u8, ((n >> 16) & 0xFF) as u8, ((n >> 24) & 0xFF) as u8];
    let mut chunks: Vec<u8> = vec![];
    let mut central: Vec<u8> = vec![];
    let mut offset: u32 = 0;
    let mut count = 0usize;
    let mut done: IndexSet<&str> = IndexSet::default();
    for k in order {
        if !done.insert(k) { continue; }
        count += 1;
        let name = k.as_bytes();
        let data = seen[k].as_bytes();
        let crc = crc32(data);
        let mut local: Vec<u8> = vec![];
        local.extend(u32(0x04034b50)); local.extend(u16(20)); local.extend(u16(0)); local.extend(u16(0));
        local.extend(u16(0)); local.extend(u16(0));
        local.extend(u32(crc)); local.extend(u32(data.len() as u32)); local.extend(u32(data.len() as u32));
        local.extend(u16(name.len())); local.extend(u16(0));
        chunks.extend(&local); chunks.extend(name); chunks.extend(data);
        central.extend(u32(0x02014b50)); central.extend(u16(20)); central.extend(u16(20)); central.extend(u16(0)); central.extend(u16(0));
        central.extend(u16(0)); central.extend(u16(0));
        central.extend(u32(crc)); central.extend(u32(data.len() as u32)); central.extend(u32(data.len() as u32));
        central.extend(u16(name.len())); central.extend(u16(0)); central.extend(u16(0)); central.extend(u16(0)); central.extend(u16(0));
        central.extend(u32(0)); central.extend(u32(offset));
        central.extend(name);
        offset = offset.wrapping_add((local.len() + name.len() + data.len()) as u32);
    }
    let mut out = chunks;
    let central_size = central.len();
    out.extend(&central);
    out.extend(u32(0x06054b50)); out.extend(u16(0)); out.extend(u16(0));
    out.extend(u16(count)); out.extend(u16(count));
    out.extend(u32(central_size as u32)); out.extend(u32(offset)); out.extend(u16(0));
    out
}

/// `polyglotPgd(state, opts)`.
pub fn polyglot_pgd(s: &FState, name: Option<&Value>) -> Vec<u8> { zip(&[("PGDictionary.xml".into(), polyglot_xml(s, name))]) }

const PLACE: [&str; 13] = ["bilabial", "labiodental", "dental", "alveolar", "postalveolar", "retroflex", "alveolopalatal", "palatal", "velar", "labiovelar", "uvular", "pharyngeal", "glottal"];
const MANNER: [&str; 7] = ["stop", "affricate", "fricative", "nasal", "trill", "tap", "approximant"];
fn strip_quality(ipa: &str) -> String { ipa.chars().filter(|c| !matches!(c, '\u{02D0}' | '\u{02E9}' | '\u{02E8}' | '\u{02E7}' | '\u{02E6}' | '\u{02E5}' | '\u{0303}')).collect() }

/// grammarSketch's options.
#[derive(Default)]
pub struct SketchOpts { pub name: Option<Value>, pub lineage: Option<Vec<String>>, pub lexicon_limit: Option<f64> }

/// `grammarSketch(state, opts)`: Markdown.
pub fn grammar_sketch(s: &FState, o: &SketchOpts) -> String {
    let v = &s.v;
    let name = s.name(o.name.as_ref());
    let cons: Vec<&Value> = at(v, &["inventory", "consonants"]).and_then(|a| a.as_array()).map(|a| a.iter().collect()).unwrap_or_default();
    let vows: Vec<&Value> = at(v, &["inventory", "vowels"]).and_then(|a| a.as_array()).map(|a| a.iter().collect()).unwrap_or_default();
    let pt = &v["phonotactics"];
    let mut m: Vec<String> = vec![];
    m.push(format!("# {}", name));
    if let Some(node) = v.get("node").filter(|n| truthy(Some(n))) {
        let died = node.get("died").filter(|d| !d.is_null());
        m.push(format!("*{}{}*", t(node.get("born")), match died { Some(d) => format!("\u{2013}{}", d.js_str()), None => "\u{2013}present".into() }));
    }
    m.push(String::new());
    m.push(s.describe() + ".");
    m.push(String::new());
    if let Some(l) = o.lineage.as_ref().filter(|l| !l.is_empty()) {
        m.push(format!("**Descent:** {}", l.join(" \u{2192} ")));
        m.push(String::new());
    }
    m.push("## Sample text".into());
    m.push(String::new());
    for sen in sentences().as_array().unwrap() {
        let r = s.render(sen);
        if !truthy(Some(&r)) { continue; }
        m.push(format!("> **{}**  ", t(r.get("spelling"))));
        m.push(format!("> /{}/  ", t(r.get("ipa"))));
        m.push(format!("> \u{2018}{}\u{2019}", t(r.get("english"))));
        m.push(String::new());
        if truthy(r.get("long")) && truthy(r.get("readerIpa")) {
            m.push("For an online IPA reader (tie bars and tone letters removed, since".into());
            m.push("Amazon Polly cannot voice them \u{2014} you hear the segments and the rhythm,".into());
            m.push("not the tone):".into());
            m.push(String::new());
            m.push("```".into());
            m.push(t(r.get("readerIpa")));
            m.push("```".into());
            m.push(String::new());
        }
    }
    m.push("## Phonology".into());
    m.push(String::new());
    let fv = |c: &Value, k: &str| -> Option<Value> { c.get("f").and_then(|f| f.get(k)).cloned() };
    let places: Vec<&str> = PLACE.iter().copied().filter(|p| cons.iter().any(|c| fv(c, "place").as_ref().and_then(|x| x.as_str()) == Some(*p))).collect();
    m.push(format!("| | {} |", places.iter().map(|p| p.chars().take(8).collect::<String>()).collect::<Vec<_>>().join(" | ")));
    m.push(format!("|---|{}|", places.iter().map(|_| "---").collect::<Vec<_>>().join("|")));
    for mn in MANNER.iter().copied().chain(["lateral"]) {
        let row: Vec<&&Value> = if mn == "lateral" { cons.iter().filter(|c| truthy(fv(c, "lateral").as_ref())).collect() }
            else { cons.iter().filter(|c| fv(c, "manner").as_ref().and_then(|x| x.as_str()) == Some(mn) && !truthy(fv(c, "lateral").as_ref())).collect() };
        if row.is_empty() { continue; }
        m.push(format!("| **{}** | {} |", mn, places.iter().map(|p| row.iter().filter(|c| fv(c, "place").as_ref().and_then(|x| x.as_str()) == Some(*p)).map(|c| t(c.get("ipa"))).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" | ")));
    }
    m.push(String::new());
    let qualities: IndexSet<String> = vows.iter().map(|x| strip_quality(&t(x.get("ipa")))).collect();
    m.push(format!("**Vowels:** {}", qualities.into_iter().collect::<Vec<_>>().join(" ")));
    if vows.iter().any(|x| truthy(fv(x, "tone").as_ref())) {
        m.push(String::new());
        let levels: IndexSet<String> = vows.iter().filter_map(|x| fv(x, "tone")).filter(|x| truthy(Some(x))).map(|x| js::stringify(&x)).collect();
        m.push(format!("**Tone:** contrastive, {} level(s).", levels.len()));
    }
    m.push(String::new());
    m.push("### Phonotactics".into());
    m.push(String::new());
    m.push(format!("- Syllable: `{}`", if truthy(pt.get("syllable")) { t(pt.get("syllable")) } else { "(C)V(C)".into() }));
    let coda = pt.get("coda");
    let coda_s = if coda.and_then(|c| c.get("max")).and_then(|x| x.as_f64()) == Some(0.0) { "none \u{2014} all syllables open".to_string() } else {
        let allowed = coda.and_then(|c| c.get("allowed")).filter(|a| truthy(Some(a)));
        let j = join(allowed, " ");
        if j.is_empty() { "unrestricted".into() } else { j }
    };
    m.push(format!("- Coda: {}", coda_s));
    if len_of(at(pt, &["nucleus", "diphthongs"])) > 0 { m.push(format!("- Diphthongs: {}", join(at(pt, &["nucleus", "diphthongs"]), " "))); }
    let label = at(pt, &["stress", "label"]);
    m.push(format!("- Stress: {}", if truthy(label) { t(label) } else { t(at(pt, &["stress", "rule"])) }));
    if truthy(at(pt, &["stress", "note"])) { m.push(format!("  - {}", t(at(pt, &["stress", "note"])))); }
    m.push(String::new());
    let rom: Vec<String> = cons.iter().chain(vows.iter()).filter_map(|ph| {
        let i = t(ph.get("ipa"));
        let l = s.rom.map.get(&i)?;
        if l.is_empty() || *l == i { None } else { Some(format!("{}={}", i, l)) }
    }).collect();
    m.push(format!("**Romanisation:** {}", if rom.is_empty() { "one-to-one with the IPA".to_string() } else { rom.join(", ") }));
    m.push(String::new());
    let classes = at(v, &["paradigm", "classes"]).and_then(|c| c.as_object()).filter(|c| !c.is_empty());
    if let Some(classes) = classes {
        m.push("## Grammar".into());
        m.push(String::new());
        let empty = json!({});
        let cats = at(v, &["paradigm", "categories"]).filter(|c| truthy(Some(c))).unwrap_or(&empty);
        m.push(format!("**Type:** {}. {}", t(cats.get("type")), if truthy(cats.get("typeNote")) { t(cats.get("typeNote")) } else { String::new() }));
        m.push(String::new());
        if len_of(cats.get("cases")) > 0 {
            m.push(format!("**Cases:** {}. **Numbers:** {}.", join(cats.get("cases"), ", "), join(cats.get("numbers").filter(|x| truthy(Some(x))), ", ")));
        }
        m.push(String::new());
        let er = v.get("erosion");
        if let Some(surv) = er.and_then(|e| e.get("survival")).filter(|x| !x.is_null()) {
            let e = er.unwrap();
            m.push(format!("**Inflection retained:** {}% \u{2014} {} of {} cells still distinct across {} classes.", js::num_to_string(jsmath::round(surv.as_f64().unwrap_or(f64::NAN) * 100.0)), t(e.get("distinct")), t(e.get("cells")), t(e.get("classes"))));
            m.push(String::new());
        }
        let mut keys: Vec<String> = js::object_key_order(classes.keys().map(|k| k.as_str())).into_iter().map(|k| k.to_string()).collect();
        js::sort_default(&mut keys);
        for cls in keys.iter().take(4) {
            m.push("```".into());
            m.push(format_paradigm(s.paradigm.as_ref(), cls));
            m.push("```".into());
            m.push(String::new());
        }
        if let Some(mergers) = er.and_then(|e| e.get("mergers")).and_then(|x| x.as_array()).filter(|x| !x.is_empty()) {
            m.push("### Syncretism".into());
            m.push(String::new());
            for mg in mergers.iter().take(10) {
                let when = match mg.get("year").filter(|y| !y.is_null()) { Some(y) => format!(", c. {}", y.js_str()), None => String::new() };
                let cause = match mg.get("cause").and_then(|c| c.as_str()) {
                    Some("sound-change") => format!(" \u{2014} merged by {}{}", t(mg.get("label")), when),
                    Some("analogy") => format!(" \u{2014} *levelled by speakers*: {}{}", t(mg.get("label")), when),
                    _ => String::new(),
                };
                m.push(format!("- **{}** {} /{}/{}", t(mg.get("cls")), join(mg.get("cells"), " = "), t(mg.get("ipa")), cause));
            }
            m.push(String::new());
        }
        let mut built: IndexMap<String, Value> = IndexMap::default();
        for e in &s.entries {
            let (Some(g), Some(p)) = (e.get("grammaticalisedFrom").filter(|x| truthy(Some(x))), e.get("paradigm").filter(|x| truthy(Some(x)))) else { continue };
            let slot = t(p.get("cell")).split('.').next().unwrap().to_string();
            built.entry(slot).or_insert_with(|| g.clone());
        }
        if !built.is_empty() {
            m.push("### Grown, not inherited".into());
            m.push(String::new());
            for (slot, g) in &built {
                m.push(format!("- **{}** \u{2190} the word \u{201C}{}\u{201D}, bleached and bonded c. {}  \n  *cf. {}*", slot, t(g.get("gloss")), t(g.get("year")), t(g.get("attested"))));
            }
            m.push(String::new());
        }
    }
    if truthy(v.get("orthographyFrozen")) {
        let des: Vec<DepthEntry> = s.entries.iter().map(|e| DepthEntry { id: e.id.clone(), form: e.form.clone(), ipa: Some(e.ipa.clone()), gloss: Some(e.gloss.clone()), retired: e.retired(), paradigm: truthy(e.get("paradigm")) }).collect();
        let frozen_at = v.get("orthographyFrozenAt").filter(|x| !x.is_null()).and_then(|x| x.as_f64());
        let d = if v.get("romanisation").map_or(false, |r| truthy(Some(r))) { orthographic_depth(Some(&s.rom), s.phonemic.as_ref(), s.spellings.as_ref(), &des, frozen_at, 8) } else { None };
        if let Some(d) = d.filter(|d| d.mismatched != 0.0 && !d.mismatched.is_nan()) {
            m.push("## Spelling".into());
            m.push(String::new());
            m.push(format!("The orthography was fixed{} and the pronunciation has moved on underneath it. {}% of words are now written differently from how they sound.",
                d.frozen_at.map_or(String::new(), |f| format!(" around {}", js::num_to_string(f))), js::num_to_string(jsmath::round(d.depth * 100.0))));
            m.push(String::new());
            for e in &d.examples {
                m.push(format!("- \u{27E8}{}\u{27E9} is said /{}/ \u{2014} \u{2018}{}\u{2019}", e.written, e.ipa.js_str(), e.gloss.js_str()));
            }
            m.push(String::new());
        }
    }
    if let Some(cs) = v.get("changeSet").filter(|c| truthy(Some(c))) {
        m.push("## Sound changes on this edge".into());
        m.push(String::new());
        m.push(format!("{} \u{2192} {}, about one change per {} years.", tn(cs.get("from")), tn(cs.get("to")), tn(cs.get("interval"))));
        m.push(String::new());
        for r in cs.get("rules").and_then(|r| r.as_array()).map(|a| a.as_slice()).unwrap_or(&[]) {
            m.push(format!("- **c. {}** \u{2014} {}{}", t(r.get("year")), t(r.get("label")), if truthy(r.get("analogue")) { format!("  \n  *cf. {}*", t(r.get("analogue"))) } else { String::new() }));
        }
        m.push(String::new());
        if let Some(reps) = cs.get("replacements").and_then(|x| x.as_array()).filter(|x| !x.is_empty()) {
            m.push("### Vocabulary replaced".into());
            m.push(String::new());
            for ev in reps.iter().take(12) {
                let sh = ev.get("shift").filter(|x| truthy(Some(x))).map_or(String::new(), |sh| format!(", {} from \u{201C}{}\u{201D}", t(sh.get("type")), t(sh.get("from"))));
                m.push(format!("- **c. {}** \u{2014} \u{201C}{}\u{201D} changed word ({}{})", t(ev.get("year")), t(ev.get("meaning")), t(ev.get("strategy")), sh));
            }
            m.push(String::new());
        }
        if let Some(sh) = cs.get("shifts").and_then(|x| x.as_array()).filter(|x| !x.is_empty()) {
            m.push("### Meanings that drifted".into());
            m.push(String::new());
            for ev in sh.iter().take(12) {
                m.push(format!("- **c. {}** \u{2014} \u{201C}{}\u{201D} came to mean \u{201C}{}\u{201D} ({})  \n  *cf. {}*", t(ev.get("year")), t(ev.get("fromGloss")), t(ev.get("toGloss")), t(ev.get("type")), t(ev.get("attested"))));
            }
            m.push(String::new());
        }
        let list = |k: &str| -> Vec<Value> { v.get(k).filter(|x| truthy(Some(x))).and_then(|x| x.as_array()).cloned().unwrap_or_default() };
        let mut speaker: Vec<Value> = list("levellings");
        speaker.extend(list("grammaticalisations"));
        let year0 = |e: &Value| e.get("year").filter(|y| !y.is_null()).map_or(0.0, |y| y.as_f64().unwrap_or(f64::NAN));
        speaker.sort_by(|a, b| js::ord(year0(a) - year0(b)));
        if !speaker.is_empty() {
            m.push("### Changes speakers made, not sound change".into());
            m.push(String::new());
            for ev in &speaker { m.push(format!("- **c. {}** \u{2014} {}", t(ev.get("year")), t(ev.get("note")))); }
            m.push(String::new());
        }
    }
    let loans: Vec<&Entry> = s.entries.iter().filter(|e| truthy(e.get("loan"))).collect();
    if !loans.is_empty() {
        m.push("## Loanwords".into());
        m.push(String::new());
        for l in loans.iter().take(20) {
            let lo = l.get("loan").unwrap();
            m.push(format!("- **{}** /{}/ \u{2018}{}\u{2019} \u{2014} from {}, c. {} ({})", s.spell(l), l.ipa, l.gloss, t(lo.get("from")), t(lo.get("year")), t(lo.get("kind"))));
        }
        m.push(String::new());
    }
    m.push("## Core lexicon".into());
    m.push(String::new());
    m.push("| word | IPA | meaning | origin |".into());
    m.push("|---|---|---|---|".into());
    let mut core: Vec<&Entry> = s.entries.iter().filter(|x| x.core && !x.retired() && !truthy(x.get("paradigm"))).collect();
    by_rank(&mut core);
    let n = slice_end(core.len(), o.lexicon_limit.unwrap_or(120.0));
    for e in core.into_iter().take(n) {
        let origin = if truthy(e.get("loan")) { "loan".to_string() } else if truthy(e.get("replaced")) { format!("< \u{201C}{}\u{201D}", t(e.get("formerGloss"))) } else if e.derived_from.is_some() { "derived".into() } else { "inherited".into() };
        m.push(format!("| {} | /{}/ | {} | {} |", s.spell(e), e.ipa, e.gloss, origin));
    }
    m.push(String::new());
    m.join("\n")
}

/// `{...a, ...}` with the keys whose values are defined.
fn obj(kv: Vec<(&str, Option<Value>)>) -> Value {
    let mut m = Map::new();
    for (k, v) in kv { if let Some(v) = v { m.insert(k.into(), v); } }
    Value::Object(m)
}

/// `stageJson(state)`: `JSON.stringify(…, null, 1)`.
pub fn stage_json(s: &FState) -> String {
    let v = &s.v;
    let node = v.get("node").filter(|n| !n.is_null());
    let language = node.and_then(|n| n.get("name")).filter(|x| !x.is_null()).or(v.get("langId")).cloned();
    let with_f = |ph: &Value| -> Value {
        let mut m = Map::new();
        m.insert("ipa".into(), ph.get("ipa").cloned().unwrap_or(Value::Null));
        if ph.get("ipa").is_none() { m.remove("ipa"); }
        if let Some(f) = ph.get("f").and_then(|f| f.as_object()) { for (k, x) in f { m.insert(k.clone(), x.clone()); } }
        Value::Object(m)
    };
    let list = |path: &[&str]| -> Vec<Value> { at(v, path).and_then(|a| a.as_array()).map(|a| a.iter().map(with_f).collect()).unwrap_or_default() };
    let pt = &v["phonotactics"];
    let paradigm = v.get("paradigm").filter(|p| truthy(Some(p))).map(|p| {
        let classes: Map<String, Value> = p.get("classes").and_then(|c| c.as_object()).map(|c| c.iter().map(|(k, c)| {
            let cells: Map<String, Value> = c.get("cells").and_then(|x| x.as_object()).map(|x| x.iter().filter_map(|(n, cv)| Some((n.clone(), cv.get("ipa")?.clone()))).collect()).unwrap_or_default();
            (k.clone(), obj(vec![("exemplar", c.get("exemplarGloss").cloned()), ("members", c.get("members").cloned()), ("cells", Some(Value::Object(cells)))]))
        }).collect()).unwrap_or_default();
        obj(vec![("categories", p.get("categories").cloned()), ("classes", Some(Value::Object(classes)))])
    }).unwrap_or(Value::Null);
    let erosion = v.get("erosion").filter(|e| truthy(Some(e))).map(|e| obj(vec![("survival", e.get("survival").cloned()), ("cells", e.get("cells").cloned()), ("distinct", e.get("distinct").cloned())])).unwrap_or(Value::Null);
    let sens: Vec<Value> = sentences().as_array().unwrap().iter().filter_map(|sen| {
        let r = s.render(sen);
        if !r.is_object() { return None; }
        Some(obj(vec![("english", r.get("english").cloned()), ("spelling", r.get("spelling").cloned()), ("ipa", r.get("ipa").cloned())]))
    }).collect();
    let lexicon: Vec<Value> = s.entries.iter().filter(|e| !truthy(e.get("paradigm"))).map(|e| obj(vec![
        ("spelling", Some(json!(s.spell(e)))), ("ipa", Some(json!(e.ipa))), ("gloss", Some(json!(e.gloss))), ("pos", Some(json!(e.pos))), ("domain", Some(json!(e.domain))),
        ("class", e.class.as_ref().map(|c| c.as_ref().map_or(Value::Null, |c| json!(c)))), ("rank", Some(json!(e.rank))),
        ("retired", e.get("retired").filter(|x| truthy(Some(x))).cloned()), ("loan", e.get("loan").filter(|x| truthy(Some(x))).cloned()),
    ])).collect();
    let out = obj(vec![
        ("language", language),
        ("born", node.and_then(|n| n.get("born")).cloned()), ("died", node.and_then(|n| n.get("died")).cloned()),
        ("description", Some(json!(s.describe()))),
        ("inventory", Some(json!({"consonants": list(&["inventory", "consonants"]), "vowels": list(&["inventory", "vowels"])}))),
        ("phonotactics", Some(obj(vec![("syllable", pt.get("syllable").cloned()), ("coda", at(pt, &["coda", "allowed"]).cloned()),
            ("diphthongs", at(pt, &["nucleus", "diphthongs"]).cloned()), ("stress", at(pt, &["stress", "rule"]).cloned())]))),
        ("romanisation", Some(Value::Object(s.rom.map.iter().map(|(k, x)| (k.clone(), json!(x))).collect()))),
        ("paradigm", Some(paradigm)),
        ("erosion", Some(erosion)),
        ("sentences", Some(Value::Array(sens))),
        ("lexicon", Some(Value::Array(lexicon))),
    ]);
    js::stringify_pretty(&out, 1)
}
