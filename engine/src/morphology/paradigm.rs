//! js/engine/morphology/paradigm.js: inflectional paradigms stored as whole inflected words (one exemplar per class),
//! built at the proto stage and carried through every sound change as lexicon entries, then read back into tables.
use crate::features::{word_to_ipa, word_to_ipa_stressed};
use crate::js::{self, JsStr, KeyOrder};
use crate::morphology::gender::gender_of_class;
use crate::phonology::phonotactics::{repair_hiatus, syllabify, PtView};
use crate::rng::Rng;
use crate::types::{truthy, Categories, Cell, Entry, InflectionClass, Paradigm, Ph, Rest, Word};
use crate::fx::{IndexMap, IndexSet};
use serde::Serialize;
use serde_json::{json, Value};

// ---------------------------------------------------------------------------------------------------------------
// Categories
// ---------------------------------------------------------------------------------------------------------------

/// A point on the morphological type scale: `{label, cases, numbers, tenses, note}`.
#[derive(Clone, Copy, Debug)]
pub struct MorphType { pub label: &'static str, pub cases: &'static [&'static str], pub numbers: &'static [&'static str], pub tenses: &'static [&'static str], pub note: &'static str }

/// MORPH_TYPES, in its key order.
pub const MORPH_TYPES: &[(&str, MorphType)] = &[
    ("isolating", MorphType { label: "isolating", cases: &[], numbers: &["SG"], tenses: &[],
        note: "Grammatical relations are carried by word order and particles, not by endings. Mandarin, Vietnamese, Yoruba." }),
    ("agglutinative", MorphType { label: "agglutinative", cases: &["NOM", "ACC", "GEN", "DAT", "LOC"], numbers: &["SG", "PL"], tenses: &["PRS", "PST"],
        note: "One affix, one meaning, stacked transparently. Turkish, Finnish, Swahili, Quechua." }),
    ("fusional", MorphType { label: "fusional", cases: &["NOM", "ACC", "GEN", "DAT", "ABL"], numbers: &["SG", "PL"], tenses: &["PRS", "PST"],
        note: "One ending carries several categories at once and cannot be segmented. Latin, Russian, Greek." }),
    ("polysynthetic", MorphType { label: "polysynthetic", cases: &["ABS", "ERG", "GEN", "DAT", "LOC", "INS"], numbers: &["SG", "DU", "PL"], tenses: &["PRS", "PST", "FUT"],
        note: "Whole clauses inside a word: the verb marks its subject and its object, and takes common objects into itself (morphology/incorporation.js). Inuktitut, Mohawk, Chukchi." }),
];

/// `MORPH_TYPES[type]`
pub fn morph_type(t: &str) -> Option<&'static MorphType> { MORPH_TYPES.iter().find(|(k, _)| *k == t).map(|(_, v)| v) }

/// CASE_NOTES, in its key order.
pub const CASE_NOTES: &[(&str, &str)] = &[
    ("NOM", "nominative \u{2014} the subject"), ("ACC", "accusative \u{2014} the object"),
    ("ERG", "ergative \u{2014} the agent of a transitive verb"), ("ABS", "absolutive \u{2014} the subject of an intransitive, and the object of a transitive"),
    ("GEN", "genitive \u{2014} possession"), ("DAT", "dative \u{2014} the recipient"),
    ("LOC", "locative \u{2014} place"), ("ABL", "ablative \u{2014} source"), ("INS", "instrumental \u{2014} the means"),
    ("COM", "comitative \u{2014} together with"), ("ALL", "allative \u{2014} motion to"), ("ELA", "elative \u{2014} out of"),
    ("ILL", "illative \u{2014} into"), ("ESS", "essive \u{2014} as, in the state of"), ("PRT", "partitive \u{2014} part of, some of"),
    ("TRA", "translative \u{2014} becoming"), ("VOC", "vocative \u{2014} addressing someone"),
    ("ADE", "adessive \u{2014} on, at"), ("ABE", "abessive \u{2014} without"), ("SUP", "superessive \u{2014} on top of"),
    ("INE", "inessive \u{2014} inside"),
];

/// DEFAULT_MORPHOLOGY as the JS object.
pub fn default_morphology() -> Value {
    json!({"type": "agglutinative", "alignment": "nom-acc", "cases": null, "numbers": null, "tenses": null,
        "persons": ["1SG", "2SG", "3SG", "1PL", "2PL", "3PL"]})
}

/// The subject>object cells of a polysynthetic verb.
pub const TRANSITIVE: [&str; 3] = ["1SG>3SG", "3SG>1SG", "3SG>3SG"];

fn strs_of(v: &Value) -> Vec<String> { v.as_array().map(|a| a.iter().map(|x| x.js_str()).collect()).unwrap_or_default() }
fn nn(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !x.is_null()) }

/// `resolveCategories(config)`: a config (with an optional `morphology`) as a concrete category inventory.
pub fn resolve_categories(config: &Value) -> Categories {
    let mut m = default_morphology().as_object().unwrap().clone();
    let cm = config.get("morphology").filter(|x| truthy(Some(x)));
    if let Some(Value::Object(o)) = cm { for (k, v) in o { m.insert(k.clone(), v.clone()); } }
    let get = |k: &str| m.get(k);
    let m_type = get("type").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
    let t = morph_type(&m_type).unwrap_or_else(|| morph_type("agglutinative").unwrap());
    let cases: Vec<String> = match nn(get("cases")) { Some(v) => strs_of(v), None => t.cases.iter().map(|s| s.to_string()).collect() };
    let cfg_persons = truthy(cm.and_then(|c| c.get("persons")));
    let m_persons = get("persons").map(strs_of).unwrap_or_default();
    let persons: Vec<String> = if m_type == "isolating" && !cfg_persons { vec![] }
        else if (m_type == "polysynthetic" || truthy(get("objectAgreement"))) && !cfg_persons {
            m_persons.iter().cloned().chain(TRANSITIVE.iter().map(|s| s.to_string())).collect()
        } else { m_persons };
    let alignment = get("alignment").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
    let core: [&str; 2] = if alignment == "erg-abs" { ["ABS", "ERG"] } else { ["NOM", "ACC"] };
    let resolved: Vec<String> = if !cases.is_empty() {
        core.iter().map(|s| s.to_string()).chain(cases.iter().filter(|c| !["NOM", "ACC", "ABS", "ERG"].contains(&c.as_str())).cloned()).collect()
    } else { vec![] };
    let or_str = |k: &str, d: &str| nn(get(k)).map(|v| v.js_str()).unwrap_or_else(|| d.to_string());
    Categories {
        kind: m_type,
        type_note: t.note.to_string(),
        alignment,
        gender: or_str("gender", "none"),
        genders: nn(get("genders")).and_then(|v| v.as_array().cloned()).unwrap_or_default(),
        cases: resolved,
        numbers: match nn(get("numbers")) { Some(v) => strs_of(v), None => t.numbers.iter().map(|s| s.to_string()).collect() },
        tenses: match nn(get("tenses")) { Some(v) => strs_of(v), None => t.tenses.iter().map(|s| s.to_string()).collect() },
        persons,
        person_position: or_str("personPosition", "suffix"),
        tense_position: or_str("tensePosition", "suffix"),
        agreement: or_str("agreement", "subject"),
        noun_class_prefix: truthy(get("nounClassPrefix")) && get("gender").and_then(|g| g.as_str()) == Some("classes"),
        rest: Rest::new(),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Building the endings
// ---------------------------------------------------------------------------------------------------------------

/// One weighted segment of a pool: `{ph, w}`.
#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct PoolItem { pub ph: Ph, pub w: f64 }

/// The weighted segment pools the proto draws its words and affixes from (lexicon/roots.js buildPools).
#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct Pools { pub onsets: Vec<PoolItem>, pub codas: Vec<PoolItem>, pub vowels: Vec<PoolItem> }

fn pick_w<'a>(rng: &mut Rng, pool: &'a [PoolItem]) -> &'a PoolItem { rng.pick_weighted(pool, |x| x.w).expect("a pool item") }

/// `makePrefix(pools, rng)`: a class prefix, CV or a vowel alone.
pub fn make_prefix(pools: &Pools, rng: &mut Rng) -> Word {
    let v = pick_w(rng, &pools.vowels).ph.clone();
    if rng.bool(0.25) { return vec![v]; }
    let c = pick_w(rng, &pools.onsets).ph.clone();
    vec![c, v]
}

/// `makeEnding(pools, rng, {zeroAllowed})`: one inflectional ending, -V, -VC or -CV (or nothing).
pub fn make_ending(pools: &Pools, rng: &mut Rng, zero_allowed: bool) -> Word {
    if zero_allowed && rng.bool(0.7) { return vec![]; }
    let v = pick_w(rng, &pools.vowels).ph.clone();
    let c = pick_w(rng, if !pools.codas.is_empty() { &pools.codas } else { &pools.onsets }).ph.clone();
    let roll = rng.next();
    if roll < 0.35 { return vec![v]; }
    if roll < 0.75 { return vec![v, c]; }
    vec![c, v]
}

/// An ending: a plain list of segments, or the parts before and after the stem (`{pre, post}`).
#[derive(Clone, Debug, PartialEq)]
pub enum Ending { Word(Word), Split { pre: Word, post: Word } }

impl Serialize for Ending {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Ending::Word(w) => w.serialize(s),
            Ending::Split { pre, post } => json!({"pre": pre, "post": post}).serialize(s),
        }
    }
}

/// The agglutinating morphs: one per category value (`{number, case, tense, person, object?, gender?}`).
#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct Morphs {
    pub number: IndexMap<String, Word>,
    pub case: IndexMap<String, Word>,
    pub tense: IndexMap<String, Word>,
    pub person: IndexMap<String, Word>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<IndexMap<String, Word>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender: Option<IndexMap<String, Word>>,
}

