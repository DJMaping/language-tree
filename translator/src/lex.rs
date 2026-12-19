//! The English lexicon of the translator (translate.js lines 245-453): which
//! concept an English word names, by part of speech, and the forms of English
//! the analyser reads back to a base (plurals, tenses, degrees, derivation).
use crate::data::eng;
use crate::util::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Cand { pub gloss: String, pub pos: String }
fn cand(g: &str, p: &str) -> Cand { Cand { gloss: g.to_string(), pos: p.to_string() } }

#[derive(Clone, Debug)]
pub struct Derived { pub base: String, pub affix: String, pub pos: String }

thread_local! {
    pub static DERIVED: RefCell<HashMap<String, Derived>> = RefCell::new(HashMap::new());
    static NO_DERIVE: Cell<bool> = Cell::new(false);
}
pub fn no_derive() -> bool { NO_DERIVE.with(|c| c.get()) }
pub fn set_no_derive(b: bool) { NO_DERIVE.with(|c| c.set(b)); }

fn strip_paren(g: &str) -> String { rl1(g, r"\s*\(.*\)$", "") }

static LEX: OnceLock<HashMap<String, Vec<Cand>>> = OnceLock::new();
pub fn lexicon() -> &'static HashMap<String, Vec<Cand>> {
    LEX.get_or_init(|| {
        let e = eng();
        let mut lex: HashMap<String, Vec<Cand>> = HashMap::new();
        fn add(lex: &mut HashMap<String, Vec<Cand>>, word: &str, gloss: &str, pos: &str) {
            let v = lex.entry(word.to_string()).or_default();
            if !v.iter().any(|c| c.gloss == gloss && c.pos == pos) { v.push(cand(gloss, pos)); }
        }
        for (g, p) in &e.concepts {
            let base = strip_paren(g).to_lowercase();
            if base == g.to_lowercase() || e.default_sense.get(&base).map(|x| x == g).unwrap_or(false) { add(&mut lex, &base, g, p); }
        }
        for (g, p) in &e.concepts {
            let base = strip_paren(g).to_lowercase();
            if !lex.get(&base).map(|v| v.iter().any(|x| &x.pos == p)).unwrap_or(false) { add(&mut lex, &base, g, p); }
        }
        for m in &e.modern {
            add(&mut lex, m, m, "n");
            let base = strip_paren(m);
            if !lex.get(&base).map(|v| v.iter().any(|x| x.pos == "n")).unwrap_or(false) { add(&mut lex, &base, m, "n"); }
        }
        lex
    })
}
pub fn lex_get(w: &str) -> Option<&'static Vec<Cand>> { lexicon().get(w) }
pub fn lex_has(w: &str) -> bool { lexicon().contains_key(w) }

/// Words of more than one English word, read as one.
pub fn phrases() -> Vec<String> {
    let mut v: Vec<String> = eng().modern.iter().map(|g| strip_paren(g)).filter(|g| g.chars().any(|c| c.is_whitespace())).collect();
    for x in ["thank you", "out of", "each other", "instead of"] { v.push(x.to_string()); }
    v
}

pub fn synonym_of(w: &str) -> Option<String> {
    let e = eng();
    e.synonyms.get(w).or_else(|| e.more_syn.get(w)).cloned()
}
static BY_GLOSS: OnceLock<HashMap<String, Cand>> = OnceLock::new();
fn of_gloss(g: &str) -> Option<Vec<Cand>> {
    let m = BY_GLOSS.get_or_init(|| {
        let mut m = HashMap::new();
        for (g, p) in &eng().concepts { m.entry(g.clone()).or_insert_with(|| cand(g, p)); }
        m
    });
    m.get(g).map(|c| vec![c.clone()])
}
pub fn via_synonym(w: &str) -> Option<Vec<Cand>> {
    let syn = synonym_of(w).filter(|s| !s.is_empty())?;
    lex_get(&syn).cloned().or_else(|| of_gloss(&syn))
}

