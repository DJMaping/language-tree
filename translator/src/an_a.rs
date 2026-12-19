//! Analysis, part one: the word sets, english_word(), and tokenise().
use crate::data::eng;
use crate::lex::*;
use crate::types::*;
use crate::util::*;

pub fn aux(w: &str) -> bool { eng().s.aux.contains(w) }
pub fn is_det(w: &str) -> bool { eng().s.dets.contains(w) }
pub fn is_conj(w: &str) -> bool { eng().s.conj.contains(w) }
pub fn is_prep(w: &str) -> bool { eng().preps.contains_key(w) }
pub fn is_pron(w: &str) -> bool { eng().pronouns.contains_key(w) }
pub fn time_word(w: &str) -> bool { eng().s.time_words.contains(w) }
pub fn time_noun(g: &str) -> bool { eng().s.time_nouns.contains(g) }
pub fn quant_of(w: &str) -> Option<&'static String> { eng().quant.get(w) }
pub fn is_quant(w: &str) -> bool { eng().quant.contains_key(w) }
pub fn interj_of(w: &str) -> Option<&'static String> { eng().interj.get(w) }
pub fn is_interj(w: &str) -> bool { eng().interj.contains_key(w) }
pub fn is_wh(w: &str) -> bool { eng().wh.contains_key(w) }
pub fn ordinal_of(w: &str) -> Option<&'static String> { eng().ordinals.get(w) }
pub fn is_subject_pron(w: &str) -> bool { ["i", "you", "he", "she", "we", "they"].contains(&w) }
pub fn is_unit(w: &str) -> bool { eng().s.units.contains(w) }
pub fn is_aux_verbish(t: &Tok) -> bool { aux(&t.w) }
pub fn s(x: &str) -> String { x.to_string() }
pub fn in_list(w: &str, l: &[&str]) -> bool { l.contains(&w) }
pub fn is_boundary_w(w: &str) -> bool { in_list(w, &[",", ";", ":", ".", "!", "?"]) }
pub fn at_boundary(t: Option<&Tok>) -> bool { match t { None => true, Some(t) => is_boundary_w(&t.w) } }
/// toks.get(i) with JS out-of-range = undefined
pub fn tk(toks: &[Tok], i: isize) -> Option<&Tok> { if i < 0 { None } else { toks.get(i as usize) } }
pub fn tw(toks: &[Tok], i: isize) -> &str { tk(toks, i).map(|t| t.w.as_str()).unwrap_or("") }

pub fn english_past(v: &str) -> String {
    let e = eng();
    for form in &e.irr_verbs_order {
        let (lemma, tense) = &e.irr_verbs[form];
        if lemma == v && tense == "PST" && !form.ends_with('_') { return form.clone(); }
    }
    if e.s.same_past.contains(v) { return v.to_string(); }
    if v.ends_with('e') { format!("{v}d") } else if test(r"[^aeiou]y$", v) { format!("{}ied", chop(v, 1)) } else { format!("{v}ed") }
}
pub fn english_plural(n: &str) -> String {
    let e = eng();
    for form in &e.irr_plurals_order { if e.irr_plurals[form] == n { return form.clone(); } }
    if e.s.same_plural.contains(n) { return n.to_string(); }
    if test(r"(s|x|z|ch|sh)$", n) { format!("{n}es") } else if test(r"[^aeiou]y$", n) { format!("{}ies", chop(n, 1)) } else { format!("{n}s") }
}

const UNIT_WORDS: [&str; 10] = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
const TEN_WORDS: [&str; 10] = ["", "ten", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];