/// `stacked.x[k]`, which the JS spreads (spreading undefined throws).
fn morph<'a>(m: &'a IndexMap<String, Word>, k: &str) -> &'a Word { m.get(k).unwrap_or_else(|| panic!("undefined is not iterable (morph {})", k)) }

/// endingsFor: the ending table of one class.
fn endings_for(cats: &Categories, pools: &Pools, rng: &mut Rng, pos: &str, stacked: Option<&Morphs>) -> IndexMap<String, Ending> {
    let mut cells: IndexMap<String, Ending> = IndexMap::default();
    if pos == "adj" {
        for (gi, g) in cats.genders.iter().enumerate() {
            for (ni, n) in cats.numbers.iter().enumerate() {
                let e = match stacked {
                    Some(st) => {
                        let mut w: Word = st.gender.as_ref().and_then(|m| m.get(&g.js_str())).cloned().unwrap_or_default();
                        w.extend(morph(&st.number, n).iter().cloned());
                        w
                    }
                    None => make_ending(pools, rng, gi == 0 && ni == 0),
                };
                cells.insert(format!("{}.{}", g.js_str(), n), Ending::Word(e));
            }
        }
        return cells;
    }
    if let Some(st) = stacked {
        if pos == "v" {
            for t in &cats.tenses {
                for p in &cats.persons {
                    let mut parts = p.split('>');
                    let s = parts.next().unwrap_or("");
                    let o = parts.next();
                    let person: Word = match o {
                        Some(o) if !o.is_empty() => {
                            let mut w = morph(&st.person, s).clone();
                            w.extend(morph(st.object.as_ref().expect("object morphs"), o).iter().cloned());
                            w
                        }
                        _ => morph(&st.person, p).clone(),
                    };
                    let tense = morph(&st.tense, t);
                    let e = if cats.person_position != "prefix" {
                        let mut w = tense.clone();
                        w.extend(person);
                        Ending::Word(w)
                    } else if cats.tense_position == "prefix" {
                        let mut w = person;
                        w.extend(tense.iter().cloned());
                        Ending::Split { pre: w, post: vec![] }
                    } else {
                        Ending::Split { pre: person, post: tense.clone() }
                    };
                    cells.insert(format!("{}.{}", t, p), e);
                }
            }
        } else {
            for c in &cats.cases {
                for n in &cats.numbers {
                    let mut w = morph(&st.number, n).clone();
                    w.extend(morph(&st.case, c).iter().cloned());
                    cells.insert(format!("{}.{}", c, n), Ending::Word(w));
                }
            }
        }
        return cells;
    }
    if pos == "v" {
        for (ti, t) in cats.tenses.iter().enumerate() {
            for p in &cats.persons {
                let e = make_ending(pools, rng, ti == 0 && p == "3SG");
                cells.insert(format!("{}.{}", t, p), Ending::Word(e));
            }
        }
        return cells;
    }
    for (ci, c) in cats.cases.iter().enumerate() {
        for (ni, n) in cats.numbers.iter().enumerate() {
            let e = make_ending(pools, rng, ci == 0 && ni == 0);
            cells.insert(format!("{}.{}", c, n), Ending::Word(e));
        }
    }
    cells
}

