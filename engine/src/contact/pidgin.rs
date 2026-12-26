//! Inputs and output are JSON (`Value`); key order matters.
//!
//! Trade pidgins: the simple mixed languages that grow where traders of
//! several languages meet at a busy port and none of them rules the others
//! (DJ, 20 Dec 2026: "yes" to "simple mixed languages at busy ports before
//! Lastnu existed"). A pure function over small plain inputs (each language's
//! sounds, a few hundred words and its word order, as
//! sim/node/extract-pidgin-inputs.mjs writes them).
//!
//! What Earth shows, and what is taken from it here:
//!
//!  - WHERE: sustained trade between peoples with no shared language and no
//!    one group in charge. Whinnom (1971, "Linguistic hybridization and the
//!    special case of pidgins and creoles") held that a stable pidgin needs
//!    three or more languages ("tertiary hybridization"); Russenorsk (Norwegian
//!    and Russian fishermen and merchants, c.1750-1920; Broch & Jahr 1984) is
//!    the famous two-language exception. Where one people rules, a creole or a
//!    colonial variety forms instead (sim/src/bin/creoles.rs).
//!  - WHO GIVES THE WORDS (the lexifier): usually the most mobile or most
//!    numerous trading party, and out of proportion to its share: Tok Pisin is
//!    some 80% English; the Mediterranean Lingua Franca was Italian and
//!    Spanish (Schuchardt 1909; Dakhlia 2008). When the parties are close in
//!    weight the lexicon is mixed: Chinook Jargon was about 41% Chinookan, 19%
//!    French, 14% English, 5% Nootkan (Grant's tabulation, in Zenk & Johnson
//!    2004); Russenorsk about 35-50% Norwegian and 30-43% Russian, by source.
//!    The people at whose shore the trade happens give the local things
//!    (plants, animals, foods).
//!  - HOW MANY WORDS: few. Russenorsk's records hold about 400 words, half of
//!    them seen once (a core of 150-200); Chinook Jargon 500-700 (Thomason
//!    1983; Gibbs 1863 lists 490). A jargon has a few hundred; a stable pidgin
//!    more; an expanded one (Tok Pisin) a full everyday lexicon (Mühlhäusler
//!    1986, the pidgin life cycle). Here the size is capped by CONCEPTS.
//!  - MULTIFUNCTIONAL WORDS: one word does many jobs. Russenorsk had almost
//!    only one preposition, po (Norwegian på, Russian po); Tok Pisin's long
//!    covers in, at, to, from and with; Chinook Jargon's wawa is talk, say,
//!    word and language; mamook is do, make and work (GROUPS).
//!  - SOUNDS: the common core of the inputs. A sound every party has stays;
//!    marked sounds (ejectives, aspirates, secondary articulations, long
//!    consonants), vowel length, nasal vowels and tone go; consonant clusters
//!    are broken by a vowel and the open syllable is preferred (Smith 2008,
//!    in Kouwenberg & Singler eds., Handbook of Pidgin and Creole Studies; Hiri Motu is
//!    strictly CV).
//!  - SHORT WORDS: pidgin words are short, one to three syllables. Most of
//!    Tok Pisin's words have one or two (Mihalic 1971, The Jacaranda
//!    Dictionary and Grammar of Melanesian Pidgin); Russenorsk's are mostly
//!    one or two (Broch & Jahr 1984); Chinook Jargon's mostly two or three
//!    (klatawa, mamook, kloshe, skookum; Gibbs 1863). A long source word is
//!    cut down in a jargon, its unstressed ends and affixes lost, as learners
//!    of a language they hear only in the market keep its salient part
//!    (Mühlhäusler 1997, Pidgin and Creole Linguistics, on jargon reduction).
//!    The inputs carry no stress or morpheme boundaries, so a word of more
//!    than three syllables keeps its first two (three where two would sound
//!    like a word the pidgin has, the whole word where three would too), and
//!    a coda the pidgin allows after them; each cut is a "clipped" step.
//!  - GRAMMAR: no inflection (no case, agreement or tense endings), a free
//!    word for negation before the verb, time told by adverbs in a jargon and
//!    by a few particles grown from words like "finish" in a stable pidgin
//!    (Tok Pisin pinis, Bakker 2008), no copula, yes-no questions by intonation
//!    alone. Word order: SVO is the commonest (APiCS, Michaelis et al. 2013),
//!    but not universal: Hiri Motu and Mobilian Jargon stay verb-final, like
//!    their inputs. So an order held by three fifths of the trade (by weight)
//!    is kept, else SVO.
//!  - REDUPLICATION: almost absent from true pidgins (Bakker 2003, "The
//!    absence of reduplication in pidgins"); it comes with expansion and
//!    creolisation (Tok Pisin toktok, liklik). Only an expanded pidgin has it.
//!  - WHAT IS LEFT: when the trade ends, or a bigger common language comes
//!    (here Lastnu, c.1700), the pidgin dies and leaves loans in the languages
//!    of the people who used it (Chinook Jargon's skookum, potlatch and
//!    muckamuck in Pacific Northwest English; "savvy" from Portuguese sabe
//!    "knows", by way of the Portuguese pidgins, as the Lingua Franca's
//!    verb sabir gave that language its other name, Sabir).
//!
//! Every word keeps its derivation (which language, which word, each step).
//! Every draw has a stream of its own: derive(seed, id, purpose, ...).

use crate::js::{cmp16, len16};
use crate::rng::derive;
use serde_json::{json, Map, Value};
use std::cmp::Ordering;
use crate::fx::{HashMap, HashSet};