/// A number English writes, as the meanings a language says it with, or None.
pub fn number_glosses(w: &str) -> Option<Vec<String>> {
    let e = eng();
    if let Some(n) = e.numbers.get(w) { return Some(vec![n.clone()]); }
    if let Some(&k) = e.teens.get(w) { return Some(vec!["ten".into(), UNIT_WORDS[k].into()]); }
    if let Some(m) = re(r"^([a-z]+ty)-([a-z]+)$").captures(w) {
        if TEN_WORDS.contains(&m.get(1)) && UNIT_WORDS.contains(&m.get(2)) { return Some(vec![m.get(1).into(), m.get(2).into()]); }
    }
    if !test(r"^\d+$", w) { return None; }
    let n: f64 = w.parse().ok()?;
    if n == 0.0 || n >= 1e15 { return None; }
    let below = |n: u64| -> Vec<String> {
        let mut v: Vec<String> = vec![];
        if n >= 100 { if n >= 200 { v.push(UNIT_WORDS[(n / 100) as usize].into()); } v.push("hundred".into()); }
        v.push(TEN_WORDS[((n % 100) / 10) as usize].into());
        v.push(UNIT_WORDS[(n % 10) as usize].into());
        v.into_iter().filter(|x| !x.is_empty()).collect()
    };
    let n = n as u64;
    let (tn, bn, mn, th) = (n / 1_000_000_000_000, (n % 1_000_000_000_000) / 1_000_000_000, (n % 1_000_000_000) / 1_000_000, (n % 1_000_000) / 1000);
    let mut out: Vec<String> = vec![];
    if tn > 0 { out.extend(below(tn)); out.push("trillion".into()); }
    if bn > 0 { out.extend(below(bn)); out.push("billion".into()); }
    if mn > 0 { out.extend(below(mn)); out.push("million".into()); }
    if th > 0 { if th > 1 || n >= 1_000_000 { out.extend(below(th)); } out.push("thousand".into()); }
    out.extend(below(n % 1000));
    Some(out)
}
pub fn is_number(w: &str) -> bool { number_glosses(w).is_some() }

pub fn english_word(w: &str) -> bool {
    let e = eng();
    !candidates(w).is_empty() || is_noun(w) || is_verb(w) || adj_of(w).is_some() || is_pron(w) || is_prep(w) || is_number(w) || is_quant(w) || is_interj(w) || is_wh(w)
        || is_conj(w) || time_word(w) || e.senses.contains_key(w) || ly_adverb(w).is_some()
        || e.months.iter().any(|m| m.to_lowercase() == w) || ["whose", "nothing", "something", "someone", "used"].contains(&w) || e.ordinals.contains_key(w) || e.irr_degree.contains_key(w) || converted_verb(w).is_some()
        || ["the", "a", "an", "this", "that", "these", "those", "not", "will", "do", "does", "did", "can", "could", "should", "would", "shall", "may", "ought", "must", "to", "there", "is", "are", "was", "were", "am", "been", "being", "have", "has", "had"].contains(&w)
}

pub fn read_gloss(t: &str) -> Option<&'static str> {
    Some(match t.to_lowercase().as_str() {
        "farl" => "dog", "verr" => "cow", "verr bull" => "bull", "osig" => "sheep", "nema" => "goat", "ata" => "pig", "tnsiam" => "chicken",
        "taletana" => "horse", "vasis" => "wheat", "tomeu" => "barley", "kenio" => "rice", _ => return None,
    })
}

pub fn letters(n: &str) -> String { n.chars().map(|c| if c.is_ascii_digit() { (b'a' + (c as u8 - b'0')) as char } else { c }).collect() }
pub fn unletters(s: &str) -> String { s.chars().map(|c| if ('a'..='j').contains(&c) { (b'0' + (c as u8 - b'a')) as char } else { c }).collect() }

/// "the twelfth-largest country": an ordinal past "tenth" written as its figure's.
pub fn ordinal_words(sentence: &str) -> String {
    let e = eng();
    rfi(sentence, r"\b(?:(twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety)-(first|second|third|fourth|fifth|sixth|seventh|eighth|ninth)|(eleventh|twelfth|thirteenth|fourteenth|fifteenth|sixteenth|seventeenth|eighteenth|nineteenth)|(twentieth|thirtieth|fortieth|fiftieth|sixtieth|seventieth|eightieth|ninetieth))\b", |c| {
        let n = if c.has(1) { e.tens[&c.get(1).to_lowercase()] + e.ord_units[&c.get(2).to_lowercase()] }
            else if c.has(3) { e.ord_teens[&c.get(3).to_lowercase()] } else { e.ord_tens[&c.get(4).to_lowercase()] };
        format!("{n}th")
    })
}