// ---------------------------------------------------------------------------------------------------------------
// The paradigm
// ---------------------------------------------------------------------------------------------------------------

/// `isIrregularClass(cls)`: `/^[vna]x\d+$/` (a class of one).
pub fn is_irregular_class(cls: &str) -> bool {
    let b = cls.as_bytes();
    b.len() >= 3 && matches!(b[0], b'v' | b'n' | b'a') && b[1] == b'x' && b[2..].iter().all(|x| x.is_ascii_digit())
}

/// MOOD_SLOTS
pub const MOOD_SLOTS: [&str; 3] = ["IMP", "IRR", "NFH"];
/// `slotOf(cell)`: the part before the first dot.
pub fn slot_of(cell: &str) -> &str { cell.split('.').next().unwrap_or("") }
/// `isMoodCell(cell)`
pub fn is_mood_cell(cell: &str) -> bool { MOOD_SLOTS.contains(&slot_of(cell)) }
/// `isMoodCellEntry(e)`: a paradigm entry of a mood cell.
pub fn is_mood_cell_entry(e: &Entry) -> bool { e.id.starts_with("para:") && is_mood_cell(e.id.split(':').nth(2).unwrap_or("undefined")) }
/// `isMoodWord(e)`: `/^(mood|evid):/`.
pub fn is_mood_word(e: &Entry) -> bool { e.id.starts_with("mood:") || e.id.starts_with("evid:") }