/// The British spelling of an American one.
fn british_of(w: &str) -> Option<String> {
    let mut tries: Vec<String> = vec![];
    if test(r"[^aeiou]or(s|ed|ing)?$", w) { tries.push(rl1(w, r"or(s|ed|ing)?$", "our$1")); }
    if test(r"[^aeiou]er(s)?$", w) { tries.push(rl1(w, r"er(s)?$", "re$1")); }
    if test(r"iz(e|es|ed|ing|ation)$", w) { tries.push(rl1(w, r"iz(e|es|ed|ing|ation)$", "is$1")); }
    if w.ends_with("ense") { tries.push(rl1(w, r"ense$", "ence")); }
    if w.starts_with("gray") { tries.push(rl1(w, r"^gray", "grey")); }
    if w.ends_with("og") { tries.push(format!("{w}ue")); }
    // "favorite", "behavior": one "or" inside the word
    let mut k = w.find("or");
    while let Some(i) = k {
        if i > 0 {
            let prev = w[..i].chars().last().unwrap();
            if !"aeiou".contains(prev) { tries.push(format!("{}our{}", &w[..i], &w[i + 2..])); }
        }
        k = w[i + 1..].find("or").map(|j| j + i + 1);
        // (JS indexOf from k+1 over UTF-16: the same for ASCII)
    }
    tries.into_iter().find(|t| lex_has(t) || synonym_of(t).map(|s| !s.is_empty()).unwrap_or(false))
}

thread_local! { static CAND_CACHE: RefCell<HashMap<String, Vec<Cand>>> = RefCell::new(HashMap::new()); }
pub fn candidates(w: &str) -> Vec<Cand> {
    if !no_derive() {
        if let Some(c) = CAND_CACHE.with(|c| c.borrow().get(w).cloned()) { return c; }
    }
    let r = candidates_raw(w);
    if !no_derive() { CAND_CACHE.with(|c| c.borrow_mut().insert(w.to_string(), r.clone())); }
    r
}
fn candidates_raw(w: &str) -> Vec<Cand> {
    let nd = no_derive();
    lex_get(w).cloned()
        .or_else(|| via_synonym(w))
        .or_else(|| if nd { None } else { derived_candidates(w) })
        .or_else(|| british_of(w).map(|b| candidates(&b)))
        .or_else(|| if nd { None } else { again_verb(w) })
        .unwrap_or_default()
}
fn again_verb(w: &str) -> Option<Vec<Cand>> {
    let c = re(r"^re-?([a-z]{4,})$").captures(w)?;
    let vs: Vec<Cand> = candidates(c.get(1)).into_iter().filter(|c| c.pos == "v").collect();
    if vs.is_empty() { None } else { Some(vs) }
}

thread_local! { static OFPOS_CACHE: RefCell<HashMap<(String, String), Option<Cand>>> = RefCell::new(HashMap::new()); }
pub fn of_pos(w: &str, pos: &str) -> Option<Cand> {
    if !no_derive() {
        let k = (w.to_string(), pos.to_string());
        if let Some(c) = OFPOS_CACHE.with(|c| c.borrow().get(&k).cloned()) { return c; }
        let r = of_pos_raw(w, pos);
        OFPOS_CACHE.with(|c| c.borrow_mut().insert(k, r.clone()));
        return r;
    }
    of_pos_raw(w, pos)
}
fn of_pos_raw(w: &str, pos: &str) -> Option<Cand> {
    let e = eng();
    candidates(w).into_iter().find(|c| c.pos == pos)
        .or_else(|| if lex_has(w) { via_synonym(w).unwrap_or_default().into_iter().find(|c| c.pos == pos) } else { None })
        .or_else(|| if pos == "v" { e.verb_senses.get(w).and_then(|s| lex_get(s)).and_then(|v| v.iter().find(|c| c.pos == "v").cloned()) } else { None })
        .or_else(|| if pos == "n" { e.noun_senses.get(w).and_then(|s| lex_get(s)).and_then(|v| v.iter().find(|c| c.pos == "n").cloned()) } else { None })
}

