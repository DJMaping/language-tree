//! js/engine/text/lessons.js: eight short lessons in a language, their rules read off its own grammar, their words
//! and sentences its own, and questions with four answers. `say(english)` is the translator bound to the language.
use super::land_sayings::{joined, said};
use super::living::data;
use crate::features::word_to_ipa;
use crate::lexicon::calendar::words_by;
use crate::lexicon::court::Spoken;
use crate::types::{truthy, Entry, Ph};
use serde_json::{json, Value};

/// What lessons read besides the words: `state.paradigm.categories`, `state.phonotactics`, the inventory.
pub struct Grammar<'a> { pub categories: &'a Value, pub phonotactics: &'a Value, pub consonants: &'a [Ph], pub vowels: &'a [Ph] }

struct Plan { id: &'static str, title: &'static str, rules: Vec<Option<String>>, words: Vec<&'static str>, say: &'static [&'static str] }

fn like(ph: &str) -> Option<&'static str> { data()["LIKE"].get(ph).and_then(|v| v.as_str()) }

fn sound_note(ph: &str) -> Option<String> {
    if let Some(w) = like(ph) { return Some(format!("as in {w}")); }
    if let Some(h) = data()["HOW"].get(ph).and_then(|v| v.as_str()) { return Some(h.into()); }
    for (mark, with) in [('\u{2bc}', "with a pop of the throat (an ejective)"), ('\u{2b0}', ""), ('\u{2b7}', "with rounded lips"), ('\u{2b2}', "with a y in it"), ('\u{2d0}', "held longer")] {
        if let Some(base) = ph.strip_suffix(mark) {
            return Some(if mark == '\u{2b0}' { format!("{base} with a puff of breath, as in English {}", if like(base).is_some() { "at the start of a word" } else { "pin" }) } else { format!("{base} {with}") });
        }
    }
    ph.contains('\u{303}').then(|| "said through the nose, as in French bon".into())
}

fn tone(p: &Ph) -> bool { p.vow().and_then(|v| v.tone).is_some_and(|t| t != 0.0) }

fn plans(st: &Spoken, g: &Grammar) -> Vec<Plan> {
    let s = |k: &str| st.syntax.get(k).and_then(|v| v.as_str()).unwrap_or("");
    let c = g.categories;
    let list = |k: &str| -> Vec<&str> { c.get(k).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default() };
    let len = |k: &str| c.get(k).and_then(|v| v.as_array()).map_or(0, |a| a.len());
    let (tenses, numbers) = (list("tenses"), list("numbers"));
    let table = |t: &str, k: &str| data()[t].get(k).and_then(|v| v.as_str());
    let art = c.get("articles").cloned().unwrap_or(Value::Null);
    // the first sentence of the stress rule's note
    let weight = g.phonotactics.pointer("/stress/rule").and_then(|v| v.as_str()).and_then(|k| table("STRESS", k)).map(|s| s.to_string()).or_else(|| g.phonotactics.pointer("/stress/note").and_then(|v| v.as_str()).filter(|n| !n.is_empty())
        .map(|n| n.find(". ").map_or(n, |i| &n[..=i]).replace(" \u{2014} ", ": ")));
    let toned = g.vowels.iter().any(tone) || st.entries.iter().any(|e| e.core && !e.retired() && e.form.iter().any(tone));
    let time = |t: &str| match t { "PST" => Some("the past"), "FUT" => Some("the future"), "PRF" => Some("what is done and still matters"), "PRS" => Some("the present"),
        "NPST" => Some("now and later"), "IPFV" => Some("what goes on"), "PFV" => Some("what is finished"), _ => None };
    let r = |x: &str| Some(x.to_string());
    vec![
        Plan { id: "sounds", title: "Sounds", words: vec!["water", "fire", "sun", "moon", "mother", "father"], say: &[],
            rules: vec![weight, if toned { r("The pitch of a syllable is part of the word: said on another note it may be another word.") } else { None }] },
        Plan { id: "hello", title: "Hello", words: vec!["yes", "no", "good", "name"], rules: vec![], say: &["Hello.", "How are you?", "I am well, thank you.", "What is your name?", "Goodbye."] },
        Plan { id: "things", title: "Things", words: vec!["house", "dog", "cat", "tree", "bread"], say: &["The house is big.", "The dog is small.", "This is bread.", "This is my house."],
            rules: vec![
                if truthy(art.get("definite")) {
                    Some(format!("\u{201c}The\u{201d} is {}{}.", if art["definite"] == "word" { "a word of its own" } else { "part of the noun" },
                        if truthy(art.get("indefinite")) { "; so is \u{201c}a\u{201d}" } else { ", and there is no \u{201c}a\u{201d}" }))
                } else { r("There is no \u{201c}the\u{201d}: \u{201c}dog\u{201d} and \u{201c}the dog\u{201d} are said alike.") },
                r(match s("adjective") { "mixed" => "A describing word may come before its noun or after it.", "NAdj" => "A describing word follows its noun: \u{201c}house big\u{201d}.",
                    _ => "A describing word comes before its noun, as in English." }),
                (len("genders") > 0).then(|| format!("Every noun belongs to one of {} classes, and other words change to match.", len("genders"))),
            ] },
        Plan { id: "many", title: "One and many", words: vec!["one", "two", "three", "four", "five"], say: &["I see two dogs.", "The dogs are big.", "Three women come."],
            rules: vec![
                if numbers.contains(&"PL") { Some(format!("Nouns change for more than one{}, where the language bothers to mark it.", if numbers.contains(&"DU") { ", and again for exactly two" } else { "" })) }
                    else { r("Nouns do not change for more than one: the number does the work.") },
                r(if s("numeral") == "NNum" { "The number follows the thing counted: \u{201c}dogs two\u{201d}." } else { "The number comes before the thing counted." }),
                c.get("classifiers").filter(|v| truthy(Some(v))).map(|k| format!("Between number and thing there {} a counting word, as in \u{201c}three sheets of paper\u{201d}.", if k["use"] == "optional" { "may stand" } else { "stands" })),
            ] },
        Plan { id: "doing", title: "Who does what", words: vec!["eat", "see", "give", "child", "woman"], say: &["The cat sees the dog.", "The dog sees the cat.", "I eat bread.", "The woman gives the child bread."],
            rules: vec![
                table("ORDER", s("order")).map(|o| format!("The order is {o}.")),
                if len("cases") > 0 { Some(format!("The ending of a noun says its part in the sentence ({} forms).", len("cases"))) } else { r("Nouns have no case endings: place in the sentence says who does it.") },
                r(if len("persons") > 0 { "The verb changes with who does it." } else { "The verb is the same whoever does it." }),
            ] },
        Plan { id: "when", title: "Yesterday and tomorrow", words: vec!["yesterday", "tomorrow", "day", "night"], say: &["I see the sun.", "Yesterday I saw the moon.", "Tomorrow I will see the sea."],
            rules: vec![if len("tenses") > 1 { Some(format!("The verb has forms for {}.", tenses.iter().filter_map(|t| time(t)).collect::<Vec<_>>().join(", "))) }
                else { r("The verb does not change with time: words like \u{201c}yesterday\u{201d} say when.") }] },
        Plan { id: "asking", title: "Asking and saying no", words: vec!["who", "what", "where", if s("negation").ends_with("fix") { "when" } else { "not" }],
            say: &["Do you see the dog?", "I do not see the dog.", "Where is the water?", "Who eats the bread?"],
            rules: vec![
                table("POLAR", s("polar")).map(|p| format!("A yes-or-no question {p}.")).or_else(|| r("A yes-or-no question is a plain sentence said with a rising voice.")),
                r(if s("question") == "initial" { "A word like \u{201c}what\u{201d} goes first." } else { "A word like \u{201c}what\u{201d} stays where its answer would be." }),
                Some(format!("\u{201c}Not\u{201d} is {}.", table("NOT", s("negation")).unwrap_or("a word of its own"))),
            ] },
        Plan { id: "talk", title: "A talk with a stranger", words: vec!["market", "road", "friend"], rules: vec![r("No new rules: every piece of this has come before, or can be guessed.")],
            say: &["Good morning.", "Where is the market?", "It is near.", "I want bread and water.", "Thank you, my friend."] },
    ]
}

/// A word or a sentence met in a lesson.
#[derive(Clone)]
struct Met { english: String, spelling: String, ipa: String, sentence: bool }

/// `lessons(state, say, seed)`; each lesson's sentences carry the translator's words.
pub fn lessons(st: &Spoken, g: &Grammar, say: &dyn Fn(&str) -> Result<Value, String>, seed: &str) -> Vec<Value> {
    let by = words_by(st.entries);
    let word = |e: &Entry| json!({"english": e.gloss, "ipa": word_to_ipa(&e.form), "spelling": st.spell(e)});
    let mut met: Vec<Met> = vec![];
    let mut out = vec![];
    for (i, l) in plans(st, g).into_iter().enumerate() {
        let words: Vec<Value> = l.words.iter().filter_map(|w| by.get(w)).map(|e| word(e)).collect();
        let sentences: Vec<Value> = l.say.iter().filter_map(|en| {
            let s = said(say, en)?;
            let ws: Vec<Value> = s.iter().flat_map(|x| x.get("words").and_then(|w| w.as_array()).cloned().unwrap_or_default()).collect();
            Some(json!({"english": en, "spelling": joined(&s, "spelling", " "), "ipa": joined(&s, "ipa", " \u{2016} "), "words": ws, "sentences": s}))
        }).collect();
        let of = |v: &Value, sentence| { let f = |k: &str| v[k].as_str().unwrap().to_string(); Met { english: f("english"), spelling: f("spelling"), ipa: f("ipa"), sentence } };
        let mine: Vec<Met> = words.iter().map(|w| of(w, false)).chain(sentences.iter().map(|w| of(w, true))).collect();
        met.extend(mine.iter().cloned());
        let mut o = json!({"id": l.id, "title": l.title, "rules": l.rules.into_iter().flatten().collect::<Vec<_>>(), "words": words, "said": sentences});
        if i == 0 { o["sounds"] = sounds(g, &by.values().copied().collect::<Vec<_>>(), &word); }
        o["quiz"] = json!(quiz(&mine, &met, seed, l.id));
        out.push(o);
    }
    out
}

/// Every sound of the language with a common word that has it, and how an English speaker may come by it.
fn sounds(g: &Grammar, words: &[&Entry], word: &dyn Fn(&Entry) -> Value) -> Value {
    let mut common: Vec<&Entry> = words.iter().copied().filter(|e| e.core).collect();
    common.sort_by(|a, b| a.rank.total_cmp(&b.rank));
    Value::Array(g.consonants.iter().chain(g.vowels).filter_map(|p| {
        let e = common.iter().find(|e| e.form.iter().any(|x| x.ipa == p.ipa))?;
        Some(json!({"ipa": p.ipa, "vowel": p.is_vowel(), "known": like(&p.ipa).is_some(), "note": sound_note(&p.ipa), "example": word(e)}))
    }).collect())
}

/// Four questions from a lesson, their wrong answers from all that has been met.
fn quiz(mine: &[Met], met: &[Met], seed: &str, id: &str) -> Vec<Value> {
    let mut r = crate::derive!(seed, "lessons", id);
    let mut order: Vec<(f64, &Met)> = mine.iter().map(|x| (r.float(0.0, 1.0), x)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    order.into_iter().take(4).enumerate().filter_map(|(i, (_, x))| {
        let to_english = i % 2 == 0;
        let show = |y: &Met| if to_english { y.english.clone() } else { y.spelling.clone() };
        let right = show(x);
        let mut others: Vec<String> = vec![];
        for y in met.iter().filter(|y| y.sentence == x.sentence && y.spelling != x.spelling && y.english != x.english) { let t = show(y); if t != right && !others.contains(&t) { others.push(t); } }
        let mut wrong: Vec<(f64, String)> = others.into_iter().map(|t| (r.float(0.0, 1.0), t)).collect();
        wrong.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut answers: Vec<String> = wrong.into_iter().take(3).map(|w| w.1).collect();
        let at = r.int(0, answers.len() as i64) as usize;
        answers.insert(at, right);
        let ask = if to_english { format!("What does \u{201c}{}\u{201d} mean?", x.spelling) } else { format!("How do you say \u{201c}{}\u{201d}?", x.english) };
        (answers.len() > 1).then(|| json!({"ask": ask, "ipa": to_english.then(|| x.ipa.clone()), "answers": answers, "right": at}))
    }).collect()
}