/// A form split around its stem: `{pre, post, found}` (`found` absent where a paradigm split it).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Split {
    pub pre: Word,
    pub post: Word,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<bool>,
}

/// `splitAround(stem, form, {exact})`.
pub fn split_around(stem: Option<&[Ph]>, form: Option<&[Ph]>, exact: bool) -> Split {
    let (stem, form) = match (stem.filter(|s| !s.is_empty()), form.filter(|f| !f.is_empty())) {
        (Some(s), Some(f)) => (s, f),
        _ => return Split { pre: vec![], post: form.map(|f| f.to_vec()).unwrap_or_default(), found: Some(false) },
    };
    let mut p = 0;
    while p < stem.len() && p < form.len() && stem[p].ipa == form[p].ipa { p += 1; }
    if p == stem.len() { return Split { pre: vec![], post: form[p..].to_vec(), found: Some(true) }; }
    let (m, n) = (stem.len(), form.len());
    let mut dd: Vec<i64> = vec![0; n + 1];
    let mut ss: Vec<i64> = (0..=n as i64).collect();
    for i in 1..=m {
        let mut d: Vec<i64> = vec![0; n + 1];
        let mut s: Vec<i64> = vec![0; n + 1];
        d[0] = i as i64;
        for j in 1..=n {
            let sub = dd[j - 1] + if stem[i - 1].ipa == form[j - 1].ipa { 0 } else { 1 };
            let del = dd[j] + 1;
            let ins = d[j - 1] + 1;
            if sub <= del && sub <= ins { d[j] = sub; s[j] = ss[j - 1]; } else if del <= ins { d[j] = del; s[j] = ss[j]; } else { d[j] = ins; s[j] = s[j - 1]; }
        }
        dd = d;
        ss = s;
    }
    let mut best: Option<(i64, i64, i64)> = None; // cost, start, end
    let mm = m as i64;
    for j in 1..=n {
        let jj = j as i64;
        let better = match best {
            None => true,
            Some((cost, start, end)) => dd[j] < cost || (dd[j] == cost && (jj - ss[j] - mm).abs() < (end - start - mm).abs()),
        };
        if better { best = Some((dd[j], ss[j], jj)); }
    }
    let limit = if exact { 0 } else { (m / 3) as i64 };
    match best {
        Some((cost, start, end)) if cost <= limit => Split { pre: form[..start as usize].to_vec(), post: form[end as usize..].to_vec(), found: Some(true) },
        _ => Split { pre: vec![], post: form[p..].to_vec(), found: Some(false) },
    }
}

/// `splitForm(stem, cells, cell)`: the stem intact inside the form, else the paradigm's split, else the stem found
/// with a sound or two changed; None where none says.
pub fn split_form(stem: Option<&[Ph]>, cells: Option<&IndexMap<String, Cell>>, cell: &str) -> Option<Split> {
    let form = cells.and_then(|c| c.get(cell)).map(|c| c.form.as_slice());
    let a = split_around(stem, form, true);
    if a.found == Some(true) { return Some(a); }
    if let Some(p) = paradigm_split(cells, cell) { return Some(p); }
    let t = split_around(stem, form, false);
    if t.found == Some(true) { Some(t) } else { None }
}

/// `sharedSuffix(a, b)`: how many trailing segments two forms share.
pub fn shared_suffix(a: &[Ph], b: &[Ph]) -> usize {
    let mut i = 0;
    while i < a.len() && i < b.len() && a[a.len() - 1 - i].ipa == b[b.len() - 1 - i].ipa { i += 1; }
    i
}

/// `paradigmSplit(cells, cell)`: a form split as a speaker would split it, by its paradigm.
pub fn paradigm_split(cells: Option<&IndexMap<String, Cell>>, cell: &str) -> Option<Split> {
    let cells = cells?;
    let form = cells.get(cell).map(|c| &c.form).filter(|f| !f.is_empty())?;
    let right_of = |slot: &str, f: &[Ph]| -> Option<Word> {
        let fi = word_to_ipa(f);
        let mut others: Vec<usize> = cells.iter()
            .filter(|(k, x)| slot_of(k) == slot && !x.form.is_empty() && word_to_ipa(&x.form) != fi)
            .map(|(_, x)| shared_suffix(f, &x.form)).collect();
        if others.is_empty() { return None; }
        others.sort_by(|a, b| b.cmp(a));
        let idx = ((others.len() as f64 * 0.6).ceil() as i64 - 1).max(0) as usize;
        let k = others[idx];
        if k == 0 { None } else { Some(f[f.len() - k.min(f.len())..].to_vec()) }
    };
    let slot = slot_of(cell);
    let right = right_of(slot, form)?;
    let pre: Word = form[..form.len() - right.len()].to_vec();
    let other = cells.iter().find(|(k, c)| slot_of(k) != slot && !is_mood_cell(k) && !c.form.is_empty()).map(|(k, _)| k);
    let other_right = other.and_then(|o| right_of(slot_of(o), &cells[o].form));
    let Some(other_right) = other_right else { return Some(Split { pre, post: vec![], found: None }) };
    let mut i = 0;
    while i < right.len() && i < other_right.len() && right[i].ipa == other_right[i].ipa { i += 1; }
    let j = shared_suffix(&right, &other_right);
    if j > i {
        let mut p = pre;
        p.extend(right[..right.len() - j].iter().cloned());
        return Some(Split { pre: p, post: vec![], found: None });
    }
    Some(Split { pre, post: if i > 0 { right[i..].to_vec() } else { vec![] }, found: None })
}

