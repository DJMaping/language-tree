//! js/engine/contact.js: loanwords, and why they can be dated. A foreign word is adapted to the borrower's sounds
//! (`nearest`, `adapt`), a contact chooses what it lends by the borrowability hierarchy and its kind
//! (`select_loans`), and `make_loans` builds the loans a borrowing arrow delivers.
//!
//! A state is read as [`CState`]: the entries, the inventory, the phonotactics and the borrower's word `shape`
//! (project.js soundsAt) — what these functions read of a language. A borrowing arrow is its JSON object.
//!
//! Phoneme identity: `foreignSounds` counts a sound once per word by `new Set(w.form)`, which is by OBJECT; two
//! objects with the same IPA in one word count twice. Here a form's phonemes are `Arc`s and are told apart by
//! pointer (`Arc::as_ptr`), so a caller that shares an `Arc` where the JS shares an object gets the same counts.
pub mod pidgin;
pub mod time;

use crate::contact::time::arrival_of;
use crate::features::word_to_ipa;
use crate::js::{self, JsStr};
use crate::jsmath;
use crate::lexicon::replacement::CORE_LOAN_CEILING;
use crate::lexicon::roots::class_of;
use crate::morphology::paradigm::is_irregular_class;
use crate::phonology::phonotactics::{is_legal_coda, repair_clusters, repair_hiatus, syllabify, PtView};
use crate::rng::{derive, Rng};
use crate::types::{truthy, Entry, Inventory, Ph, Phoneme, Rest};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Map, Value};

/// `BORROWABILITY`: the relative ease with which each word class is borrowed.
pub const BORROWABILITY: &[(&str, f64)] = &[("n", 1.0), ("adj", 0.45), ("v", 0.4), ("adv", 0.2), ("num", 0.1), ("adp", 0.06), ("pron", 0.02),
    ("conj", 0.02), ("dem", 0.01), ("interrog", 0.01), ("part", 0.02), ("neg", 0.005), ("quant", 0.05)];

/// `BORROWABILITY[pos] ?? 0.05`.
pub fn borrowability(pos: &str) -> f64 { BORROWABILITY.iter().find(|(k, _)| *k == pos).map_or(0.05, |x| x.1) }

/// `CORE_TAKE`: basic meanings a contact of strength 1 takes, relative to a superstrate.
const CORE_TAKE: &[(&str, f64)] = &[("superstrate", 1.0), ("loan", 1.2), ("substrate", 0.5), ("areal", 0.2)];

/// `LEXICAL_SCALE`.
pub const LEXICAL_SCALE: f64 = 3.5;
/// `MADE`: how readily a word made with one of the donor's endings is taken, against a plain word.
const MADE: f64 = 0.15;

/// One of `CONTACT_KINDS`.
pub struct ContactKind {
    pub key: &'static str,
    pub label: &'static str,
    pub rate: f64,
    pub domains: Option<&'static [&'static str]>,
    pub structural: bool,
    pub note: &'static str,
    pub analogue: &'static str,
}

/// `CONTACT_KINDS`, in the object's order.
pub const CONTACT_KINDS: &[ContactKind] = &[
    ContactKind { key: "substrate", label: "substrate", rate: 0.02, domains: Some(&["nature", "plant", "animal", "weather", "space", "agriculture"]), structural: false,
        note: "The language people shifted away from. Few words, and local ones — landscape, flora, fauna. Its real legacy is phonological, not lexical.",
        analogue: "Brythonic in English (few words, but the river names survive: Avon, Thames, Ouse)" },
    ContactKind { key: "superstrate", label: "superstrate", rate: 0.06, domains: Some(&["society", "war", "religion", "trade", "food", "craft", "cognition"]), structural: false,
        note: "An incoming elite, later absorbed. Prestige vocabulary: law, war, government, fine food.",
        analogue: "Norman French in English — beef, pork, court, judge, army, parliament, while cow, pig and swine stayed English" },
    ContactKind { key: "loan", label: "adstrate / loanwords", rate: 0.04, domains: None, structural: false,
        note: "Neighbours of roughly equal standing. Borrows freely, nouns first.",
        analogue: "Dutch and English across the North Sea; Japanese and Korean" },
    ContactKind { key: "areal", label: "areal / sprachbund", rate: 0.01, domains: Some(&["nature", "society", "trade"]), structural: true,
        note: "Convergence across a region regardless of ancestry. Transfers STRUCTURE more than words.",
        analogue: "The Balkan sprachbund: Albanian, Romanian, Bulgarian and Greek share a postposed article and a lost infinitive without sharing an ancestor" },
];

/// `CONTACT_KINDS[kind] || CONTACT_KINDS.loan`.
pub fn kind_spec(kind: &str) -> &'static ContactKind { CONTACT_KINDS.iter().find(|k| k.key == kind).unwrap_or(&CONTACT_KINDS[2]) }