pub fn mark_months(sentence: &str) -> String {
    let e = eng();
    rf(sentence, r"\b(January|February|March|April|May|June|July|August|September|October|November|December|january|february|april|june|july|august|september|october|november|december)\b", |c| {
        let w = c.get(1);
        let keep = (w == "March" || w == "May") && ({
            let before = rl(c.before(), "[\"\u{201c}\u{201d}'\u{2018}\u{2019}(]", "");
            before.trim().is_empty()
        } || (w == "May" && test(r"^\s+(?:I|you|he|she|it|we|they|not)\b", c.after())));
        if keep { c.whole().to_string() } else {
            let k = e.months.iter().position(|x| x.to_lowercase() == w.to_lowercase()).map(|k| k as i32).unwrap_or(-1) + 1;
            format!("month_{k}")
        }
    })
}

const QUARTER: &str = r"(?:north|south|east|west)(?:-?(?:east|west))?";

/// rest.split(/(?<=\bQUARTER)\s*(?:[,;]\s*(?:and\s+)?|\s+and\s+(?!(?:the\s+)?QUARTER\b))/i): the engine has no variable-length lookbehind, so the quarter is checked before each match
fn split_quarters(rest: &str) -> Vec<String> {
    let q = QUARTER;
    let r = rei(&format!(r"\s*(?:[,;]\s*(?:and\s+)?|\s+and\s+(?!(?:the\s+)?{q}\b))"));
    let endq = rei(&format!(r"\b{q}$"));
    let mut parts = vec![];
    let (mut last, mut pos) = (0usize, 0usize);
    while pos <= rest.len() {
        let Some(c) = r.captures_from(rest, pos) else { break };
        if endq.is_match(c.before()) {
            parts.push(rest[last..c.start()].to_string());
            last = c.end();
            pos = if c.end() > c.start() { c.end() } else { c.end() + 1 };
        } else {
            let step = rest[c.start()..].chars().next().map(|ch| ch.len_utf8()).unwrap_or(1);
            pos = c.start() + step;
        }
    }
    parts.push(rest[last..].to_string());
    parts
}
/// "A to the west, B and C to the north": each part with its side, or None where one has no side.
fn side_parts(rest: &str) -> Option<Vec<Vec<String>>> {
    let parts: Vec<String> = split_quarters(rest).into_iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
    let side_re = rei(&format!(r"^(.+?)\s+(?:(?:to|on|in)\s+the\s+|)({q}(?:\s+and\s+{q})*)$", q = QUARTER));
    let sides: Vec<Option<Vec<String>>> = parts.iter().map(|x| side_re.captures(x).map(|c| (0..=2).map(|i| c.get(i).to_string()).collect())).collect();
    if parts.len() < 2 || sides.iter().any(|x| match x { None => true, Some(x) => testi(r"\bborders?\b|^with\b", &x[1]) || x[1].split_whitespace().count() > 10 }) { return None; }
    Some(sides.into_iter().map(|x| x.unwrap()).collect())
}
fn sides_first(rest: &str) -> Option<Vec<Vec<String>>> {
    let lead = format!(r"(?:(?:to|on|in)\s+)?the\s+({q}(?:\s+and\s+{q})*)\s+by\s+", q = QUARTER);
    let next = format!(r"(?:(?:to|on|in)\s+)?the\s+{q}(?:\s+and\s+{q})*\s+by\s+", q = QUARTER);
    let r = rei(&format!(r"\s*(?:[,;]\s*(?:and\s+)?|\s+and\s+)(?={next})"));
    let mut parts: Vec<String> = vec![];
    let mut last = 0;
    for c in r.captures_all(rest) { parts.push(rest[last..c.start()].to_string()); last = c.end(); }
    parts.push(rest[last..].to_string());
    let parts: Vec<String> = parts.into_iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
    let lr = rei(&format!(r"^{lead}(.+)$"));
    let sides: Vec<Option<Vec<String>>> = parts.iter().map(|x| lr.captures(x).map(|q| vec![x.clone(), q.get(2).to_string(), q.get(1).to_string()])).collect();
    if parts.len() < 2 || sides.iter().any(|x| x.is_none()) { return None; }
    Some(sides.into_iter().map(|x| x.unwrap()).collect())
}