/// `stemTail(stem, form)`: what a form has beyond the stem it starts with.
pub fn stem_tail(stem: &[Ph], form: &[Ph]) -> Word {
    let mut i = 0;
    while i < stem.len() && i < form.len() && stem[i].ipa == form[i].ipa { i += 1; }
    form[i..].to_vec()
}

const PARADIGM_PREFIX: &str = "para";
/// `isParadigmEntry(e)`: an id of the shape `para:…`.
pub fn is_paradigm_entry(e: &Entry) -> bool { e.id.starts_with("para:") }
/// `cellIdOf(cls, cell)`
pub fn cell_id_of(cls: &str, cell: &str) -> String { format!("{}:{}:{}", PARADIGM_PREFIX, cls, cell) }
/// `parseCellId(id)`: `(cls, cell)` (None for a part the id lacks: undefined).
pub fn parse_cell_id(id: &str) -> (Option<&str>, Option<&str>) {
    let mut it = id.split(':');
    it.next();
    (it.next(), it.next())
}

/// `e.class === cls` for a string cls.
pub fn class_is(e: &Entry, cls: &str) -> bool { matches!(&e.class, Some(Some(c)) if c == cls) }

/// exemplarFor: the most frequent member with the median syllable count.
fn exemplar_for<'a>(entries: &'a [Entry], cls: &str) -> Option<&'a Entry> {
    let members: Vec<&Entry> = entries.iter()
        .filter(|e| class_is(e, cls) && e.derived_from.is_none() && !is_paradigm_entry(e) && !truthy(e.get("wider"))).collect();
    if members.is_empty() { return None; }
    // sort((a, b) => a - b): an undefined goes last, never compared
    let mut sylls: Vec<f64> = members.iter().filter_map(|m| m.syllables).collect();
    sylls.sort_by(|a, b| js::ord(a - b));
    let mid = members.len() / 2;
    let median: Option<f64> = sylls.get(mid).copied();
    let typical: Vec<&Entry> = members.iter().copied().filter(|m| m.syllables == median).collect();
    let pool = if !typical.is_empty() { typical } else { members };
    let mut best = pool[0];
    for m in &pool { if m.rank < best.rank { best = m; } }
    Some(best)
}

/// What buildParadigms returns: `{paradigm, entries, morphs}` (`morphs` absent where there is no paradigm at all,
/// null where the endings are not stacked).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Built {
    pub paradigm: Paradigm,
    pub entries: Vec<Entry>,
    #[serde(skip_serializing_if = "Option::is_none", with = "js::absent_null")]
    pub morphs: Option<Option<Morphs>>,
}

fn cell_order() -> KeyOrder { KeyOrder(Some(["ending", "form", "ipa", "key"].iter().map(|s| s.to_string()).collect::<Vec<_>>().into())) }