/// `CONCEPTS`: the meanings a pidgin may have, in the order they are needed.
pub const CONCEPTS: &[&str] = &[
    "I", "you (sg)", "he", "we", "you (pl)", "they", "this", "that", "here", "there", "who", "what", "where", "when", "how",
    "not", "all", "many", "some", "few", "other", "one", "two", "three", "four", "five", "big", "small", "good", "bad",
    "man (human)", "man (male)", "woman", "child", "eat", "drink", "see", "come", "give", "water", "fish", "day", "night",
    "name", "at", "in", "with", "and", "buy", "sell", "trade", "pay", "price", "money", "market", "merchant", "gold", "silver",
    "gift", "debt", "boat", "sail", "oar", "ship", "cloth", "knife", "pot", "bag", "basket", "iron", "copper", "oil", "honey",
    "wine", "bread", "grain", "rice", "food", "friend", "stranger", "chief", "thief", "people", "person", "house", "village",
    "town", "island", "coast", "want", "have", "make", "do", "finish", "already", "go", "carry", "bring", "take", "put", "wait",
    "stay", "speak", "talk", "tell", "word", "language", "yes", "no", "why", "now", "today", "tomorrow", "yesterday", "again",
    "soon", "very", "much", "more", "enough", "ten", "hundred", "from", "towards", "for", "about", "leave", "travel", "arrive",
    "return", "long", "wide", "thick", "heavy", "short", "narrow", "thin", "wife", "husband", "mother", "father", "animal",
    "bird", "dog", "louse", "snake", "worm", "tree", "forest", "stick", "fruit", "seed", "leaf", "root", "bark", "flower",
    "grass", "rope", "skin", "meat", "blood", "bone", "fat", "egg", "horn", "tail", "feather", "hair", "head", "ear", "eye",
    "nose", "mouth", "tooth", "tongue", "fingernail", "foot", "leg", "knee", "hand", "wing", "belly", "guts", "neck", "back",
    "breast", "heart", "liver", "bite", "suck", "spit", "vomit", "blow", "breathe", "laugh", "hear", "know", "think", "smell",
    "fear", "sleep", "live", "die", "kill", "fight", "hunt", "hit", "cut", "split", "stab", "scratch", "dig", "swim", "fly",
    "walk", "lie (down)", "sit", "stand", "turn", "fall", "hold", "squeeze", "rub", "wash", "wipe", "pull", "push", "throw",
    "tie", "sew", "count", "say", "sing", "play", "float", "flow", "freeze", "swell", "sun", "moon", "star", "rain", "river",
    "lake", "sea", "salt", "stone", "sand", "dust", "earth", "cloud", "fog", "sky", "wind", "snow", "ice", "smoke", "fire",
    "ash", "burn", "road", "mountain", "red", "green", "yellow", "white", "black", "year", "warm", "cold", "full", "new", "old",
    "rotten", "dirty", "straight", "round", "sharp", "dull", "smooth", "wet", "dry", "correct", "near", "far", "right (side)",
    "left (side)", "if", "because", "brother", "sister", "son", "daughter", "family", "boy", "girl", "baby", "body", "meal",
    "milk", "goat", "pig", "chicken", "cow", "horse", "sheep", "door", "hearth", "cup", "net", "hook", "spear", "sword", "thing",
    "place", "time", "morning", "evening", "sickness", "medicine", "hunger", "happy", "sad", "angry", "sick", "tired", "strong",
    "weak", "hard", "soft", "fast", "slow", "beautiful", "ugly", "true", "rich", "poor", "sweet", "bitter", "six", "seven",
    "eight", "nine", "help", "ask", "answer", "call", "find", "lose", "seek", "steal", "keep", "show", "open", "close", "break",
    "build", "cook", "understand", "like", "stop", "hello", "thanks", "goodbye",
];

pub struct Group { pub id: &'static str, pub senses: &'static [&'static str], pub note: &'static str }
/// `GROUPS`: words that do many jobs.
pub const GROUPS: &[Group] = &[
    Group { id: "prep", senses: &["at", "in", "with", "from", "towards", "for", "about"], note: "one general preposition (Russenorsk po, Tok Pisin long, Chinook Jargon kopa)" },
    Group { id: "speak", senses: &["speak", "talk", "say", "tell", "word", "language"], note: "talk, say, word and language in one word (Chinook Jargon wawa)" },
    Group { id: "make", senses: &["make", "do", "work"], note: "do, make and work in one word (Chinook Jargon mamook)" },
    Group { id: "big", senses: &["big", "very", "much"], note: "big, very and much in one word (Chinook Jargon hyas)" },
    Group { id: "good", senses: &["good", "correct", "beautiful"], note: "good, right and pretty in one word (Chinook Jargon kloshe)" },
    Group { id: "go", senses: &["go", "walk", "travel", "leave"], note: "go, walk, travel and leave in one word (Chinook Jargon klatawa)" },
    Group { id: "give", senses: &["give", "gift"], note: "give and gift in one word (Chinook Jargon potlatch)" },
    Group { id: "person", senses: &["man (human)", "person", "people", "man (male)"], note: "man, person and people in one word (Tok Pisin man)" },
];

const LOCAL: &[&str] = &["animal", "plant", "food", "nature", "agriculture", "weather"];
const GRAMMAR_POS: &[&str] = &["pron", "interrog", "part", "conj", "adp", "num", "quant"];
const TRADE_DOMAINS: &[&str] = &["trade", "tool", "food", "craft", "dwelling"];

/// `stageOf(years)`.
/// Syllables a pidgin word may keep whole (SHORT WORDS in the JS module note).
pub const MAX_SYLLABLES: usize = 3;

pub fn stage_of(years: f64) -> &'static str { if years < 100.0 { "jargon" } else if years < 250.0 { "stable" } else { "expanded" } }
fn size_of(stage: &str) -> usize { match stage { "jargon" => 200, "stable" => 300, _ => 400 } }

fn place_ix(p: &Value) -> f64 {
    match p.as_str().unwrap_or("") {
        "bilabial" => 0.0, "labiodental" => 1.0, "dental" => 2.0, "alveolar" => 3.0, "postalveolar" => 4.0, "retroflex" => 4.5,
        "alveolopalatal" => 4.7, "palatal" => 5.0, "velar" => 6.0, "labiovelar" => 6.5, "uvular" => 7.0, "pharyngeal" => 8.0, "glottal" => 9.0,
        _ => 3.0,
    }
}
fn is_liquid(m: &str) -> bool { m == "trill" || m == "tap" || m == "approximant" }
fn manner_d(a: &str, b: &str) -> f64 {
    if a == b { return 0.0; }
    if is_liquid(a) && is_liquid(b) { return 1.0; }
    let sib = |m: &str| m == "fricative" || m == "affricate";
    if sib(a) && sib(b) { return 1.0; }
    if (a == "stop" && b == "affricate") || (b == "stop" && a == "affricate") { return 1.0; }
    if (a == "nasal" && b == "stop") || (b == "nasal" && a == "stop") { return 2.0; }
    if (is_liquid(a) && sib(b)) || (is_liquid(b) && sib(a)) { return 2.5; }
    3.0
}
fn num(v: &Value, k: &str) -> f64 { v.get(k).and_then(|x| x.as_f64()).unwrap_or(f64::NAN) }
fn st<'a>(v: &'a Value, k: &str) -> &'a str { v.get(k).and_then(|x| x.as_str()).unwrap_or("") }
fn jsne(a: &Value, b: &Value, k: &str) -> bool { a.get(k).unwrap_or(&Value::Null) != b.get(k).unwrap_or(&Value::Null) }
fn cdist(a: &Value, b: &Value) -> f64 {
    let md = num(a, "marked") - num(b, "marked");
    (place_ix(&a["place"]) - place_ix(&b["place"])).abs() + manner_d(st(a, "manner"), st(b, "manner")) + if jsne(a, b, "voice") { 0.7 } else { 0.0 }
        + 0.5 * (if md > 0.0 { md } else { 0.0 }) + if jsne(a, b, "lateral") { 0.4 } else { 0.0 }
}
fn vdist(a: &Value, b: &Value) -> f64 {
    (num(a, "height") - num(b, "height")).abs() + (num(a, "back") - num(b, "back")).abs() + if jsne(a, b, "round") { 0.6 } else { 0.0 }
}