fn verb3sg(g: &str) -> String {
    match g { "have" => return "has".into(), "be" => return "is".into(), "do" => return "does".into(), "go" => return "goes".into(), "say" => return "says".into(), _ => {} }
    if test(r"[^aeiou]y$", g) { return format!("{}ies", chop(g, 1)); }
    if test(r"(s|x|z|ch|sh|o)$", g) { return format!("{g}es"); }
    format!("{g}s")
}
fn verb_ing(g: &str) -> String {
    if test(r"[^aeiou]e$", g) { return format!("{}ing", chop(g, 1)); }
    if test(r"^[^aeiou]*[aeiou][bdgklmnprt]$", g) { return format!("{g}{}ing", last_char(g).unwrap()); }
    format!("{g}ing")
}
/// The gloss a derivation (lexicon/derivation.js) gives: AGENT "one who leads".
pub fn derivation_gloss(affix: &str, g: &str, pos: &str) -> String {
    match affix {
        "AGENT" => format!("one who {}", verb3sg(g)),
        "ABSTRACT" => if pos == "adj" { format!("{g}ness") } else { format!("the act of {}", verb_ing(g)) },
        "ADJZ" => format!("of or like {g}"),
        "PRIV" => format!("without {g}"),
        "DIM" => format!("little {g}"),
        _ => panic!("derivation {affix}"),
    }
}

struct Suffix { re: &'static str, affix: &'static str, from: &'static str, to: &'static str, min_stem: usize, id: usize }
const SUFFIXES: [Suffix; 8] = [
    Suffix { re: r"(?:er|or|ar)$", affix: "AGENT", from: "v", to: "n", min_stem: 2, id: 0 },
    Suffix { re: r"ist$", affix: "AGENT", from: "v", to: "n", min_stem: 2, id: 1 },
    Suffix { re: r"(?:ness|ity|ty)$", affix: "ABSTRACT", from: "adj", to: "n", min_stem: 2, id: 2 },
    Suffix { re: r"(?:ment|ion|ation|ition|ance|ence|al|age)$", affix: "ABSTRACT", from: "v", to: "n", min_stem: 2, id: 3 },
    Suffix { re: r"(?:en|al|ic|ical|ous|ful|ish|ern|ary|ive|ian)$", affix: "ADJZ", from: "n", to: "adj", min_stem: 2, id: 4 },
    Suffix { re: r"y$", affix: "ADJZ", from: "n", to: "adj", min_stem: 3, id: 5 },
    Suffix { re: r"less$", affix: "PRIV", from: "n", to: "adj", min_stem: 2, id: 6 },
    Suffix { re: r"(?:let|ling|ette)$", affix: "DIM", from: "n", to: "n", min_stem: 2, id: 7 },
];
/// s.replace(/(.)\1$/, '$1')
fn undouble(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    if c.len() >= 2 && c[c.len() - 1] == c[c.len() - 2] { c[..c.len() - 1].iter().collect() } else { s.to_string() }
}
fn i_to_y(s: &str) -> String { if let Some(x) = s.strip_suffix('i') { format!("{x}y") } else { s.to_string() } }
fn suffix_bases(id: usize, s: &str) -> Vec<String> {
    match id {
        0 => vec![s.into(), format!("{s}e"), undouble(s), i_to_y(s)],
        1 => vec![s.into(), format!("{s}e")],
        2 => vec![s.into(), i_to_y(s), format!("{s}e"), rl1(s, r"il$", "le")],
        3 => vec![s.into(), format!("{s}e"), format!("{s}ate"), rl1(s, r"at$", ""), rl1(s, r"s$", "d"), undouble(s)],
        4 => vec![s.into(), format!("{s}e"), format!("{s}y"), undouble(s), i_to_y(s), rl1(s, r"at$", "e"), rl1(s, r"iv$", "e")],
        5 => vec![s.into(), undouble(s), format!("{s}e")],
        6 => vec![s.into(), i_to_y(s)],
        _ => vec![s.into()],
    }
}