/// `buildParadigms(entries, phonology, pools, rng, config)`: the proto's paradigms and the lexicon entries (one per
/// cell) that carry them. `pt` is `phonology.phonotactics`.
pub fn build_paradigms(entries: &[Entry], pt: &PtView, pools: &Pools, rng: &mut Rng, config: &Value) -> Built {
    let cats = resolve_categories(config);
    if cats.cases.is_empty() && cats.tenses.is_empty() && cats.genders.is_empty() {
        return Built { paradigm: Paradigm { categories: cats, classes: IndexMap::default(), rest: Rest::new() }, entries: vec![], morphs: None };
    }
    let mut classes: IndexMap<String, InflectionClass> = IndexMap::default();
    let mut cell_entries: Vec<Entry> = vec![];
    let mut seen: IndexSet<String> = IndexSet::default();
    for e in entries { if let Some(Some(c)) = &e.class { if !c.is_empty() { seen.insert(c.clone()); } } }

    let morphs_for = |rng: &mut Rng, values: &[String], first_zero: bool, first_always_zero: bool| -> IndexMap<String, Word> {
        let mut out: IndexMap<String, Word> = IndexMap::default();
        let mut used: IndexSet<String> = IndexSet::default();
        for (i, v) in values.iter().enumerate() {
            let mut m: Word = vec![];
            if i == 0 && first_always_zero { out.insert(v.clone(), m); used.insert(String::new()); continue; }
            for _ in 0..12 {
                m = make_ending(pools, rng, first_zero && i == 0);
                let key = word_to_ipa(&m);
                if !used.contains(&key) { used.insert(key); break; }
            }
            out.insert(v.clone(), m);
        }
        out
    };
    let stacked: Option<Morphs> = if cats.kind == "agglutinative" || cats.kind == "polysynthetic" {
        let number = morphs_for(rng, &cats.numbers, true, true);
        let case = morphs_for(rng, &cats.cases, true, true);
        let tense = morphs_for(rng, &cats.tenses, true, false);
        let plain: Vec<String> = cats.persons.iter().filter(|p| !p.contains('>')).cloned().collect();
        let person = morphs_for(rng, &plain, false, false);
        let object = if cats.persons.iter().any(|p| p.contains('>')) {
            let mut objs: IndexSet<String> = IndexSet::default();
            for p in cats.persons.iter().filter(|p| p.contains('>')) { objs.insert(p.split('>').nth(1).unwrap_or("undefined").to_string()); }
            let objs: Vec<String> = objs.into_iter().collect();
            Some(morphs_for(rng, &objs, false, false))
        } else { None };
        let gender = if !cats.genders.is_empty() {
            let gs: Vec<String> = cats.genders.iter().map(|g| g.js_str()).collect();
            Some(morphs_for(rng, &gs, true, false))
        } else { None };
        Some(Morphs { number, case, tense, person, object, gender })
    } else { None };

    let mut class_prefixes: IndexMap<String, IndexMap<String, Word>> = IndexMap::default();
    let mut prefix_of = |rng: &mut Rng, g: &str, n: &str| -> Word {
        if !class_prefixes.contains_key(g) {
            let mut used: IndexSet<String> = IndexSet::default();
            let mut ps: IndexMap<String, Word> = IndexMap::default();
            for n in &cats.numbers {
                let mut m: Word = vec![];
                for _ in 0..12 {
                    m = make_prefix(pools, rng);
                    if !used.contains(&word_to_ipa(&m)) { break; }
                }
                used.insert(word_to_ipa(&m));
                ps.insert(n.clone(), m);
            }
            class_prefixes.insert(g.to_string(), ps);
        }
        class_prefixes[g].get(n).cloned().unwrap_or_else(|| panic!("undefined is not iterable (prefix {})", n))
    };
    let plain_case = if cats.alignment == "erg-abs" { "ABS" } else { "NOM" };

    let mut sorted: Vec<String> = seen.into_iter().collect();
    let is_a = |s: &str| js::char_code_at(s, 0) == Some(b'a' as u16);
    sorted.sort_by(|a, b| {
        let ia = is_irregular_class(a) as i32 - is_irregular_class(b) as i32;
        if ia != 0 { return ia.cmp(&0); }
        let aa = is_a(a) as i32 - is_a(b) as i32;
        if aa != 0 { return aa.cmp(&0); }
        js::cmp16(a, b)
    });
    let mut endings_of_class: IndexMap<String, IndexMap<String, Ending>> = IndexMap::default();
    for cls in &sorted {
        let c0 = js::char_code_at(cls, 0);
        let pos = if c0 == Some(b'v' as u16) { "v" } else if c0 == Some(b'a' as u16) { "adj" } else { "n" };
        if pos == "adj" && cats.genders.is_empty() { continue; }
        let Some(exemplar) = exemplar_for(entries, cls) else { continue };
        let noun_class = if cats.noun_class_prefix && pos == "n" { gender_of_class(Some(cls)) } else { None };
        let base_class = exemplar.get("baseClass").map(|v| v.js_str()).unwrap_or_else(|| "undefined".into());
        let reused = if is_irregular_class(cls) { endings_of_class.get(&base_class).cloned() } else { None };
        let endings: IndexMap<String, Ending> = match reused {
            Some(e) => e,
            None => if let Some(g) = &noun_class {
                // classEndings(g)
                let mut out = IndexMap::default();
                let cs: Vec<String> = if !cats.cases.is_empty() { cats.cases.clone() } else { vec![plain_case.to_string()] };
                for c in &cs {
                    for n in &cats.numbers {
                        let pre = prefix_of(rng, g, n);
                        let post = stacked.as_ref().and_then(|s| s.case.get(c)).cloned().unwrap_or_default();
                        out.insert(format!("{}.{}", c, n), Ending::Split { pre, post });
                    }
                }
                out
            } else if cats.noun_class_prefix && pos == "adj" {
                // concordEndings()
                let mut out = IndexMap::default();
                for g in &cats.genders {
                    let g = g.js_str();
                    for n in &cats.numbers {
                        let pre = prefix_of(rng, &g, n);
                        out.insert(format!("{}.{}", g, n), Ending::Split { pre, post: vec![] });
                    }
                }
                out
            } else {
                endings_for(&cats, pools, rng, pos, stacked.as_ref())
            },
        };
        endings_of_class.insert(cls.clone(), endings.clone());
        let mut cells: IndexMap<String, Cell> = IndexMap::default();
        let prefix = pos == "adj" && cats.gender == "classes";
        for (cell, ending) in &endings {
            let empty: Word = vec![];
            let (pre, post): (&Word, &Word) = match ending {
                Ending::Word(w) => if prefix { (w, &empty) } else { (&empty, w) },
                Ending::Split { pre, post } => (pre, post),
            };
            let mut all: Word = pre.clone();
            all.extend(exemplar.form.iter().cloned());
            all.extend(post.iter().cloned());
            let joined = repair_hiatus(&all, Some(pt));
            let ending_str = match ending { Ending::Word(w) => word_to_ipa(w), Ending::Split { .. } => format!("{}-\u{2026}-{}", word_to_ipa(pre), word_to_ipa(post)) };
            let mut rest = Rest::new();
            rest.insert("ending".into(), Value::String(ending_str));
            cells.insert(cell.clone(), Cell { form: joined.clone(), ipa: word_to_ipa(&joined), key: Some(word_to_ipa_stressed(&joined)), rest, key_order: cell_order() });
            let mut erest = Rest::new();
            erest.insert("paradigm".into(), json!({"cls": cls, "cell": cell, "stem": exemplar.id, "stemGloss": exemplar.gloss}));
            cell_entries.push(Entry::new(crate::types::EntryData {
                id: cell_id_of(cls, cell),
                form: joined.clone(),
                ipa: word_to_ipa(&joined),
                gloss: format!("{}.{}", exemplar.gloss, cell),
                pos: pos.to_string(),
                domain: "grammar".into(),
                core: true,
                rank: crate::jsmath::max(1.0, exemplar.rank),
                zipf: Some(0.0),
                class: Some(Some(cls.clone())),
                syllables: Some(syllabify(&joined, pt).len() as f64),
                shape: None,
                stress_index: None,
                irregular: exemplar.irregular,
                derived_from: None,
                rest: erest,
                key_order: KeyOrder::default(),
            }));
        }
        let members = entries.iter().filter(|e| class_is(e, cls) && !truthy(e.get("wider"))).count() as f64;
        classes.insert(cls.clone(), InflectionClass {
            pos: pos.to_string(),
            exemplar_id: Some(exemplar.id.clone()),
            exemplar_gloss: exemplar.gloss.clone(),
            exemplar_form: word_to_ipa(&exemplar.form),
            members,
            base_cells: Some(cells.len() as f64),
            irregular: Some(is_irregular_class(cls)),
            cells,
            rest: Rest::new(),
            key_order: KeyOrder::default(),
        });
    }
    Built { paradigm: Paradigm { categories: cats, classes, rest: Rest::new() }, entries: cell_entries, morphs: Some(stacked) }
}