/// `CONTACT_KINDS` as the JS object (the parity's consts case).
pub fn contact_kinds_value() -> Value {
    let mut m = Map::new();
    for k in CONTACT_KINDS {
        let mut o = Map::new();
        o.insert("label".into(), json!(k.label));
        o.insert("rate".into(), json!(k.rate));
        o.insert("domains".into(), match k.domains { Some(d) => json!(d), None => Value::Null });
        if k.structural { o.insert("structural".into(), json!(true)); }
        o.insert("note".into(), json!(k.note));
        o.insert("analogue".into(), json!(k.analogue));
        m.insert(k.key.into(), Value::Object(o));
    }
    Value::Object(m)
}

/// `WOLD`: the share of loans in each field of meaning on Earth.
const WOLD: &[(&str, f64)] = &[("religion", 41.0), ("craft", 37.0), ("dwelling", 37.0), ("society", 31.0), ("agriculture", 30.0), ("plant", 30.0),
    ("food", 30.0), ("war", 28.0), ("trade", 27.0), ("animal", 25.0), ("cognition", 24.0), ("tool", 24.0), ("action", 22.0), ("time", 23.0),
    ("speech", 22.0), ("nature", 20.0), ("weather", 20.0), ("quality", 20.0), ("colour", 20.0), ("kinship", 15.0), ("body", 14.0),
    ("perception", 11.0), ("space", 14.0), ("quantity", 13.0), ("motion", 15.0), ("person", 15.0), ("grammar", 5.0)];
fn wold(domain: &str) -> f64 { WOLD.iter().find(|(k, _)| *k == domain).map_or(20.0, |x| x.1) }

// ---------------------------------------------------------------------------------------------------------------
// A language as these functions read it
// ---------------------------------------------------------------------------------------------------------------

/// The borrower's word shape (project.js soundsAt `shape`): the longest onset and coda a twentieth of its words
/// have. A number the JS would read as `undefined` is NaN here; a null is 0 (`Math.max(1, null)` is 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape { pub onset: f64, pub coda: f64 }

impl Shape {
    /// From the JS value: `null`/absent is no shape (falsy); an object's keys read as numbers.
    pub fn from_value(v: Option<&Value>) -> Option<Shape> {
        let v = v?;
        if !truthy(Some(v)) { return None; }
        let n = |k: &str| match v.get(k) { None => f64::NAN, Some(Value::Null) => 0.0, Some(x) => x.as_f64().unwrap_or(f64::NAN) };
        Some(Shape { onset: n("onset"), coda: n("coda") })
    }
}

/// What contact.js reads of a language state: `{entries, inventory, phonotactics, shape}`.
#[derive(Clone)]
pub struct CState<'a> {
    pub entries: Vec<&'a Entry>,
    pub inventory: &'a Inventory,
    pub pt: PtView,
    pub shape: Option<Shape>,
    /// `later`: its sounds along the contact, where they changed (project.js contactEvent).
    pub later: Vec<(f64, &'a Inventory)>,
}

impl<'a> CState<'a> {
    pub fn new(entries: &'a [Entry], inventory: &'a Inventory, pt: PtView, shape: Option<Shape>) -> CState<'a> {
        CState { entries: entries.iter().collect(), inventory, pt, shape, later: vec![] }
    }
    /// `{ ...st, entries: st.entries.filter(f) }`.
    pub fn part(&self, f: impl Fn(&Entry) -> bool) -> CState<'a> {
        CState { entries: self.entries.iter().copied().filter(|e| f(e)).collect(), inventory: self.inventory, pt: self.pt.clone(), shape: self.shape, later: self.later.clone() }
    }
    /// `soundsThen(st, year)`: the borrower as it sounded when a word arrived.
    fn then(&self, year: f64) -> &'a Inventory {
        self.later.iter().filter(|x| x.0 <= year).last().map_or(self.inventory, |x| x.1)
    }
}

fn rest_truthy(e: &Entry, k: &str) -> bool { truthy(e.rest.get(k)) }

// ---------------------------------------------------------------------------------------------------------------
// Adapting a foreign word
// ---------------------------------------------------------------------------------------------------------------

const PLACE_ORDER: [&str; 13] = ["bilabial", "labiodental", "dental", "alveolar", "postalveolar", "retroflex", "alveolopalatal", "palatal", "velar",
    "labiovelar", "uvular", "pharyngeal", "glottal"];
const MANNER_ORDER: [&str; 7] = ["stop", "affricate", "fricative", "nasal", "trill", "tap", "approximant"];

fn index_of(list: &[&str], x: &str) -> f64 { list.iter().position(|y| *y == x).map_or(-1.0, |i| i as f64) }

fn tone0(t: Option<f64>) -> f64 { match t { Some(x) if x != 0.0 && !x.is_nan() => x, _ => 0.0 } }