fn derived_candidates(w: &str) -> Option<Vec<Cand>> {
    if w.chars().count() < 5 { return None; }
    for rule in SUFFIXES.iter() {
        let r = re(rule.re);
        if !r.is_match(w) { continue; }
        let stem = replace_lit(&r, w, false, "");
        if stem.chars().count() < rule.min_stem { continue; }
        if rule.affix == "AGENT" && w.ends_with("er") && degree_of(w).is_some() { continue; }
        for base in suffix_bases(rule.id, &stem) {
            let c = lex_get(&base).cloned().or_else(|| via_synonym(&base)).unwrap_or_default().into_iter().find(|x| x.pos == rule.from);
            let Some(c) = c else { continue };
            let gloss = derivation_gloss(rule.affix, &c.gloss, &c.pos);
            DERIVED.with(|d| { d.borrow_mut().entry(gloss.clone()).or_insert(Derived { base: c.gloss.clone(), affix: rule.affix.to_string(), pos: rule.to.to_string() }); });
            return Some(vec![cand(&gloss, rule.to)]);
        }
    }
    None
}

pub struct Conv { pub gloss: String, pub tense: String }
/// A noun used as a verb ("work", "rain").
pub fn converted_verb(w: &str) -> Option<Conv> {
    let tries: [(String, &str); 6] = [
        (w.to_string(), "PRS"), (rl1(w, r"s$", ""), "PRS"), (rl1(w, r"ed$", ""), "PST"), (rl1(w, r"d$", ""), "PST"),
        (rl1(w, r"ing$", ""), "PROG"), (rl1(w, r"ing$", "e"), "PROG")];
    for (t, tense) in tries.iter() {
        if t.chars().count() < 3 { continue; }
        let Some(n) = of_pos(t, "n") else { continue };
        let gloss = format!("{} (v)", strip_paren(&n.gloss));
        DERIVED.with(|d| { d.borrow_mut().entry(gloss.clone()).or_insert(Derived { base: n.gloss.clone(), affix: "CONV".into(), pos: "v".into() }); });
        return Some(Conv { gloss, tense: tense.to_string() });
    }
    None
}
/// A verb used as a noun: the language's abstract noun of it.
pub fn converted_noun(w: &str) -> Option<String> {
    let v = verb_of(w)?;
    if v.tense != "PRS" && v.tense != "PROG" { return None; }
    let gloss = derivation_gloss("ABSTRACT", &strip_paren(&v.gloss), "v");
    DERIVED.with(|d| { d.borrow_mut().entry(gloss.clone()).or_insert(Derived { base: v.gloss.clone(), affix: "ABSTRACT".into(), pos: "n".into() }); });
    Some(gloss)
}

#[derive(Clone, Debug)]
pub struct NounInfo { pub gloss: String, pub plural: bool }
pub fn noun_of(w: &str) -> Option<NounInfo> {
    let e = eng();
    if let Some(c) = of_pos(w, "n") { return Some(NounInfo { gloss: c.gloss, plural: false }); }
    if let Some(sg) = e.irr_plurals.get(w) { if let Some(c) = of_pos(sg, "n") { return Some(NounInfo { gloss: c.gloss, plural: true }); } }
    let mut tries: Vec<String> = vec![];
    if w.ends_with("ies") { tries.push(format!("{}y", chop(w, 3))); }
    if w.ends_with("men") { tries.push(format!("{}man", chop(w, 3))); }
    if w.ends_with("ves") { tries.push(format!("{}f", chop(w, 3))); tries.push(format!("{}fe", chop(w, 3))); }
    if w.ends_with("es") { tries.push(chop(w, 2)); }
    if w.ends_with('s') { tries.push(chop(w, 1)); }
    for t in tries { if let Some(c) = of_pos(&t, "n") { return Some(NounInfo { gloss: c.gloss, plural: true }); } }
    None
}
pub fn is_noun(w: &str) -> bool { noun_of(w).is_some() }