/// `paradigmFromEntries(entries, previousParadigm, categories)`: the paradigm read back out of an evolved lexicon.
pub fn paradigm_from_entries(entries: &[Entry], previous: Option<&Paradigm>, categories: Option<&Categories>) -> Option<Paradigm> {
    let prev_p = previous?;
    let mut classes: IndexMap<String, InflectionClass> = IndexMap::default();
    for e in entries {
        if !is_paradigm_entry(e) { continue; }
        let (cls, cell) = parse_cell_id(&e.id);
        let cls = cls.unwrap_or("undefined").to_string();
        let cell = cell.unwrap_or("undefined").to_string();
        if !classes.contains_key(&cls) {
            let c = match prev_p.classes.get(&cls) {
                Some(prev) => { let mut c = prev.clone(); c.cells = IndexMap::default(); c }
                None => {
                    let par = e.get("paradigm");
                    let c0 = js::char_code_at(&cls, 0);
                    InflectionClass {
                        pos: (if c0 == Some(b'v' as u16) { "v" } else if c0 == Some(b'a' as u16) { "adj" } else { "n" }).into(),
                        exemplar_id: par.and_then(|p| p.get("stem")).filter(|s| !s.is_null()).map(|s| s.js_str()),
                        exemplar_gloss: par.and_then(|p| p.get("stemGloss")).filter(|s| !s.is_null()).map(|s| s.js_str()).unwrap_or_default(),
                        exemplar_form: String::new(), members: 1.0, base_cells: Some(0.0), irregular: Some(is_irregular_class(&cls)),
                        cells: IndexMap::default(), rest: Rest::new(), key_order: KeyOrder::default(),
                    }
                }
            };
            classes.insert(cls.clone(), c);
        }
        classes.get_mut(&cls).unwrap().cells.insert(cell, Cell { form: e.form.clone(), ipa: e.ipa.clone(), key: Some(word_to_ipa_stressed(&e.form)), rest: Rest::new(), key_order: KeyOrder::default() });
    }
    for (cls, prev) in &prev_p.classes {
        if !classes.contains_key(cls) && prev.irregular != Some(true) {
            let mut c = prev.clone();
            c.cells = IndexMap::default();
            classes.insert(cls.clone(), c);
        }
    }
    for c in classes.values_mut() {
        let n = c.cells.keys().filter(|k| !is_mood_cell(k)).count() as f64;
        c.base_cells = Some(crate::jsmath::max(c.base_cells.unwrap_or(0.0), n));
    }
    Some(Paradigm { categories: categories.cloned().unwrap_or_else(|| prev_p.categories.clone()), classes, rest: Rest::new() })
}