pub fn borders_each(sentence: &str) -> String {
    let mut sentence = rl1(sentence, r"^([^,]+?),?\s+(?:officially|formally)\s+(the\s+[^,]+?),?\s+(is|was|are|were)\b", "$1, officially $2, $3");
    sentence = rl1(&sentence, r"^([^,]+?)\s+or\s+(?:simply\s+)?(the\s+[^,]+?),\s+(is|was|are|were)\b", "$1, or $2, $3");
    sentence = rf1(&sentence, r"^(An? [^,]{3,60}), ((?:\p{Lu}[\p{L}'-]*)(?: \p{Lu}[\p{L}'-]*)*) (is|was|are|were|has|had)\b", |c| format!("{}, {}, {}", c.get(2), c.get(1), c.get(3)));
    // ("Curata is a country in Atirha, bordered by Raledria on the north...": the country is "it" of each clause)
    let trimmed = sentence.trim().to_string();
    if let Some(tail) = rei(r"^(.+?),\s+bordered\s+by\s+(.+?)\s*([.!?])?$").captures(&trimmed) {
        if !testi(r"\bbordered\s+by\b", tail.get(1)) {
            let each = borders_each(&format!("It is bordered by {}{}", tail.get(2), if tail.has(3) { tail.get(3) } else { "." }));
            if !test(r"^It is bordered", &each) {
                return format!("{}; {}", tail.get(1), rl1(&each, r"^The\b", "the"));
            }
        }
    }
    // ("it borders Darewa and Lycroa to the east, Emara to the south...")
    if let Some(active) = rei(r"^(.*?\b(?:borders|border|bordered)\s+)(?!by\b)(.+?)\s*([.!?])?$").captures(&trimmed) {
        if !testi(r"\b(?:is|are|was|were)\s+bordered\b", active.get(1)) {
            if let Some(ps) = side_parts(active.get(2)) {
                let verb = re(r"(\S+)\s+$").captures(active.get(1)).unwrap().get(1).to_string();
                let joiner = if ps.iter().any(|p| testi(r"\sand\s", &p[1])) { "; and " } else { ", and " };
                let body: Vec<String> = ps.iter().enumerate().map(|(k, p)| format!("{}{} to the {}", if k > 0 { format!("{verb} ") } else { String::new() }, p[1], p[2])).collect();
                return format!("{}{}{}", active.get(1), body.join(joiner), if active.has(3) { active.get(3) } else { "." });
            }
        }
    }
    let Some(m) = rei(r"^(.+?)\s+(is|are|was|were)\s+bordered\s+(.+?)\s*([.!?])?$").captures(&trimmed) else { return sentence; };
    let (subj, be, after, end) = (m.get(1), m.get(2), m.get(3), m.get(4));
    let sides = if testi(r"^by\s+", after) { side_parts(&rli(after, r"^by\s+", "")) } else { sides_first(after) };
    let Some(sides) = sides else { return sentence; };
    let obj = if testi(r"^it$", subj) { "it".to_string() } else if testi(r"^they$", subj) { "them".to_string() } else { rl1(subj, r"^The\b", "the") };
    let verb = if testi(r"^(was|were)$", be) { "bordered" } else { "borders" };
    let pairs = sides.iter().any(|x| testi(r"\sand\s", &x[1]));
    let body: Vec<String> = sides.iter().enumerate().map(|(k, x)| {
        let who = &x[1];
        let who2 = if k == 0 { who.clone() } else { rl1(who, r"^The\b", "the") };
        let vb = if testi(r"\sand\s", who) && verb == "borders" { "border" } else { verb };
        format!("{who2} {vb} {obj} to the {}", x[2])
    }).collect();
    format!("{}{}", body.join(if pairs { "; and " } else { ", and " }), if m.has(4) { end } else { "." })
}

pub fn is_verbish(t: Option<&Tok>) -> bool {
    let Some(t) = t else { return false };
    aux(&t.w) || is_verb(&t.w) || (test(r"[^e]ed$", &t.w) && t.w.chars().count() > 5 && !is_noun(&t.w) && (is_noun(&chop(&t.w, 2)) || is_noun(&chop(&t.w, 1))))
}