#[derive(Clone, Debug)]
pub struct VerbInfo { pub gloss: String, pub tense: String }
pub fn verb_of(w: &str) -> Option<VerbInfo> {
    let e = eng();
    // (a time of day or year is never a doing)
    if w.ends_with("ing") { if let Some(n) = noun_of(w) { if e.s.time_nouns.contains(&n.gloss) { return None; } } }
    if let Some((lemma, tense)) = e.irr_verbs.get(w) {
        return Some(VerbInfo { gloss: of_pos(lemma, "v").map(|c| c.gloss).unwrap_or_else(|| lemma.clone()), tense: tense.clone() });
    }
    if let Some(c) = re(r"^re-?([a-z]{4,})$").captures(w) {
        if e.irr_verbs.contains_key(c.get(1)) && !lex_has(w) { return verb_of(c.get(1)); }
    }
    if let Some(own) = lex_get(w).and_then(|v| v.iter().find(|c| c.pos == "v")) { return Some(VerbInfo { gloss: own.gloss.clone(), tense: "PRS".into() }); }
    let whole = of_pos(w, "v");
    let mut tries: Vec<(String, &str)> = vec![];
    if w.ends_with("ies") { tries.push((format!("{}y", chop(w, 3)), "PRS")); }
    if w.ends_with("es") { tries.push((chop(w, 2), "PRS")); }
    if w.ends_with('s') { tries.push((chop(w, 1), "PRS")); }
    if w.ends_with("ied") { tries.push((format!("{}y", chop(w, 3)), "PST")); }
    if w.ends_with("ed") { tries.push((chop(w, 2), "PST")); tries.push((chop(w, 1), "PST")); tries.push((chop(w, 3), "PST")); }
    if w.ends_with("ing") { tries.push((chop(w, 3), "PROG")); tries.push((format!("{}e", chop(w, 3)), "PROG")); tries.push((chop(w, 4), "PROG")); }
    for (t, tense) in tries {
        if let Some(c) = of_pos(&t, "v") {
            if !(tense == "PST" && ["be", "see", "go", "do", "have"].contains(&t.as_str())) { return Some(VerbInfo { gloss: c.gloss, tense: tense.into() }); }
        }
    }
    whole.map(|c| VerbInfo { gloss: c.gloss, tense: if test(r"[^e]ed$", w) { "PST" } else if test(r".{3}ing$", w) { "PROG" } else { "PRS" }.into() })
}
pub fn is_verb(w: &str) -> bool { verb_of(w).is_some() }
pub fn adj_of(w: &str) -> Option<String> { of_pos(w, "adj").map(|c| c.gloss).or_else(|| degree_of(w).map(|d| d.gloss)) }

#[derive(Clone, Debug)]
pub struct Degree { pub gloss: String, pub degree: String }
pub fn degree_of(w: &str) -> Option<Degree> {
    let e = eng();
    if let Some((base, d)) = e.irr_degree.get(w) {
        if let Some(a) = of_pos(base, "adj") { return Some(Degree { gloss: a.gloss, degree: d.clone() }); }
    }
    let m = re(r"^(.{2,}?)(er|est)$").captures(w)?;
    if ["never", "over", "under", "after", "other", "rather", "either", "neither", "whether", "ever", "river", "water", "number"].contains(&w) { return None; }
    let degree = if m.get(2) == "er" { "more" } else { "most" };
    let m1 = m.get(1);
    for b in [m1.to_string(), format!("{m1}e"), undouble(m1), i_to_y(m1)] {
        if let Some(a) = of_pos(&b, "adj") { return Some(Degree { gloss: a.gloss, degree: degree.into() }); }
    }
    None
}
pub fn degree_in(w: &str) -> Option<Degree> {
    let e = eng();
    if let Some((base, d)) = e.irr_degree.get(w) {
        return Some(Degree { gloss: of_pos(base, "adj").map(|c| c.gloss).unwrap_or_else(|| base.clone()), degree: d.clone() });
    }
    if of_pos(w, "adj").is_some() { None } else { degree_of(w) }
}
pub fn adv_of(w: &str) -> Option<String> {
    if eng().s.time_words.contains(w) { return None; }
    if let Some(a) = of_pos(w, "adv") {
        if !is_noun(w) && !is_verb(w) && adj_of(w).is_none() { return Some(a.gloss); }
    }
    None
}
pub fn ly_adverb(w: &str) -> Option<String> {
    if !(w.ends_with("ly") && w.chars().count() > 4) { return None; }
    let mut cands: Vec<String> = vec![chop(w, 2), format!("{}y", chop(w, 3)), format!("{}e", chop(w, 2)), chop(w, 4)];
    if w.ends_with("bly") { cands.push(format!("{}e", chop(w, 1))); }
    cands.iter().find_map(|c| adj_of(c))
}
pub fn is_english_known_adj(w: &str) -> bool { adj_of(w).is_some() }