/// `distance(a, b)`: two phonemes in feature space.
fn distance(a: &Phoneme, c: &Phoneme) -> f64 {
    if a.kind != c.kind { return 100.0; }
    if let (Some(x), Some(y)) = (a.vow(), c.vow()) {
        return jsmath::abs(x.height - y.height) * 1.4
            + jsmath::abs(x.back - y.back) * 1.2
            + (if x.round == y.round { 0.0 } else { 1.0 })
            + (if x.long == y.long { 0.0 } else { 0.6 })
            + (if x.nasal == y.nasal { 0.0 } else { 0.8 })
            + (if tone0(x.tone) == tone0(y.tone) { 0.0 } else { 0.3 });
    }
    let (Some(x), Some(y)) = (a.cons(), c.cons()) else { return f64::NAN };
    let dp = jsmath::abs(index_of(&PLACE_ORDER, &x.place) - index_of(&PLACE_ORDER, &y.place));
    let dm = jsmath::abs(index_of(&MANNER_ORDER, &x.manner) - index_of(&MANNER_ORDER, &y.manner));
    let sonorant = |m: &str| ["nasal", "trill", "tap", "approximant"].contains(&m);
    let class_gap = if sonorant(&x.manner) == sonorant(&y.manner) { 0.0 } else { 3.0 };
    dp * 0.8 + dm * 1.3 + class_gap
        + (if x.voice == y.voice { 0.0 } else { 1.1 })
        + (if x.lateral == y.lateral { 0.0 } else { 1.5 })
        + (if x.aspirated == y.aspirated { 0.0 } else { 0.5 })
        + (if x.palatalised == y.palatalised { 0.0 } else { 0.4 })
        + (if x.labialised == y.labialised { 0.0 } else { 0.4 })
}

/// `nearest(ph, inventory)`: the nearest segment the recipient language actually has (the phoneme itself when the
/// inventory has none of its type).
pub fn nearest(ph: &Ph, inventory: &Inventory) -> Ph {
    let pool = if ph.is_vowel() { &inventory.vowels } else { &inventory.consonants };
    if pool.is_empty() { return ph.clone(); }
    let mut best = &pool[0];
    let mut best_d = f64::INFINITY;
    for cand in pool {
        let d = distance(ph, cand);
        if d < best_d { best_d = d; best = cand; }
    }
    best.clone()
}

/// The phonotactics `adapt` repairs to: the borrower's own, its onsets and codas cut to the `shape` its words
/// have (`{...pt, onset: {...pt.onset, max, repair}, coda: {...pt.coda, max}}`).
pub fn shaped_pt(pt: &PtView, shape: Option<Shape>) -> PtView {
    let Some(s) = shape else { return pt.clone() };
    let mut p = pt.clone();
    p.has_onset = true;
    p.onset_max = Some(jsmath::min(pt.onset_max.unwrap_or(9.0), jsmath::max(1.0, s.onset)));
    p.repair = Some(match &pt.repair { Some(r) if r != "none" => r.clone(), _ => "epenthesis".into() });
    p.has_coda = true;
    p.coda_max = Some(jsmath::min(pt.coda_max.unwrap_or(9.0), s.coda));
    p
}

/// `adapt(form, recipientState, keep)`: each foreign segment replaced by the nearest native one (those in `keep`
/// kept), then the syllables repaired to the borrower's.
pub fn adapt(form: &[Ph], rec: &CState, keep: Option<&IndexSet<String>>) -> Vec<Ph> {
    adapt_in(form, rec.inventory, &rec.pt, rec.shape, keep)
}

/// `adapt` on the pieces of a state it reads.
pub fn adapt_in(form: &[Ph], inventory: &Inventory, pt0: &PtView, shape: Option<Shape>, keep: Option<&IndexSet<String>>) -> Vec<Ph> {
    let substituted: Vec<Ph> = form.iter().map(|ph| if keep.map_or(false, |k| k.contains(&ph.ipa)) { ph.clone() } else { nearest(ph, inventory) }).collect();
    let pt = shaped_pt(pt0, shape);
    let out = repair_hiatus(&substituted, Some(&pt));
    let out = repair_clusters(&out, Some(&pt));
    open_codas(out, inventory, &pt)
}

fn is_integer(x: Option<f64>) -> bool { x.map_or(false, |v| v.is_finite() && v.trunc() == v) }