/// What endingsOf returns: the stem (the longest prefix every cell shares) and each cell's ending.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Endings { pub stem: String, pub endings: IndexMap<String, String> }

/// `endingsOf(paradigm, cls)`: a class's endings with its stem factored out (on the IPA strings, by UTF-16 unit).
pub fn endings_of(paradigm: Option<&Paradigm>, cls: &str) -> Option<Endings> {
    let c = paradigm.and_then(|p| p.classes.get(cls));
    let cells: Vec<(&String, &Cell)> = c.map(|c| c.cells.iter().collect()).unwrap_or_default();
    if cells.len() < 2 { return None; }
    let strings: Vec<Vec<u16>> = cells.iter().map(|(_, v)| js::to16(&v.ipa)).collect();
    let mut prefix: Vec<u16> = strings[0].clone();
    for s in &strings[1..] {
        let mut i = 0;
        while i < prefix.len() && i < s.len() && prefix[i] == s[i] { i += 1; }
        prefix.truncate(i);
    }
    let mut out = IndexMap::default();
    for (name, v) in &cells {
        let u = js::to16(&v.ipa);
        out.insert((*name).clone(), js::from16(&u[prefix.len().min(u.len())..]));
    }
    Some(Endings { stem: js::from16(&prefix), endings: out })
}

/// `conflatedClasses(paradigm)`: groups of two or more classes sharing an ending set.
pub fn conflated_classes(paradigm: Option<&Paradigm>) -> Vec<Vec<String>> {
    let mut by_key: IndexMap<String, Vec<String>> = IndexMap::default();
    let Some(p) = paradigm else { return vec![] };
    for cls in p.classes.keys() {
        if is_irregular_class(cls) { continue; }
        let Some(e) = endings_of(paradigm, cls) else { continue };
        let mut names: Vec<String> = e.endings.keys().cloned().collect();
        js::sort_default(&mut names);
        if names.is_empty() { continue; }
        let key = format!("{}|{}", js::char_at16(cls, 0), names.iter().map(|n| format!("{}={}", n, e.endings[n])).collect::<Vec<_>>().join(","));
        by_key.entry(key).or_default().push(cls.clone());
    }
    by_key.into_values().filter(|g| g.len() > 1).collect()
}

/// `s.padEnd(n)` in UTF-16 units.
pub fn pad_end(s: &str, n: usize) -> String { let l = js::len16(s); if l >= n { s.to_string() } else { format!("{}{}", s, " ".repeat(n - l)) } }
/// `s.padStart(n)` in UTF-16 units.
pub fn pad_start(s: &str, n: usize) -> String { let l = js::len16(s); if l >= n { s.to_string() } else { format!("{}{}", " ".repeat(n - l), s) } }

/// `formatParadigm(paradigm, cls)`: a class's table for the CLI.
pub fn format_paradigm(paradigm: Option<&Paradigm>, cls: &str) -> String {
    let Some(c) = paradigm.and_then(|p| p.classes.get(cls)) else { return format!("(no class {})", cls) };
    let mut l = vec![format!("{} \u{2014} exemplar \"{}\" ({} members)", cls, c.exemplar_gloss, js::num_to_string(c.members))];
    let mut by_form: IndexMap<&str, Vec<&str>> = IndexMap::default();
    for (name, v) in &c.cells { by_form.entry(v.key.as_deref().unwrap_or(&v.ipa)).or_default().push(name); }
    for (name, v) in &c.cells {
        let shared = &by_form[v.key.as_deref().unwrap_or(&v.ipa)];
        let mark = if shared.len() > 1 { format!("  = {}", shared.iter().filter(|s| **s != name.as_str()).cloned().collect::<Vec<_>>().join(", ")) } else { String::new() };
        l.push(format!("   {} {}{}", pad_end(name, 10), v.ipa, mark));
    }
    l.push(format!("   {}/{} cells still distinct", by_form.len(), c.cells.len()));
    l.join("\n")
}