/// `quality(ipa)`: a vowel's symbol without length, tone, nasality or any other mark.
pub fn quality(ipa: &str) -> String {
    let mut out = String::new();
    for ch in ipa.chars() {
        let c = ch as u32;
        if (0x300..=0x36f).contains(&c) { continue; }
        if ch == 'ː' || ch == 'ˑ' || ch == 'ˈ' || ch == 'ˌ' || (0x2e5..=0x2e9).contains(&c) { continue; }
        out.push(ch);
    }
    if out.is_empty() { ipa.to_string() } else { out }
}

const ROMAN: &[(&str, &str)] = &[
    ("t͡ʃ", "ch"), ("tʃ", "ch"), ("t͡ɕ", "ch"), ("d͡ʑ", "j"), ("t͡ɬ", "tl"), ("t̪", "t"), ("d̪", "d"), ("n̪", "n"), ("s̪", "s"), ("d͡ʒ", "j"), ("dʒ", "j"), ("t͡s", "ts"), ("d͡z", "dz"), ("ʃ", "sh"), ("ʒ", "zh"), ("ŋ", "ng"), ("ɲ", "ny"),
    ("j", "y"), ("x", "kh"), ("ɣ", "gh"), ("θ", "th"), ("ð", "dh"), ("ʔ", "'"), ("ɾ", "r"), ("ɹ", "r"), ("ʁ", "r"), ("χ", "kh"),
    ("ɡ", "g"), ("ɛ", "e"), ("ɔ", "o"), ("ə", "e"), ("ɐ", "a"), ("ɑ", "a"), ("æ", "a"), ("ɪ", "i"), ("ʊ", "u"), ("ɨ", "i"), ("ʉ", "u"),
    ("ɯ", "u"), ("ɤ", "o"), ("ø", "o"), ("y", "u"), ("ɒ", "o"), ("ʌ", "a"), ("ɜ", "e"), ("ɵ", "o"), ("β", "v"), ("ɸ", "f"), ("ç", "h"),
    ("ħ", "h"), ("ʕ", "'"), ("ɬ", "lh"), ("ʎ", "ly"), ("ɕ", "sh"), ("ʑ", "zh"), ("c", "ky"), ("ɟ", "gy"), ("q", "k"), ("ɢ", "g"),
    ("ʋ", "v"), ("ɰ", "w"), ("ɻ", "r"), ("ʂ", "sh"), ("ʐ", "zh"), ("ɳ", "n"), ("ɭ", "l"), ("ʈ", "t"), ("ɖ", "d"), ("ɓ", "b"), ("ɗ", "d"),
];
/// `romanise(segs)`.
pub fn romanise(segs: &[String]) -> String {
    let mut out = String::new();
    for s in segs { out.push_str(ROMAN.iter().find(|(a, _)| a == s).map_or(s.as_str(), |(_, b)| b)); }
    out
}

fn order_of(syn: &Value) -> String {
    match syn.get("order").and_then(|o| o.as_str()) { Some(o) if len16(o) == 3 => o.to_string(), _ => "SVO".into() }
}
fn ixof(s: &str, c: char) -> isize { s.find(c).map_or(-1, |i| i as isize) }
fn cmps(a: &String, b: &String) -> Ordering { cmp16(a, b) }
fn ford(x: f64) -> Ordering { if x < 0.0 { Ordering::Less } else if x > 0.0 { Ordering::Greater } else { Ordering::Equal } }