/// `openCodas(form, recipientState)`: a closing consonant the borrower does not allow gets a vowel after it.
fn open_codas(form: Vec<Ph>, inventory: &Inventory, pt: &PtView) -> Vec<Ph> {
    if !is_integer(pt.coda_max) { return form; }
    let max = pt.coda_max.unwrap();
    let sylls = syllabify(&form, pt);
    if !sylls.iter().any(|x| (x.coda.len() as f64) > max || (x.coda.len() > 1 && !is_legal_coda(&x.coda, pt))) { return form; }
    let vs: Vec<&Ph> = inventory.vowels.iter().filter(|v| { let f = v.vow(); f.map_or(true, |f| !f.long && !f.nasal && tone0(f.tone) == 0.0) }).collect();
    let height = |v: &Ph| v.vow().map_or(f64::NAN, |f| f.height);
    let back = |v: &Ph| v.vow().map_or(f64::NAN, |f| f.back);
    let v = vs.iter().find(|x| height(x) == 1.0 && back(x) == 1.0).or_else(|| vs.iter().find(|x| height(x) == 1.0)).or_else(|| vs.first());
    let Some(v) = v.map(|v| (*v).clone()) else { return form };
    let mut out = vec![];
    for x in &sylls {
        let mut keep_n = x.coda.len();
        while (keep_n as f64) > max || (keep_n > 1 && !is_legal_coda(&x.coda[..keep_n], pt)) { keep_n -= 1; }
        if let Some(a) = &x.appendix { out.extend(a.iter().cloned()); }
        out.extend(x.onset.iter().cloned());
        out.extend(x.nucleus.iter().cloned());
        out.extend(x.coda[..keep_n].iter().cloned());
        for c in &x.coda[keep_n..] { out.push(c.clone()); out.push(v.clone()); }
    }
    out
}

/// `marked(ph)`: a rare kind of sound (pharyngeal, uvular, labial-velar, ejective, "th").
fn marked(ph: &Phoneme) -> bool {
    let Some(f) = ph.cons() else { return false };
    ["pharyngeal", "uvular", "labiovelar"].contains(&f.place.as_str()) || f.glottalised || (f.place == "dental" && f.manner == "fricative")
}

/// `foreignSounds(words, recipientState, kind, strength, rng)`: the foreign consonants a heavy contact leaves.
fn foreign_sounds(words: &[&Entry], rec: &CState, kind: &str, strength: f64, rng: &mut Rng) -> IndexSet<String> {
    let mut kept = IndexSet::default();
    if kind == "substrate" || strength < 1.5 { return kept; }
    let have: IndexSet<&str> = rec.inventory.consonants.iter().map(|c| c.ipa.as_str()).collect();
    let mut n: IndexMap<String, f64> = IndexMap::default();
    let mut seg: IndexMap<String, Ph> = IndexMap::default();
    for w in words {
        // new Set(w.form): each phoneme OBJECT once
        let mut seen: Vec<*const Phoneme> = vec![];
        for ph in &w.form {
            let p = std::sync::Arc::as_ptr(ph);
            if seen.contains(&p) { continue; }
            seen.push(p);
            if !ph.is_consonant() || have.contains(ph.ipa.as_str()) { continue; }
            *n.entry(ph.ipa.clone()).or_insert(0.0) += 1.0;
            seg.insert(ph.ipa.clone(), ph.clone());
        }
    }
    let p = jsmath::min(0.5, jsmath::max(0.0, 0.25 * (strength - 1.5)));
    let most = if strength >= 3.0 { 2 } else { 1 };
    let cons = &rec.inventory.consonants;
    let often = jsmath::max(3.0, words.len() as f64 / 20.0);
    let mut keys: Vec<String> = n.keys().cloned().collect();
    keys.sort_by(|a, b| js::ord(js::or_cmp(n[b] - n[a], || js::locale_compare(a, b))));
    for ipa in keys {
        if kept.len() >= most || n[&ipa] < often { break; }
        let ph = &seg[&ipa];
        let f = ph.cons().unwrap();
        let fits = cons.iter().any(|c| c.cons().map_or(false, |c| c.manner == f.manner && c.lateral == f.lateral && c.voice == f.voice))
            || cons.iter().any(|c| c.cons().map_or(false, |c| c.place == f.place && c.manner == f.manner && c.lateral == f.lateral));
        if fits && rng.bool(p * (if marked(ph) { 0.3 } else { 1.0 })) { kept.insert(ipa); }
    }
    kept
}

// ---------------------------------------------------------------------------------------------------------------
// Selecting what gets borrowed
// ---------------------------------------------------------------------------------------------------------------

/// selectLoans' `opts`: `wold` (every field open, by Earth's borrowability) and `stable` (each meaning by a draw
/// of its own, on streams under this label).
#[derive(Clone, Debug, Default)]
pub struct SelOpts { pub wold: bool, pub stable: Option<String> }

fn includes(d: Option<&[&str]>, x: &str) -> bool { d.map_or(false, |d| d.contains(&x)) }

