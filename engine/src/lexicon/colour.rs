//! js/engine/lexicon/colour.rs: Berlin and Kay's stages for the derived colours (brown, grey, purple, pink, orange):
//! at the proto, a lifetime's climb as replacement events, and the covered colours kept on their stage.
use crate::features::word_to_ipa;
use crate::js::JsStr;
use crate::jsmath;
use crate::lexicon::numbase::live;
use crate::lexicon::roots::class_of;
use crate::phonology::phonotactics::{repair_hiatus, syllabify, PtView};
use crate::rng::Rng;
use crate::types::{truthy, Entry, Ph};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Value};

pub const PRIMARY: [&str; 6] = ["white", "black", "red", "green", "yellow", "blue"];
pub const SECONDARY: [&str; 5] = ["brown", "grey", "purple", "pink", "orange (colour)"];
pub const BASIC_COLOURS: [&str; 11] = ["white", "black", "red", "green", "yellow", "blue", "brown", "grey", "purple", "pink", "orange (colour)"];

/// A derived colour: the broad terms that cover it, the things it is named by, and Earth's case.
pub struct Derived { pub inside: &'static [(&'static str, f64)], pub things: &'static [&'static str], pub attested: &'static str }
pub const DERIVED: [(&str, Derived); 5] = [
    ("brown", Derived { inside: &[("black", 0.5), ("red", 0.3), ("yellow", 0.2)], things: &["earth", "soil", "bark", "wood"], attested: "English brown is the colour of the bear and of bark; many languages say \"earth-coloured\"" }),
    ("grey", Derived { inside: &[("white", 0.5), ("black", 0.5)], things: &["ash", "smoke", "stone"], attested: "Latin cinereus and English ashen, \"ash-coloured\"; many languages have no grey apart from light or dark" }),
    ("purple", Derived { inside: &[("red", 0.5), ("blue", 0.3), ("black", 0.2)], things: &["blood", "flower", "fruit"], attested: "English purple from the murex dye, violet from the flower" }),
    ("pink", Derived { inside: &[("red", 0.8), ("white", 0.2)], things: &["flower", "flesh", "meat"], attested: "English pink from the flower; French rose; most languages without a word call it light red" }),
    ("orange (colour)", Derived { inside: &[("red", 0.5), ("yellow", 0.5)], things: &["fruit", "fire", "sun", "gold"], attested: "English orange from the fruit, which before about 1500 was yellow-red (geoluread)" }),
];
pub fn derived(g: &str) -> &'static Derived { &DERIVED.iter().find(|(k, _)| *k == g).expect("a derived colour").1 }
const PROTO_SECONDARY: [(f64, f64); 6] = [(0.0, 0.55), (1.0, 0.2), (2.0, 0.12), (3.0, 0.07), (4.0, 0.04), (5.0, 0.02)];
pub const GROWTH: f64 = 0.3;

/// `e.sameWordAs ?? e.id`.
pub(crate) fn id_of(e: &Entry) -> Value { e.get("sameWordAs").filter(|v| !v.is_null()).cloned().unwrap_or_else(|| json!(e.id)) }
pub(crate) fn same_word(x: Option<&Entry>, y: Option<&Entry>) -> bool {
    match (x, y) { (Some(x), Some(y)) => x.ipa == y.ipa || id_of(x) == id_of(y), _ => false }
}