#[derive(Clone)]
struct Word { group: Option<&'static str>, gloss: String, senses: Vec<String>, form: String, ipa: String, from: String, domain: Option<String>, obj: Value }

/// `makePidgin(spec)`.
pub fn make_pidgin(spec: &Value) -> Value {
    let id = st(spec, "id").to_string();
    let seed = st(spec, "seed").to_string();
    let years = num(spec, "until") - num(spec, "from");
    let stage = stage_of(years);
    // --- who gives the words ---
    let mut inputs: Vec<&Value> = spec["inputs"].as_array().unwrap().iter().collect();
    inputs.sort_by(|a, b| ford(num(b, "weight") - num(a, "weight")).then_with(|| cmp16(st(&a["lang"], "id"), st(&b["lang"], "id"))));
    let n = inputs.len();
    let mut total = 0.0;
    for i in &inputs { total += num(i, "weight"); }
    let share: Vec<f64> = inputs.iter().map(|i| num(i, "weight") / total).collect();
    let langs: Vec<&Value> = inputs.iter().map(|i| &i["lang"]).collect();
    let lex = langs[0];
    let host_ix: isize = inputs.iter().position(|i| i["host"].as_bool() == Some(true)).map_or(-1, |p| p as isize);
    let mixed = n > 1 && share[1] * 1.5 >= share[0];
    let lexicon_type = if mixed { "mixed" } else if share[0] >= 0.75 { "simplified lexifier" } else { "one lexifier" };
    let base: Vec<f64> = share.iter().map(|&s| if mixed { s } else { s * s }).collect();
    let words_of: Vec<HashMap<String, &Value>> = langs.iter().map(|l| {
        let mut m = HashMap::default();
        for w in l["words"].as_array().unwrap() { m.entry(st(w, "gloss").to_string()).or_insert(w); }
        m
    }).collect();
    let group_of = |s: &str| -> Option<&'static Group> { GROUPS.iter().find(|g| g.senses.contains(&s)) };

    // --- which meanings, from whom ---
    let size = size_of(stage);
    struct Picked { gloss: String, group: Option<&'static Group>, tries: Vec<usize> }
    let mut picked: Vec<Picked> = vec![];
    let mut seen: HashSet<String> = HashSet::default();
    for &gloss in CONCEPTS {
        if picked.len() >= size { break; }
        let g = group_of(gloss);
        let key = match g { Some(g) => format!("group:{}", g.id), None => gloss.to_string() };
        if seen.contains(&key) { continue; }
        let mut has: Vec<usize> = vec![];
        for k in 0..n {
            match g { Some(g) => if g.senses.iter().any(|s| words_of[k].contains_key(*s)) { has.push(k) }, None => if words_of[k].contains_key(gloss) { has.push(k) } }
        }
        if has.is_empty() { continue; }
        seen.insert(key.clone());
        let probe = if g.is_some() { None } else { words_of[has[0]].get(gloss).copied() };
        let pos: Option<&str> = match probe { Some(p) => p.get("pos").and_then(|x| x.as_str()), None => Some("x") };
        let domain: Option<&str> = match probe { Some(p) => p.get("domain").and_then(|x| x.as_str()), None => Some("grammar") };
        let weight_of = |k: usize| -> f64 {
            let mut w = base[k];
            if k as isize == host_ix && domain.map_or(false, |d| LOCAL.contains(&d)) { w *= 3.0; }
            if k == 0 && (pos.map_or(false, |p| GRAMMAR_POS.contains(&p)) || domain == Some("grammar") || g.is_some()) { w *= 4.0; }
            w
        };
        let mut rng = derive(&[&seed, &id, "pidgin-source", &key]);
        let mut order = has.clone();
        order.sort_by(|&a, &b| ford(weight_of(b) - weight_of(a)).then((a as i64).cmp(&(b as i64))));
        let first = *rng.pick_weighted(&has, |&k| weight_of(k)).unwrap();
        let mut tries = vec![first];
        tries.extend(order.into_iter().filter(|&k| k != first));
        picked.push(Picked { gloss: gloss.to_string(), group: g, tries });
    }

    // --- sounds: the common core ---
    let freq: Vec<HashMap<String, i64>> = langs.iter().map(|l| {
        let mut m = HashMap::default();
        for w in l["words"].as_array().unwrap() { for s in w["segs"].as_array().unwrap() { *m.entry(s.as_str().unwrap().to_string()).or_insert(0) += 1; } }
        m
    }).collect();
    let seg_of = |k: usize, ipa: &str| -> Option<&Value> { langs[k]["segments"].get(ipa) };
    let seg_keys = |k: usize| -> Vec<String> { langs[k]["segments"].as_object().unwrap().keys().cloned().collect() };
    let mut all_c: Vec<String> = vec![];
    let mut all_q: Vec<(String, Value)> = vec![];
    for k in 0..n {
        let mut keys = seg_keys(k);
        keys.sort_by(cmps);
        for ipa in keys {
            let s = seg_of(k, &ipa).unwrap();
            if st(s, "type") == "C" { if !all_c.contains(&ipa) { all_c.push(ipa); } }
            else {
                let q = quality(&ipa);
                if !all_q.iter().any(|(x, _)| *x == q) { all_q.push((q.clone(), json!({"ipa": q, "height": s["height"], "back": s["back"], "round": s["round"]}))); }
            }
        }
    }
    let has_c = |k: usize, ipa: &str| seg_of(k, ipa).map_or(false, |s| st(s, "type") == "C");
    let has_q = |k: usize, q: &str| seg_keys(k).iter().any(|ipa| st(seg_of(k, ipa).unwrap(), "type") == "V" && quality(ipa) == q);
    let support_c = |ipa: &str| { let mut s = 0.0; for k in 0..n { if has_c(k, ipa) { s += share[k]; } } s };
    let support_q = |q: &str| { let mut s = 0.0; for k in 0..n { if has_q(k, q) { s += share[k]; } } s };
    let feat_c = |ipa: &str| -> Option<&Value> { (0..n).find(|&k| has_c(k, ipa)).and_then(|k| seg_of(k, ipa)) };
    let is_marked = |v: &Value| num(v, "marked") > 0.0;
    let lex_freq = |ipa: &str| *freq[0].get(ipa).unwrap_or(&0);
    let lex_freq_q = |q: &str| { let mut c = 0; for (ipa, x) in &freq[0] { if seg_of(0, ipa).map_or(false, |s| st(s, "type") == "V") && quality(ipa) == q { c += x; } } c };
    let mut c_list = all_c.clone();
    c_list.sort_by(cmps);
    let mut kept_c: Vec<String> = c_list.iter().filter(|ipa| !is_marked(feat_c(ipa).unwrap()) && ((0..n).all(|k| has_c(k, ipa)) || (has_c(0, ipa) && support_c(ipa) >= 0.5))).cloned().collect();
    if kept_c.len() < 10 {
        let mut extra: Vec<String> = c_list.iter().filter(|ipa| has_c(0, ipa) && !is_marked(seg_of(0, ipa).unwrap()) && !kept_c.contains(ipa)).cloned().collect();
        extra.sort_by(|a, b| (lex_freq(b) - lex_freq(a)).cmp(&0).then(cmp16(a, b)));
        for ipa in extra { if kept_c.len() >= 10 { break; } kept_c.push(ipa); }
    }
    if kept_c.len() > 20 {
        kept_c.sort_by(|a, b| ford(support_c(b) - support_c(a)).then((lex_freq(b) - lex_freq(a)).cmp(&0)).then(cmp16(a, b)));
        kept_c.truncate(20);
    }
    kept_c.sort_by(cmps);
    let mut q_list: Vec<String> = all_q.iter().map(|x| x.0.clone()).collect();
    q_list.sort_by(cmps);
    let mut kept_v: Vec<String> = q_list.iter().filter(|q| (0..n).all(|k| has_q(k, q)) || (has_q(0, q) && support_q(q) >= 0.5)).cloned().collect();
    if kept_v.len() < 3 {
        let mut extra: Vec<String> = q_list.iter().filter(|q| has_q(0, q) && !kept_v.contains(q)).cloned().collect();
        extra.sort_by(|a, b| (lex_freq_q(b) - lex_freq_q(a)).cmp(&0).then(cmp16(a, b)));
        for q in extra { if kept_v.len() >= 3 { break; } kept_v.push(q); }
    }
    if kept_v.len() > 7 {
        kept_v.sort_by(|a, b| ford(support_q(b) - support_q(a)).then((lex_freq_q(b) - lex_freq_q(a)).cmp(&0)).then(cmp16(a, b)));
        kept_v.truncate(7);
    }
    kept_v.sort_by(cmps);
    let c_feat: HashMap<String, Value> = kept_c.iter().map(|ipa| (ipa.clone(), feat_c(ipa).unwrap().clone())).collect();
    let v_feat: HashMap<String, Value> = kept_v.iter().map(|q| (q.clone(), all_q.iter().find(|x| x.0 == *q).unwrap().1.clone())).collect();
    let nearest_c = |s: &Value| -> String {
        let (mut best, mut bd) = (String::new(), f64::INFINITY);
        for ipa in &kept_c { let d = cdist(s, &c_feat[ipa]); if d < bd { bd = d; best = ipa.clone(); } }
        best
    };
    let nearest_v = |s: &Value| -> String {
        let (mut best, mut bd) = (String::new(), f64::INFINITY);
        for q in &kept_v { let d = vdist(s, &v_feat[q]); if d < bd { bd = d; best = q.clone(); } }
        best
    };
    let coda_ok: Vec<String> = kept_c.iter().filter(|ipa| {
        let f = &c_feat[*ipa];
        let m = st(f, "manner");
        if !(m == "nasal" || is_liquid(m) || ipa.as_str() == "s") { return false; }
        let mut s = 0.0;
        for k in 0..n { if langs[k].get("codas").and_then(|c| c.as_array()).map_or(false, |c| c.iter().any(|x| x.as_str() == Some(ipa.as_str()))) { s += share[k]; } }
        s >= 0.5
    }).cloned().collect();
    let onset_max = |l: &Value| -> f64 { match l.get("onsetMax").and_then(|x| x.as_f64()) { Some(x) if x != 0.0 && !x.is_nan() => x, _ => 1.0 } };
    let clusters = langs.iter().all(|l| onset_max(l) >= 2.0);
    let default_v = if kept_v.iter().any(|q| q == "a") { "a".to_string() } else { kept_v[0].clone() };
    let liquid_at = |x: &str| c_feat.get(x).map_or(false, |f| is_liquid(st(f, "manner")));

    let adapt = |k: usize, word: &Value| -> (Vec<String>, Vec<Value>) {
        let mut steps: Vec<Value> = vec![];
        let mut segs: Vec<String> = vec![];
        for ipa in word["segs"].as_array().unwrap() {
            let ipa = ipa.as_str().unwrap();
            let to = match seg_of(k, ipa) {
                None => ipa.to_string(),
                Some(s) if st(s, "type") == "V" => { let q = quality(ipa); if v_feat.contains_key(&q) { q } else { nearest_v(s) } }
                Some(s) => if c_feat.contains_key(ipa) { ipa.to_string() } else { nearest_c(s) },
            };
            if to != ipa && !steps.iter().any(|x| x["kind"] == "sound" && x["from"] == ipa) { steps.push(json!({"kind": "sound", "from": ipa, "to": to})); }
            segs.push(to);
        }
        let is_v = |x: &str| v_feat.contains_key(x);
        if !segs.iter().any(|x| is_v(x)) { let at = segs.len().min(1); segs.insert(at, default_v.clone()); steps.push(json!({"kind": "vowel added", "at": 1, "v": default_v})); }
        let mut out: Vec<String> = vec![];
        let nn = segs.len();
        let first_v = segs.iter().find(|x| is_v(x)).cloned().unwrap();
        let mut i = 0;
        while i < nn {
            if is_v(&segs[i]) { out.push(segs[i].clone()); i += 1; continue; }
            let mut j = i;
            while j < nn && !is_v(&segs[j]) { j += 1; }
            let run: Vec<String> = segs[i..j].to_vec();
            let prev_v = out.iter().rev().find(|x| is_v(x)).cloned();
            let next_v = if j < nn { Some(segs[j].clone()) } else { None };
            let rl = run.len();
            if i == 0 {
                let keep = if clusters && rl >= 2 && liquid_at(&run[rl - 1]) { 2 } else { 1 };
                for r in 0..rl {
                    out.push(run[r].clone());
                    if (r as isize) < rl as isize - keep { out.push(first_v.clone()); steps.push(json!({"kind": "cluster broken", "at": out.len() - 1, "v": first_v})); }
                }
            } else if j == nn {
                let pv = prev_v.clone().unwrap();
                for r in 0..rl {
                    out.push(run[r].clone());
                    if !(r == 0 && rl == 1 && coda_ok.contains(&run[r])) { out.push(pv.clone()); steps.push(json!({"kind": "final vowel", "at": out.len() - 1, "v": pv})); }
                }
            } else {
                let nv = next_v.clone().unwrap();
                let keep_onset: isize = if clusters && rl >= 3 && liquid_at(&run[rl - 1]) { 2 } else { 1 };
                for r in 0..rl {
                    out.push(run[r].clone());
                    let is_coda = r == 0 && rl as isize > keep_onset && coda_ok.contains(&run[r]);
                    if (r as isize) < rl as isize - keep_onset && !is_coda { out.push(nv.clone()); steps.push(json!({"kind": "cluster broken", "at": out.len() - 1, "v": nv})); }
                }
            }
            i = j;
        }
        (out, steps)
    };
    // the first m syllables of an adapted word (one per vowel), and a coda the pidgin allows after them
    let clip = |segs: &[String], m: usize| -> Vec<String> {
        let (mut seen, mut end) = (0, segs.len());
        for i in 0..segs.len() { if v_feat.contains_key(&segs[i]) { seen += 1; if seen == m { end = i + 1; break; } } }
        if end < segs.len() && coda_ok.contains(&segs[end]) { end += 1; }
        segs[..end].to_vec()
    };

    // --- the words ---
    let mut used: HashMap<String, String> = HashMap::default();
    let mut words: Vec<Word> = vec![];
    let mut counts = vec![0i64; n];
    for p in &picked {
        let mut chosen: Option<(usize, &Value, String, Vec<String>, Vec<Value>, String, Option<Value>)> = None;
        for &k in &p.tries {
            let sense = match p.group { Some(g) => g.senses.iter().find(|s| words_of[k].contains_key(**s)).unwrap().to_string(), None => p.gloss.clone() };
            let w = words_of[k][&sense];
            let (full, steps) = adapt(k, w);
            // a word longer than MAX_SYLLABLES keeps its first two syllables, or three, else it stays whole
            let nsyl = full.iter().filter(|x| v_feat.contains_key(*x)).count();
            let forms: &[usize] = if nsyl > MAX_SYLLABLES { &[2, 3, 0] } else { &[0] };
            let mut free = false;
            for &m in forms {
                let segs = if m > 0 { clip(&full, m) } else { full.clone() };
                let ipa = segs.concat();
                let clipped = if m > 0 { Some(json!({"kind": "clipped", "syllables": nsyl, "kept": m, "lost": full[segs.len()..].concat()})) } else { None };
                free = !used.contains_key(&ipa);
                if chosen.is_none() || free { chosen = Some((k, w, sense.clone(), segs, steps.clone(), ipa, clipped)); }
                if free { break; }
            }
            if free { break; }
        }
        let (k, w, sense, segs, mut steps, ipa, clipped) = chosen.unwrap();
        let clash = used.get(&ipa).cloned();
        if clash.is_none() { used.insert(ipa.clone(), p.gloss.clone()); }
        if let Some(c) = clipped { steps.push(c); }
        if k != p.tries[0] { steps.push(json!({"kind": "homophony avoided", "note": format!("{}'s word sounded like another pidgin word", st(langs[p.tries[0]], "name"))})); }
        counts[k] += 1;
        let senses: Vec<String> = match p.group { Some(g) => g.senses.iter().filter(|s| (0..n).any(|kk| words_of[kk].contains_key(**s))).map(|s| s.to_string()).collect(), None => vec![p.gloss.clone()] };
        let gloss = senses[0].clone();
        let form = romanise(&segs);
        let mut o = Map::new();
        o.insert("gloss".into(), json!(gloss));
        o.insert("senses".into(), json!(senses));
        if let Some(v) = w.get("pos") { o.insert("pos".into(), v.clone()); }
        if let Some(v) = w.get("domain") { o.insert("domain".into(), v.clone()); }
        let from = st(langs[k], "id").to_string();
        o.insert("from".into(), json!(from));
        let src_segs = w["segs"].clone();
        let src_ipa: String = src_segs.as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
        o.insert("source".into(), json!({"lang": from, "gloss": sense, "ipa": src_ipa, "segs": src_segs}));
        o.insert("ipa".into(), json!(ipa));
        o.insert("segs".into(), json!(segs));
        o.insert("form".into(), json!(form));
        o.insert("steps".into(), Value::Array(steps));
        if let Some(c) = clash { o.insert("homophoneOf".into(), json!(c)); }
        words.push(Word { group: p.group.map(|g| g.id), gloss, senses, form, ipa, from, domain: w.get("domain").and_then(|d| d.as_str()).map(|d| d.to_string()), obj: Value::Object(o) });
    }
    let word_for = |g: &str| -> Option<&Word> { words.iter().find(|w| w.senses.iter().any(|s| s == g)) };

    // --- grammar ---
    let orders: Vec<String> = langs.iter().map(|l| order_of(&l["syntax"])).collect();
    let (mut order, mut order_why) = ("SVO".to_string(), "the languages disagree; SVO, the commonest pidgin order (APiCS)");
    let mut best = 0.0;
    for o in &orders {
        let mut w = 0.0;
        for k in 0..n { if orders[k] == *o { w += share[k]; } }
        if w > best { best = w; if w >= 0.6 { order = o.clone(); order_why = if w >= 0.999999 { "every language at the port has this order" } else { "most of the trade (by weight) speaks this order" }; } }
    }
    let vote = |key: &str, a: &'static str, b: &'static str| -> &'static str {
        let (mut wa, mut wb) = (0.0, 0.0);
        for k in 0..n { let v = langs[k].get("syntax").and_then(|s| s.get(key)).and_then(|x| x.as_str()); if v == Some(a) { wa += share[k]; } else if v == Some(b) { wb += share[k]; } }
        if wb > wa { b } else { a }
    };
    let adjective = vote("adjective", "AdjN", "NAdj");
    let demonstrative = vote("demonstrative", "DemN", "NDem");
    let adposition = if lex.get("syntax").and_then(|s| s.get("adposition")).and_then(|x| x.as_str()) == Some("postposition") { "postposition" } else { "preposition" };
    let verb_final = ixof(&order, 'V') > ixof(&order, 'O');
    let prep = word_for("at");
    let neg = word_for("not").or_else(|| word_for("no"));
    let completive = if stage == "jargon" { None } else { word_for("finish").or_else(|| word_for("already")) };
    let future = if stage == "jargon" { None } else { word_for("soon").or_else(|| word_for("tomorrow")) };
    let many = word_for("many").or_else(|| word_for("all"));
    let mut pronouns: Vec<Value> = vec![];
    for g in ["I", "you (sg)", "he"] { if let Some(w) = word_for(g) { pronouns.push(json!({"gloss": g, "ipa": w.ipa, "form": w.form})); } }
    for (g, sg) in [("we", "I"), ("you (pl)", "you (sg)"), ("they", "he")] {
        if stage != "jargon" && word_for(g).is_some() { let w = word_for(g).unwrap(); pronouns.push(json!({"gloss": g, "ipa": w.ipa, "form": w.form})); }
        else if let (Some(s), Some(m)) = (word_for(sg), many) { pronouns.push(json!({"gloss": g, "ipa": format!("{} {}", s.ipa, m.ipa), "form": format!("{} {}", s.form, m.form), "analytic": true})); }
    }
    let groups_used: Vec<Value> = GROUPS.iter().filter_map(|g| words.iter().find(|w| w.group == Some(g.id)).filter(|w| w.senses.len() > 1)
        .map(|w| json!({"word": w.form, "senses": w.senses, "note": g.note}))).collect();
    let reduplication = if stage == "expanded" {
        let mut ex: Vec<Value> = vec![];
        for (g, m) in [("small", "very small, tiny"), ("speak", "chatter, keep talking"), ("go", "walk about"), ("laugh", "laugh and laugh")] {
            if let Some(w) = word_for(g) { if !ex.iter().any(|e| e["base"] == w.form.as_str()) { ex.push(json!({"base": w.form, "ipa": format!("{}{}", w.ipa, w.ipa), "form": format!("{}{}", w.form, w.form), "meaning": m})); } }
        }
        json!({"use": "intensity and repetition, as in Tok Pisin toktok \"chatter\" and liklik \"small\"", "examples": ex})
    } else { Value::Null };
    let possession = if verb_final { "possessor before the noun, no marker".to_string() } else { match prep { Some(p) => format!("noun, then the general preposition {}, then the possessor (Tok Pisin haus bilong man)", p.form), None => "possessor after the noun, no marker".to_string() } };
    let tense = if stage == "jargon" { "none: time is told by words like yesterday and tomorrow".to_string() } else {
        format!("{}; {}", completive.map_or("no completive".to_string(), |c| format!("{} after the verb for a finished act", c.form)), future.map_or("no future word".to_string(), |f| format!("{} before the verb for a coming one", f.form)))
    };
    let grammar = json!({
        "order": order, "orderWhy": order_why, "adjective": adjective, "demonstrative": demonstrative, "adposition": adposition,
        "possession": possession,
        "inflection": "none: no case, gender, agreement or tense endings; every word has one form",
        "negation": neg.map_or("none recorded".to_string(), |w| format!("{} before the verb", w.form)),
        "tense": tense,
        "plural": many.map_or("none".to_string(), |w| format!("none, or {} before the noun", w.form)),
        "copula": "none: \"this boat big\"",
        "questions": "yes-no by rising intonation alone; question words stay where the answer would be (Tok Pisin yu laik wanem?)",
        "pronouns": pronouns,
        "multifunctional": groups_used,
        "reduplication": reduplication,
    });

    // --- sample sentences ---
    type T = Vec<Value>;
    let tok = |w: &Word, gl: &str| json!({"form": w.form, "ipa": w.ipa, "gloss": gl});
    let np = |noun: &str, adj: Option<&str>, dem: Option<&str>, poss: Option<&str>| -> Option<T> {
        let nw = word_for(noun)?;
        let mut parts = vec![tok(nw, noun)];
        if let Some(a) = adj { let aw = word_for(a)?; if adjective == "AdjN" { parts.insert(0, tok(aw, a)); } else { parts.push(tok(aw, a)); } }
        if let Some(d) = dem { let dw = word_for(d)?; if demonstrative == "DemN" { parts.insert(0, tok(dw, d)); } else { parts.push(tok(dw, d)); } }
        if let Some(p) = poss {
            let pw = word_for(p)?;
            match prep { Some(pr) if !verb_final => { parts.push(tok(pr, "of")); parts.push(tok(pw, p)); } _ => { parts.insert(0, tok(pw, p)); } }
        }
        Some(parts)
    };
    let pp = |noun: &str| -> Option<T> {
        let nn = np(noun, None, None, None)?;
        let Some(pr) = prep else { return Some(nn) };
        Some(if adposition == "postposition" { let mut v = nn; v.push(tok(pr, "to")); v } else { let mut v = vec![tok(pr, "to")]; v.extend(nn); v })
    };
    let one = |g: &str| -> Option<T> { word_for(g).map(|w| vec![tok(w, g)]) };
    let pron_tok = |g: &str| -> Option<T> { pronouns.iter().find(|x| x["gloss"] == g).map(|p| vec![json!({"form": p["form"], "ipa": p["ipa"], "gloss": g})]) };
    // O and IO: None = not given (undefined), Some(None) = given but missing (null)
    let clause = |s: Option<T>, v: &str, o: Option<Option<T>>, io: Option<Option<T>>, time: Option<Value>, negate: bool, compl: bool, fut: bool, end: Option<T>| -> Option<T> {
        let vw = word_for(v)?;
        let s = s?;
        if matches!(o, Some(None)) || matches!(io, Some(None)) { return None; }
        let mut vp = vec![];
        if negate { vp.push(tok(neg?, "not")); }
        if fut { vp.push(tok(future?, "FUT")); }
        vp.push(tok(vw, v));
        if compl { vp.push(tok(completive?, "COMPL")); }
        let mut objs: T = io.flatten().unwrap_or_default();
        objs.extend(o.flatten().unwrap_or_default());
        let mut out: T = match time { Some(t) => vec![t], None => vec![] };
        for c in order.chars() { match c { 'O' => out.extend(objs.iter().cloned()), 'S' => out.extend(s.iter().cloned()), 'V' => out.extend(vp.iter().cloned()), _ => {} } }
        if let Some(e) = end { out.extend(e); }
        Some(out)
    };
    let with_pred = |s: Option<T>, g: &str| -> Option<T> { let mut s = s?; s.push(tok(word_for(g)?, g)); Some(s) };
    let templates: Vec<(&str, Option<T>)> = vec![
        ("I give you fish.", clause(one("I"), "give", Some(np("fish", None, None, None)), Some(one("you (sg)")), None, false, false, false, None)),
        ("Do you want cloth?", clause(one("you (sg)"), "want", Some(np("cloth", None, None, None)), None, None, false, false, false, None)),
        ("This boat is big.", with_pred(np("boat", None, Some("this"), None), "big")),
        ("The man did not see the ship.", clause(np("man (human)", None, None, None), "see", Some(np("ship", None, None, None).or_else(|| np("boat", None, None, None))), None, None, true, false, false, None)),
        ("Tomorrow we go to the market.", match (word_for("tomorrow"), pp("market")) { (Some(t), Some(pl)) => clause(pron_tok("we"), "go", Some(Some(pl)), None, Some(tok(t, "tomorrow")), false, false, false, None), _ => None }),
        ("The merchant's house is far.", with_pred(np("house", None, None, Some("merchant")), "far")),
        ("What do you want?", clause(one("you (sg)"), "want", Some(one("what")), None, None, false, false, false, None)),
        ("I have already eaten.", clause(one("I"), "eat", None, None, None, false, true, false, None)),
        ("I will come again soon.", clause(one("I"), "come", None, None, None, false, false, true, Some(word_for("again").map_or(vec![], |a| vec![tok(a, "again")])))),
        ("Give me water.", (|| { let v = word_for("give")?; let me = one("I")?; let w = np("water", None, None, None)?;
            Some(if verb_final { let mut x = me; x.extend(w); x.push(tok(v, "give")); x } else { let mut x = vec![tok(v, "give")]; x.extend(me); x.extend(w); x }) })()),
        ("The price is good.", with_pred(np("price", None, None, None), "good")),
    ];
    let mut sentences: Vec<Value> = vec![];
    for (english, t) in templates {
        let Some(t) = t else { continue };
        let q = english.ends_with('?');
        let forms: Vec<&str> = t.iter().map(|x| x["form"].as_str().unwrap()).collect();
        let ipas: Vec<&str> = t.iter().map(|x| x["ipa"].as_str().unwrap()).collect();
        let gls: Vec<&str> = t.iter().map(|x| x["gloss"].as_str().unwrap()).collect();
        sentences.push(json!({"english": english, "words": t, "form": format!("{}{}", forms.join(" "), if q { "?" } else { "." }), "ipa": format!("{}{}", ipas.join(" "), if q { "?" } else { "" }), "gloss": gls.join(" ")}));
    }

    // --- what it leaves ---
    let leaves: Vec<Value> = langs.iter().map(|l| {
        let lid = st(l, "id");
        let loans: Vec<Value> = words.iter().filter(|w| w.from != lid && w.domain.as_deref().map_or(false, |d| TRADE_DOMAINS.contains(&d))).take(8)
            .map(|w| json!({"gloss": w.gloss, "form": w.form, "ipa": w.ipa, "origin": w.from})).collect();
        json!({"lang": lid, "loans": loans})
    }).collect();

    let (mut lex_c, mut lex_v) = (0, 0);
    for (_, s) in lex["segments"].as_object().unwrap() { if st(s, "type") == "C" { lex_c += 1; } else { lex_v += 1; } }
    let mut codas = coda_ok.clone();
    codas.sort_by(cmps);
    let mut out = Map::new();
    out.insert("id".into(), json!(id));
    if let Some(v) = spec.get("name") { out.insert("name".into(), v.clone()); }
    out.insert("from".into(), spec["from"].clone());
    out.insert("until".into(), spec["until"].clone());
    out.insert("years".into(), json!(years));
    out.insert("stage".into(), json!(stage));
    out.insert("lexiconType".into(), json!(lexicon_type));
    out.insert("lexifier".into(), lex["id"].clone());
    out.insert("inputs".into(), Value::Array(inputs.iter().enumerate().map(|(k, inp)| {
        let mut o = Map::new();
        o.insert("id".into(), langs[k]["id"].clone());
        if let Some(v) = langs[k].get("name") { o.insert("name".into(), v.clone()); }
        if let Some(v) = langs[k].get("family") { o.insert("family".into(), v.clone()); }
        o.insert("host".into(), json!(inp["host"].as_bool() == Some(true)));
        o.insert("weight".into(), inp["weight"].clone());
        o.insert("share".into(), json!(share[k]));
        o.insert("words".into(), json!(counts[k]));
        o.insert("order".into(), json!(orders[k]));
        Value::Object(o)
    }).collect()));
    out.insert("inventory".into(), json!({
        "consonants": kept_c, "vowels": kept_v,
        "syllable": format!("{}V{}", if clusters { "(C)(C)" } else { "(C)" }, if coda_ok.is_empty() { "" } else { "(C)" }),
        "codas": codas,
        "lexifierSizes": {"consonants": lex_c, "vowels": lex_v},
    }));
    out.insert("grammar".into(), grammar);
    out.insert("words".into(), Value::Array(words.iter().map(|w| w.obj.clone()).collect()));
    out.insert("sentences".into(), Value::Array(sentences));
    out.insert("leaves".into(), Value::Array(leaves));
    Value::Object(out)
}