/// `selectLoans(donorState, kind, rng, count, strength, coreWant, opts)`: which of the donor's words are borrowed.
pub fn select_loans<'a>(donor: &CState<'a>, kind: &str, rng: &mut Rng, count: f64, strength: f64, core_want: f64, opts: &SelOpts) -> Vec<&'a Entry> {
    let spec = kind_spec(kind);
    let by_field = |e: &Entry| if opts.wold { wold(&e.domain) / 25.0 * (if includes(spec.domains, &e.domain) { 1.5 } else { 1.0 }) } else { 1.0 };
    let pool: Vec<&'a Entry> = donor.entries.iter().copied().filter(|e| {
        if rest_truthy(e, "retired") || rest_truthy(e, "restricted") { return false; }
        if rest_truthy(e, "paradigm") || rest_truthy(e, "classifier") || e.id.starts_with("para:") || e.id.starts_with("clf:") { return false; }
        if e.core && e.rank < 120.0 { return false; }
        if spec.domains.is_some() && !opts.wold && !includes(spec.domains, &e.domain) { return false; }
        borrowability(&e.pos) > 0.02
    }).collect();
    if pool.is_empty() { return vec![]; }

    let mut chosen: Vec<&'a Entry> = vec![];
    let mut seen: IndexSet<&str> = IndexSet::default();
    let weight = |x: &Entry| borrowability(&x.pos) * by_field(x) * (if x.derived_from.is_some() { MADE } else { 1.0 });
    let stable = opts.stable.as_ref().filter(|s| !s.is_empty());
    if let Some(stable) = stable {
        let total = pool.iter().fold(0.0, |s, x| s + weight(x));
        for e in &pool {
            if seen.contains(e.id.as_str()) { continue; }
            if derive(&[stable.as_str(), &e.gloss, &e.pos]).float(0.0, 1.0) >= jsmath::min(0.95, (count * weight(e)) / total) { continue; }
            seen.insert(&e.id);
            chosen.push(e);
        }
    } else {
        let mut i = 0.0;
        while i < count * 8.0 && (chosen.len() as f64) < count {
            i += 1.0;
            let Some(e) = rng.pick_weighted(&pool, |x| weight(x)).copied() else { continue };
            if seen.contains(e.id.as_str()) { continue; }
            seen.insert(&e.id);
            chosen.push(e);
        }
    }
    let floor = jsmath::max(40.0, 120.0 - 30.0 * jsmath::max(0.0, strength - 1.0));
    let any_domain = strength >= 1.5;
    let band: Vec<&'a Entry> = donor.entries.iter().copied().filter(|e| e.core && !rest_truthy(e, "retired") && !rest_truthy(e, "restricted") && !seen.contains(e.id.as_str())
        && !rest_truthy(e, "paradigm") && !rest_truthy(e, "classifier")
        && e.rank >= floor && (any_domain || spec.domains.is_none() || includes(spec.domains, &e.domain))
        && borrowability(&e.pos) > (if strength >= 3.0 { 0.005 } else { 0.02 })).collect();
    let want = jsmath::min(band.len() as f64, core_want);
    let mut i = 0.0;
    while i < want * 4.0 && want != 0.0 && !want.is_nan() && !band.is_empty() {
        i += 1.0;
        let Some(e) = rng.pick_weighted(&band, |x| borrowability(&x.pos) * jsmath::min(4.0, x.rank / 100.0)).copied() else { continue };
        if seen.contains(e.id.as_str()) { continue; }
        seen.insert(&e.id);
        chosen.push(e);
        if (chosen.len() as f64) >= count + want { break; }
    }
    chosen
}

// ---------------------------------------------------------------------------------------------------------------
// The loans a contact delivers
// ---------------------------------------------------------------------------------------------------------------

fn clamp_strength(b: &Value) -> f64 {
    match b.get("strength") {
        None | Some(Value::Null) => 1.0,
        Some(s) => jsmath::max(0.0, jsmath::min(5.0, num(s))),
    }
}
/// A JS value used as a number (`+x` for the shapes the arrows hold).
fn num(v: &Value) -> f64 {
    match v { Value::Number(n) => n.as_f64().unwrap(), Value::Bool(b) => if *b { 1.0 } else { 0.0 }, Value::Null => 0.0, Value::String(s) => js::str_to_num(s), _ => f64::NAN }
}
/// `b.kind || 'loan'`.
fn kind_of(b: &Value) -> String { if truthy(b.get("kind")) { b["kind"].js_str() } else { "loan".into() } }
/// Insert `k: v` unless v is undefined (`None`): a key set to `undefined` does not appear in the JSON.
fn put(m: &mut Map<String, Value>, k: &str, v: Option<&Value>) { if let Some(v) = v { m.insert(k.into(), v.clone()); } }

/// A new entry with the fixed keys contact.js writes in its order (`id, form, ipa, gloss, pos, domain, core, rank,
/// zipf, class, syllables, irregular, derivedFrom`), the rest after.
pub(crate) fn new_entry(id: String, form: Vec<Ph>, gloss: String, pos: String, domain: String, rank: f64, class: Option<Option<String>>, syllables: f64, rest: Rest) -> Entry {
    Entry::new(crate::types::EntryData { id, ipa: word_to_ipa(&form), form, gloss, pos, domain, core: false, rank, zipf: Some(0.0), class, syllables: Some(syllables), shape: None,
        stress_index: None, irregular: false, derived_from: None, rest, key_order: Default::default() })
}