/// `colourTerms(entries)`: `{count, terms, described, stage, primary, secondary}`.
pub struct Terms { pub terms: Vec<Vec<String>>, pub described: Vec<String>, pub stage: &'static str, pub primary: f64, pub secondary: f64 }
impl Terms {
    pub fn to_value(&self) -> Value { json!({"count": self.terms.len(), "terms": self.terms, "described": self.described, "stage": self.stage, "primary": self.primary, "secondary": self.secondary}) }
}
pub fn colour_terms(entries: &[Entry]) -> Terms {
    let mut groups: Vec<(&Entry, Vec<String>)> = vec![];
    let mut described = vec![];
    for g in BASIC_COLOURS {
        let Some(e) = live(entries, g) else { continue };
        if truthy(e.get("colourDescribed")) { described.push(g.to_string()); continue; }
        match groups.iter_mut().find(|x| same_word(Some(x.0), Some(e))) { Some(grp) => grp.1.push(g.into()), None => groups.push((e, vec![g.into()])) }
    }
    let terms: Vec<Vec<String>> = groups.into_iter().map(|x| x.1).collect();
    let sec = |c: &str| SECONDARY.contains(&c);
    let has = |g: &str| terms.iter().any(|t| t.len() == 1 && t[0] == g) || terms.iter().any(|t| t.iter().any(|c| c == g) && t.iter().all(|c| c == g || sec(c)));
    let primary = terms.iter().filter(|t| t.iter().any(|c| PRIMARY.contains(&c.as_str()))).count() as f64;
    let secondary = terms.iter().filter(|t| t.iter().all(|c| sec(c))).count() as f64;
    let stage = if primary <= 2.0 { "I" } else if primary == 3.0 { "II" } else if primary == 4.0 { "III" } else if primary == 5.0 { "IV" } else if secondary == 0.0 { "V" } else if has("brown") && secondary == 1.0 { "VI" } else { "VII" };
    Terms { terms, described, stage, primary, secondary }
}

/// `colourStageProto(entries, pt, rngFor)`.
pub fn colour_stage_proto(entries: &[Entry], pt: &PtView, rng_for: &dyn Fn(&str) -> Rng) -> Vec<Entry> {
    let primary = colour_terms(entries).primary;
    let mut r = rng_for("stage");
    let mut roll = r.float(0.0, 1.0);
    let mut own = 0.0;
    for (n, p) in PROTO_SECONDARY { roll -= p; if roll < 0.0 { own = n; break; } }
    if primary <= 4.0 { own = 0.0; }
    let mut out: Vec<Entry> = entries.to_vec();
    for (i, g) in SECONDARY.iter().enumerate() {
        if (i as f64) < own { continue; }
        let Some(bi) = index_live(&out, g) else { continue };
        let d = derived(g);
        let mut s = rng_for(g);
        let inside_of = s.pick_weighted(d.inside, |x| x.1).unwrap().0;
        let Some(a) = live(&out, inside_of).cloned() else { continue };
        let thing: Vec<Entry> = d.things.iter().filter_map(|t| live(&out, t).cloned()).collect();
        if s.bool(0.5) || thing.is_empty() {
            let e = &mut out[bi];
            e.form = a.form.clone();
            e.ipa = a.ipa.clone();
            e.syllables = a.syllables;
            e.class = a.class.clone();
            e.rest.insert("sameWordAs".into(), id_of(&a));
            e.rest.insert("colexified".into(), json!({"with": inside_of, "key": format!("colour-{}", g)}));
            continue;
        }
        let t = s.pick(&thing).unwrap().clone();
        let syl = syllabify(&t.form, pt);
        let mut joined: Vec<Ph> = if syl.len() > 2 { crate::lexicon::compounds::first_syllables(&syl, 2) } else { t.form.clone() };
        joined.extend(a.form.iter().cloned());
        let form = repair_hiatus(&joined, Some(pt));
        let e = &mut out[bi];
        e.ipa = word_to_ipa(&form);
        e.class = Some(class_of(&form, &e.pos));
        e.syllables = Some(syllabify(&form, pt).len() as f64);
        e.form = form;
        e.rest.insert("colourDescribed".into(), json!(true));
        e.rest.insert("compoundOf".into(), json!({"head": a.id, "headGloss": a.gloss, "modifier": t.id, "modifierGloss": t.gloss, "year": null}));
    }
    out
}
fn index_live(entries: &[Entry], g: &str) -> Option<usize> {
    let p = |e: &Entry| truthy(e.get("paradigm"));
    entries.iter().position(|e| e.core && !e.retired() && !p(e) && e.gloss == g).or_else(|| entries.iter().position(|e| !e.retired() && !p(e) && e.gloss == g))
}

/// planColourGrowth's options.
pub struct GrowthOpts { pub from: f64, pub to: Option<f64>, pub rate: f64, pub exclude: IndexSet<String> }

/// `planColourGrowth(state, rngFor, {from, to, rate, exclude})`: replacement events.
pub fn plan_colour_growth(entries: &[Entry], rng_for: &dyn Fn(&str) -> Rng, o: &GrowthOpts) -> Vec<Value> {
    let end = o.to.unwrap_or(o.from);
    let years = jsmath::max(0.0, end - o.from);
    if years == 0.0 || years.is_nan() { return vec![]; }
    if colour_terms(entries).primary <= 4.0 { return vec![]; }
    let mut events = vec![];
    let mut at = o.from;
    for g in SECONDARY {
        let Some(b) = live(entries, g) else { continue };
        if o.exclude.contains(&b.id) { continue; }
        let own = !truthy(b.get("colourDescribed")) && !BASIC_COLOURS.iter().any(|c| *c != g && same_word(live(entries, c), Some(b)));
        if own { continue; }
        let mut r = rng_for(g);
        let left = jsmath::max(0.0, end - at);
        let p = 1.0 - jsmath::exp(-GROWTH * o.rate * (left / 1000.0));
        if !r.bool(p) { break; }
        let year = jsmath::round(at + left * r.float(0.1, 0.9));
        let d = derived(g);
        let head = live(entries, r.pick_weighted(d.inside, |x| x.1).unwrap().0);
        let thing: Vec<&Entry> = d.things.iter().filter_map(|t| live(entries, t)).collect();
        let Some(head) = head else { break };
        if thing.is_empty() { break; }
        let t = *r.pick(&thing).unwrap();
        events.push(json!({
            "year": year, "meaning": g, "from": b.id, "to": null, "strategy": "compound", "colour": g,
            "compound": {"head": head.id, "modifier": t.id},
            "note": format!("\"{}\" got a word of its own, \"{}-{}\" (Berlin and Kay: {})", g, t.gloss, head.gloss, if g == "brown" { "stage VI" } else { "stage VII" }),
            "shift": {"type": "colour-term", "attested": d.attested},
        }));
        at = year;
    }
    events
}

/// `keepColoursOnStage(events, entries)`.
pub fn keep_colours_on_stage(events: &[Value], entries: &[Entry]) -> Vec<Value> {
    let mut by_id: IndexMap<&str, &Entry> = IndexMap::default();
    for e in entries { by_id.insert(e.id.as_str(), e); }
    let get = |v: Option<&Value>| -> Option<&Entry> { v.and_then(|x| x.as_str()).and_then(|k| by_id.get(k).copied()) };
    let para = |e: &Entry| truthy(e.get("paradigm"));
    let covered = |e: Option<&Entry>| e.map_or(false, |e| SECONDARY.contains(&e.gloss.as_str()) && !e.retired() && !para(e) && (truthy(e.get("colourDescribed")) || truthy(e.get("sameWordAs"))));
    let kept: Vec<&Value> = events.iter().filter(|ev| !(covered(get(ev.get("from"))) && !truthy(ev.get("colour")))).collect();
    let mut out = vec![];
    for ev in &kept {
        out.push((*ev).clone());
        let Some(p) = get(ev.get("from")) else { continue };
        if !PRIMARY.contains(&p.gloss.as_str()) || truthy(ev.get("colour")) { continue; }
        let s = |v: Option<&Value>| v.map_or("undefined".to_string(), |x| x.js_str());
        let new_id: Value = match ev.get("to").filter(|v| !v.is_null()) {
            Some(v) => v.clone(),
            None => {
                let strategy = ev.get("strategy").and_then(|x| x.as_str());
                if strategy == Some("compound") && truthy(ev.get("compound")) { json!(format!("cmp:{}+{}", s(ev["compound"].get("modifier")), s(ev["compound"].get("head")))) }
                else if strategy == Some("fresh") && truthy(ev.get("fresh")) { json!(format!("{}+{}@{}", s(ev.get("from")), s(ev["fresh"].get("affix")), s(ev.get("year")))) }
                else { Value::Null }
            }
        };
        if !truthy(Some(&new_id)) { continue; }
        let pid = id_of(p);
        for e in entries {
            if !SECONDARY.contains(&e.gloss.as_str()) || e.retired() || para(e) || truthy(e.get("colourDescribed")) || !truthy(e.get("sameWordAs")) || e.get("sameWordAs") != Some(&pid) { continue; }
            if kept.iter().any(|x| x.get("from").and_then(|f| f.as_str()) == Some(e.id.as_str())) { continue; }
            let mut o = json!({"year": ev.get("year").cloned().unwrap_or(Value::Null), "meaning": e.gloss, "from": e.id, "to": new_id, "strategy": "neighbour", "colourFollows": p.gloss,
                "note": format!("\"{}\" followed \"{}\" to its new word, still without a word of its own (Berlin and Kay)", e.gloss, p.gloss)});
            if ev.get("year").is_none() { o.as_object_mut().unwrap().shift_remove("year"); }
            out.push(o);
        }
    }
    out
}