fn quiet_relic(e: &Entry) -> bool { truthy(e.loan().and_then(|l| l.get("relic"))) || truthy(e.get("faith").and_then(|f| f.get("grammar"))) }

/// `asNeighboursKnow(st)`'s words a relic displaced, given back (None: the state as it is).
fn given_back(st: &CState) -> Option<Vec<Entry>> {
    if !st.entries.iter().any(|e| truthy(e.get("beforeRelic")) || quiet_relic(e)) { return None; }
    Some(st.entries.iter().filter(|e| !quiet_relic(e) && truthy(e.get("beforeRelic"))).map(|e| crate::lexicon::relics::unwin(e)).collect())
}
/// `asNeighboursKnow(st)`: a state without its relic and learned-grammar words, each word a relic displaced given back.
fn as_neighbours_know<'a>(st: &CState<'a>, back: &'a [Entry]) -> CState<'a> {
    let mut k = 0;
    let mut entries = vec![];
    for e in &st.entries {
        if quiet_relic(e) { continue; }
        if !truthy(e.get("beforeRelic")) { entries.push(*e); continue; }
        entries.push(&back[k]);
        k += 1;
    }
    CState { entries, inventory: st.inventory, pt: st.pt.clone(), shape: st.shape, later: st.later.clone() }
}

/// `makeLoans(donorState, recipientState, borrowing, rng)`: the loanwords a contact event delivers. Both languages as
/// a neighbour knows them: without the dead dialects' words and the holy languages' learned ones (lexicon/relics.js).
pub fn make_loans(donor: &CState, rec: &CState, borrowing: &Value, rng: &mut Rng) -> Vec<Entry> {
    let (db, rb) = (given_back(donor), given_back(rec));
    if db.is_none() && rb.is_none() { return make_loans_known(donor, rec, borrowing, rng); }
    let d = match &db { Some(b) => as_neighbours_know(donor, b), None => CState { entries: donor.entries.clone(), inventory: donor.inventory, pt: donor.pt.clone(), shape: donor.shape, later: vec![] } };
    let r = match &rb { Some(b) => as_neighbours_know(rec, b), None => CState { entries: rec.entries.clone(), inventory: rec.inventory, pt: rec.pt.clone(), shape: rec.shape, later: rec.later.clone() } };
    make_loans_known(&d, &r, borrowing, rng)
}

fn make_loans_known(donor: &CState, rec: &CState, borrowing: &Value, rng: &mut Rng) -> Vec<Entry> {
    let has_wider = |st: &CState| st.entries.iter().any(|e| rest_truthy(e, "wider"));
    let wold = SelOpts { wold: true, stable: None };
    if !has_wider(donor) && !has_wider(rec) { return loans_from(donor, rec, borrowing, rng, &wold); }
    let older = loans_from(&donor.part(|e| !rest_truthy(e, "wider")), &rec.part(|e| !rest_truthy(e, "wider")), borrowing, rng, &wold);
    let wd = donor.part(|e| rest_truthy(e, "wider"));
    let wr = rec.part(|e| rest_truthy(e, "wider"));
    if wd.entries.is_empty() || wr.entries.is_empty() { return older; }
    let held: IndexSet<String> = rec.entries.iter().filter(|e| !rest_truthy(e, "wider") && !e.retired()).map(|e| format!("{}|{}", e.gloss, e.pos)).collect();
    let bid = borrowing.get("id").map_or("undefined".to_string(), |v| v.js_str());
    let mut wrng = derive(&[&bid, "wider-loans"]);
    let wider: Vec<Entry> = loans_from(&wd, &wr, borrowing, &mut wrng, &SelOpts { wold: true, stable: Some(format!("{}:wider-loan", bid)) })
        .into_iter().filter(|l| !held.contains(&format!("{}|{}", l.gloss, l.pos))).collect();
    let mut lacks: IndexSet<String> = rec.entries.iter().filter(|e| !e.retired() && !rest_truthy(e, "paradigm")).map(|e| e.gloss.clone()).collect();
    for l in &wider { lacks.insert(l.gloss.clone()); }
    let strength = clamp_strength(borrowing);
    let mut species = vec![];
    for d in &donor.entries {
        if !rest_truthy(d, "species") || d.retired() || rest_truthy(d, "paradigm") || lacks.contains(&d.gloss) { continue; }
        if !derive(&[&bid, "species", &d.gloss]).bool(jsmath::min(0.9, 0.5 * strength) * share_of(borrowing)) { continue; }
        let arrives = arrival_of(borrowing, &d.gloss, &d.pos);
        let form = adapt_in(&d.form, rec.then(arrives.unwrap_or(f64::NAN)), &rec.pt, rec.shape, None);
        if form.is_empty() { continue; }
        lacks.insert(d.gloss.clone());
        let mut loan = Map::new();
        put(&mut loan, "from", borrowing.get("fromId"));
        put(&mut loan, "borrowingId", borrowing.get("id"));
        loan.insert("kind".into(), json!(kind_of(borrowing)));
        loan.insert("strength".into(), json!(strength));
        if let Some(y) = arrives { loan.insert("year".into(), year_value(y)); }
        put(&mut loan, "label", borrowing.get("label"));
        loan.insert("donorForm".into(), json!(d.ipa));
        loan.insert("adapted".into(), json!(word_to_ipa(&form) != d.ipa));
        let mut sp = match d.rest.get("species") { Some(Value::Object(o)) => o.clone(), _ => Map::new() };
        sp.insert("how".into(), json!("contact"));
        let mut rest = Rest::new();
        rest.insert("loan".into(), Value::Object(loan));
        if let Some(y) = arrives { rest.insert("enteredAt".into(), year_value(y)); }
        rest.insert("species".into(), Value::Object(sp));
        rest.insert("wider".into(), json!(true));
        let syl = syllabify(&form, &rec.pt).len() as f64;
        let class = Some(class_of(&form, &d.pos));
        species.push(new_entry(format!("loan:{}:{}", bid, d.id), form, d.gloss.clone(), d.pos.clone(), d.domain.clone(), d.rank, class, syl, rest));
    }
    let mut out = older;
    for mut l in wider { l.rest.insert("wider".into(), json!(true)); out.push(l); }
    out.extend(species);
    out
}

/// `borrowing.share ?? 1`.
fn share_of(b: &Value) -> f64 { b.get("share").filter(|v| !v.is_null()).map_or(1.0, num) }
fn year_value(y: f64) -> Value { crate::project::state::num(y) }

fn str_or<'a>(e: &'a Entry, k: &str) -> Option<String> { e.rest.get(k).filter(|v| !v.is_null()).map(|v| v.js_str()) }

fn loans_from(donor: &CState, rec: &CState, borrowing: &Value, rng: &mut Rng, opts: &SelOpts) -> Vec<Entry> {
    let kind = kind_of(borrowing);
    let spec = kind_spec(&kind);
    let strength = clamp_strength(borrowing);
    let part = share_of(borrowing);
    let count = jsmath::max(1.0, jsmath::round(rec.entries.len() as f64 * spec.rate * LEXICAL_SCALE * strength * part));
    let core: Vec<&Entry> = rec.entries.iter().copied().filter(|e| e.core && !e.retired() && !rest_truthy(e, "paradigm") && !rest_truthy(e, "sameWordAs")).collect();
    let native: IndexSet<String> = core.iter().map(|e| format!("{}|{}", e.gloss, e.pos)).collect();
    let loaned = if !core.is_empty() { core.iter().filter(|e| rest_truthy(e, "loan")).count() as f64 / core.len() as f64 } else { 0.0 };
    let room = jsmath::max(0.0, 1.0 - loaned / CORE_LOAN_CEILING);
    let take = CORE_TAKE.iter().find(|(k, _)| *k == kind).map_or(0.0, |x| x.1) * 0.01 * jsmath::pow(strength, 1.5) * core.len() as f64 * part;
    let words = select_loans(donor, &kind, rng, count, strength, jsmath::round(take / 0.5), opts);
    let kept = foreign_sounds(&words, rec, &kind, strength, rng);
    let gloss_of = |w: &Entry| str_or(w, "retiredGloss").or_else(|| str_or(w, "restrictedFrom")).unwrap_or_else(|| w.gloss.clone());
    let eligible: Vec<&str> = words.iter().filter(|w| w.core && native.contains(&format!("{}|{}", gloss_of(w), w.pos))).map(|w| w.id.as_str()).collect();
    let eligible = rng.shuffle(&eligible);
    let n = jsmath::round(take * room);
    let n = if n.is_nan() || n <= 0.0 { 0 } else { (n as usize).min(eligible.len()) };
    let wins: IndexSet<&str> = eligible[..n].iter().copied().collect();
    let label = if truthy(borrowing.get("label")) { borrowing["label"].clone() } else { json!(spec.label) };
    let bid = borrowing.get("id").map_or("undefined".to_string(), |v| v.js_str());

    words.iter().map(|w| {
        let gloss = gloss_of(w);
        let arrives = arrival_of(borrowing, &gloss, &w.pos);
        let form = adapt_in(&w.form, rec.then(arrives.unwrap_or(f64::NAN)), &rec.pt, rec.shape, Some(&kept));
        let displaces = wins.contains(w.id.as_str());
        let class = match &w.class {
            Some(Some(c)) if !c.is_empty() && is_irregular_class(c) => match w.rest.get("baseClass").filter(|v| !v.is_null()) {
                Some(b) => Some(Some(b.js_str())),
                None => Some(class_of(&form, &w.pos)),
            },
            other => other.clone(),
        };
        let syl = syllabify(&form, &rec.pt).len() as f64;
        let ipa = word_to_ipa(&form);
        let mut loan = Map::new();
        put(&mut loan, "from", borrowing.get("fromId"));
        put(&mut loan, "borrowingId", borrowing.get("id"));
        loan.insert("kind".into(), json!(kind));
        loan.insert("strength".into(), json!(strength));
        if let Some(y) = arrives { loan.insert("year".into(), year_value(y)); }
        loan.insert("label".into(), label.clone());
        loan.insert("donorForm".into(), json!(w.ipa));
        loan.insert("adapted".into(), json!(ipa != w.ipa));
        if displaces { loan.insert("displaces".into(), json!(true)); }
        if !kept.is_empty() && form.iter().any(|ph| kept.contains(&ph.ipa)) {
            let mut s: IndexSet<String> = IndexSet::default();
            for ph in &form { if kept.contains(&ph.ipa) { s.insert(ph.ipa.clone()); } }
            loan.insert("sounds".into(), json!(s.into_iter().collect::<Vec<_>>()));
        }
        let mut rest = Rest::new();
        rest.insert("loan".into(), Value::Object(loan));
        if let Some(y) = arrives { rest.insert("enteredAt".into(), year_value(y)); }
        new_entry(format!("loan:{}:{}", bid, w.id), form, gloss, w.pos.clone(), w.domain.clone(), jsmath::max(150.0, w.rank), class, syl, rest)
    }).collect()
}

/// `arealFeatures(donorState, recipientState)`: the structural features an areal contact transfers.
pub fn areal_features(donor: &CState, rec: &CState) -> Vec<Value> {
    let mut out = vec![];
    let toned = |inv: &Inventory| inv.vowels.iter().any(|v| v.vow().map_or(false, |f| tone0(f.tone) != 0.0));
    if toned(donor.inventory) && !toned(rec.inventory) {
        out.push(json!({"feature": "tone", "note": "the donor is tonal and the recipient is not — tone spreads areally, which is how Mainland SE Asia became a tone area across four unrelated families"}));
    }
    let dc = donor.pt.coda_allowed.as_ref().map_or(0.0, |a| a.len() as f64);
    let rc = rec.pt.coda_allowed.as_ref().map_or(0.0, |a| a.len() as f64);
    if jsmath::abs(dc - rc) >= 3.0 {
        out.push(json!({"feature": "syllable canon", "note": format!("donor licenses {} coda types, recipient {} — syllable structure converges in long contact", js::num_to_string(dc), js::num_to_string(rc))}));
    }
    out
}

/// One stratum of `strata`: the loan record spread, the words, and the dated changes escaped.
pub struct Stratum<'a> { pub loan: Map<String, Value>, pub words: Vec<&'a Entry>, pub rules_escaped: Vec<&'a Value> }

impl Stratum<'_> {
    /// `{ ...e.loan, words, rulesEscaped }`.
    pub fn to_value(&self) -> Value {
        let mut m = self.loan.clone();
        m.insert("words".into(), Value::Array(self.words.iter().map(|e| serde_json::to_value(e).unwrap()).collect()));
        m.insert("rulesEscaped".into(), Value::Array(self.rules_escaped.iter().map(|r| (*r).clone()).collect()));
        Value::Object(m)
    }
    fn year(&self) -> Option<&Value> { self.loan.get("year").filter(|v| !v.is_null()) }
}

/// `strata(entries, changeSetsByYear)`: a language's loans grouped by contact event, earliest first.
pub fn strata<'a>(entries: &'a [Entry], change_sets: &'a [Value]) -> Vec<Stratum<'a>> {
    let mut by_event: IndexMap<String, Stratum<'a>> = IndexMap::default();
    for e in entries {
        let Some(loan) = e.loan() else { continue };
        if !truthy(Some(loan)) { continue; }
        // a Map keyed by the value itself: undefined, null and strings are different keys
        let key = match loan.get("borrowingId") { None => "\u{0}u".to_string(), Some(Value::String(s)) => format!("s{}", s), Some(v) => format!("v{}", js::stringify(v)) };
        let st = by_event.entry(key).or_insert_with(|| Stratum { loan: loan.as_object().cloned().unwrap_or_default(), words: vec![], rules_escaped: vec![] });
        st.words.push(e);
        // a contact's words come over generations: the layer is dated by its first
        if let Some(y) = loan.get("year").filter(|v| !v.is_null()) {
            if st.year().map_or(true, |s| num(y) < num(s)) { st.loan.insert("year".into(), y.clone()); }
        }
    }
    for s in by_event.values_mut() {
        let sy = s.year().map(num);
        s.rules_escaped = change_sets.iter().filter(|r| {
            let ry = r.get("year").filter(|v| !v.is_null()).map(num);
            match (ry, sy) { (Some(a), Some(b)) => a < b, _ => false }
        }).collect();
    }
    let mut out: Vec<Stratum<'a>> = by_event.into_values().collect();
    out.sort_by(|a, b| {
        let ya = a.year().map_or(0.0, num);
        let yb = b.year().map_or(0.0, num);
        js::ord(ya - yb)
    });
    out
}
