//! js/engine/text/sentence.js: sample sentences, the same glossed template rendered through each language's own
//! lexicon, paradigm and word order; the reader-safe IPA; and a prose description of how a language sounds.
//!
//! Sentences are read and returned as JSON objects (`Value`), as the JS spreads each template word into its rendered
//! word. The state is passed as the pieces it reads ([`SState`]).
use crate::features::word_to_ipa;
use crate::js;
use crate::morphology::paradigm::split_form;
use crate::phonology::phonotactics::{repair_hiatus, syllabify, PtView};
use crate::phonology::romanise::Romanisation;
use crate::syntax::parameters::order_of;
use crate::types::{truthy, Entry, Inventory, Paradigm, Ph, Syntax, Word};
use serde_json::{json, Map, Value};

/// SENTENCES
pub fn sentences() -> Value {
    let w = |gloss: &str, role: &str, cell: Option<&str>| json!({"gloss": gloss, "role": role, "cell": cell});
    json!([
        {"id": "gift", "english": "The woman gives water to the child.", "note": "Exercises three cases at once: subject, object and recipient.",
            "words": [w("woman", "subject", Some("NOM.SG")), w("give", "verb", Some("PRS.3SG")), w("water", "object", Some("ACC.SG")), w("child", "oblique", Some("DAT.SG"))]},
        {"id": "mountain", "english": "Two men went to the mountain.", "note": "Plural subject and a past tense \u{2014} the two cells that erode first.",
            "words": [w("two", "modifier", None), w("man (human)", "subject", Some("NOM.PL")), w("go", "verb", Some("PST.3PL")), w("mountain", "oblique", Some("LOC.SG"))]},
        {"id": "fire", "english": "I see the fire and the smoke.", "note": "First person, and two coordinated objects.",
            "words": [w("I", "subject", None), w("see", "verb", Some("PRS.1SG")), w("fire", "object", Some("ACC.SG")), w("and", "particle", None), w("smoke", "object", Some("ACC.SG"))]},
        {"id": "passage",
            "english": "The old man came to the river at night. He saw a white bird on a stone. The bird said: I know your name. The man was afraid and did not speak. The bird flew to the mountain, and the man went to his house. He said to his children: I saw a star fall into the sea. But they did not believe him.",
            "note": "A long passage - enough running speech to hear the rhythm, the syllable canon and the tone.",
            "long": true,
            "clauses": [
                [w("old", "modifier", None), w("man (human)", "subject", Some("NOM.SG")), w("come", "verb", Some("PST.3SG")), w("river", "oblique", Some("DAT.SG")), w("night", "oblique2", Some("LOC.SG"))],
                [w("he", "subject", None), w("see", "verb", Some("PST.3SG")), w("white", "modifier", None), w("bird", "object", Some("ACC.SG")), w("stone", "oblique", Some("LOC.SG"))],
                [w("bird", "subject", Some("NOM.SG")), w("say", "verb", Some("PST.3SG")), w("I", "subject2", None), w("know", "verb2", Some("PRS.1SG")), w("name", "object", Some("ACC.SG"))],
                [w("man (human)", "subject", Some("NOM.SG")), w("fear", "verb", Some("PST.3SG")), w("and", "particle", None), w("not", "particle2", None), w("say", "verb2", Some("PST.3SG"))],
                [w("bird", "subject", Some("NOM.SG")), w("fly", "verb", Some("PST.3SG")), w("mountain", "oblique", Some("DAT.SG")), w("and", "particle", None),
                    w("man (human)", "subject2", Some("NOM.SG")), w("go", "verb2", Some("PST.3SG")), w("house", "oblique2", Some("DAT.SG"))],
                [w("he", "subject", None), w("say", "verb", Some("PST.3SG")), w("child", "oblique", Some("DAT.PL")), w("I", "subject2", None), w("see", "verb2", Some("PST.1SG")),
                    w("star", "object", Some("ACC.SG")), w("fall", "verb3", Some("PST.3SG")), w("sea", "oblique2", Some("LOC.SG"))],
                [w("but", "particle", None), w("they", "subject", None), w("not", "particle2", None), w("believe", "verb", Some("PST.3PL"))],
            ]},
    ])
}

/// ORDERS
fn order_roles(order: &str) -> Option<[&'static str; 8]> {
    Some(match order {
        "SVO" => ["subject", "verb", "object", "oblique", "oblique2", "subject2", "verb2", "verb3"],
        "SOV" => ["subject", "object", "oblique", "oblique2", "verb", "subject2", "verb2", "verb3"],
        "VSO" => ["verb", "subject", "object", "oblique", "oblique2", "subject2", "verb2", "verb3"],
        "VOS" => ["verb", "object", "oblique", "oblique2", "subject", "subject2", "verb2", "verb3"],
        "OVS" => ["object", "oblique", "oblique2", "verb", "subject", "subject2", "verb2", "verb3"],
        "OSV" => ["object", "oblique", "oblique2", "subject", "verb", "subject2", "verb2", "verb3"],
        _ => return None,
    })
}

/// The parts of a state sentence.js reads.
#[derive(Clone, Copy)]
pub struct SState<'a> {
    pub paradigm: Option<&'a Paradigm>,
    pub entries: &'a [Entry],
    pub phonotactics: Option<&'a PtView>,
    pub romanisation: &'a Romanisation,
    pub syntax: Option<&'a Syntax>,
}

fn class_of(e: &Entry) -> Option<&str> { match &e.class { Some(Some(c)) if !c.is_empty() => Some(c), _ => None } }

/// `inflect(entry, cell, state)`: one lexeme in one paradigm cell (None: no entry).
pub fn inflect(entry: Option<&Entry>, cell: Option<&str>, st: &SState) -> Option<Word> {
    let entry = entry?;
    let (Some(cell), Some(cls_id)) = (cell.filter(|c| !c.is_empty()), class_of(entry)) else { return Some(entry.form.clone()) };
    let Some(cls) = st.paradigm.and_then(|p| p.classes.get(cls_id)) else { return Some(entry.form.clone()) };
    let Some(target) = cls.cells.get(cell) else { return Some(entry.form.clone()) };
    if cls.exemplar_id.as_deref() == Some(entry.id.as_str()) && !target.form.is_empty() { return Some(target.form.clone()); }
    let Some(stem_entry) = cls.exemplar_id.as_deref().and_then(|x| st.entries.iter().find(|e| e.id == x)) else { return Some(entry.form.clone()) };
    let stem = &stem_entry.form;
    let ex = &target.form;
    let cats = st.paradigm.map(|p| &p.categories);
    if (cats.is_some_and(|c| c.person_position == "prefix") && cls.pos == "v") || (cats.is_some_and(|c| c.noun_class_prefix) && cls.pos == "n") {
        if let Some(cut) = split_form(Some(stem), Some(&cls.cells), cell) {
            if cut.pre.is_empty() && cut.post.is_empty() { return Some(entry.form.clone()); }
            let mut all = cut.pre.clone();
            all.extend(entry.form.iter().cloned());
            all.extend(cut.post.iter().cloned());
            return Some(repair_hiatus(&all, st.phonotactics));
        }
    }
    let mut shared = 0;
    while shared < stem.len() && shared < ex.len() && stem[shared].ipa == ex[shared].ipa { shared += 1; }
    let mut tail = 0;
    while tail < stem.len() && tail < ex.len() && stem[stem.len() - 1 - tail].ipa == ex[ex.len() - 1 - tail].ipa { tail += 1; }
    if tail > shared && tail >= std::cmp::max(1, stem.len().saturating_sub(1)) && ex.len() > tail {
        let mut all: Word = ex[..ex.len() - tail].to_vec();
        all.extend(entry.form.iter().cloned());
        return Some(repair_hiatus(&all, st.phonotactics));
    }
    let ending = &ex[shared..];
    if ending.is_empty() { return Some(entry.form.clone()); }
    let mut all = entry.form.clone();
    all.extend(ending.iter().cloned());
    Some(repair_hiatus(&all, st.phonotactics))
}

/// `s[0].toUpperCase() + s.slice(1)`, by UTF-16 unit.
fn capitalise_first(s: &str) -> String {
    let u = js::to16(s);
    if u.is_empty() { return String::new(); }
    let first = js::from16(&u[..1]);
    let up: String = if (0xD800..=0xDFFF).contains(&u[0]) { first } else { first.to_uppercase() };
    up + &js::from16(&u[1..])
}

fn g<'a>(v: &'a Value, k: &str) -> Option<&'a Value> { v.get(k) }
fn gs<'a>(v: &'a Value, k: &str) -> Option<&'a str> { v.get(k).and_then(|x| x.as_str()) }
fn set(m: &mut Map<String, Value>, k: &str, v: Option<&Value>) { if let Some(v) = v { m.insert(k.into(), v.clone()); } }

/// `renderSentence(state, sentence, opts)`: one sentence (or a passage of clauses) in one language. `order` and
/// `syntax` are `opts.order` and `opts.syntax`.
pub fn render_sentence(st: &SState, sentence: &Value, order: Option<&str>, syntax: Option<&Syntax>) -> Value {
    if let Some(Value::Array(clauses)) = g(sentence, "clauses").filter(|c| truthy(Some(c))) {
        let parts: Vec<Value> = clauses.iter().map(|words| {
            let mut s = sentence.as_object().cloned().unwrap_or_default();
            s.insert("clauses".into(), Value::Null);
            s.insert("words".into(), words.clone());
            render_sentence(st, &Value::Object(s), order, syntax)
        }).collect();
        let joined = parts.iter().map(|x| { let s = gs(x, "spelling").unwrap_or(""); s.strip_suffix('.').unwrap_or(s).to_string() }).collect::<Vec<_>>().join(". ");
        let ipas: Vec<&str> = parts.iter().map(|x| gs(x, "ipa").unwrap_or("")).collect();
        let mut o = Map::new();
        set(&mut o, "id", g(sentence, "id"));
        set(&mut o, "english", g(sentence, "english"));
        set(&mut o, "note", g(sentence, "note"));
        o.insert("long".into(), json!(true));
        o.insert("words".into(), Value::Array(parts.iter().flat_map(|x| x["words"].as_array().cloned().unwrap_or_default()).collect()));
        o.insert("clauses".into(), Value::Array(parts.clone()));
        o.insert("ipa".into(), json!(ipas.join(" \u{2016} ")));
        o.insert("readerIpa".into(), json!(reader_safe(&ipas.join(", "))));
        o.insert("spelling".into(), json!(capitalise_first(&joined) + "."));
        o.insert("missing".into(), Value::Array(parts.iter().flat_map(|x| x["missing"].as_array().cloned().unwrap_or_default()).collect()));
        return Value::Object(o);
    }
    let order_key = order.filter(|o| !o.is_empty()).map(|o| o.to_string())
        .or_else(|| st.syntax.map(|s| s.order.clone()).filter(|o| !o.is_empty())).unwrap_or_else(|| "SVO".into());
    let roles = order_roles(&order_key).unwrap_or_else(|| order_roles("SVO").unwrap());
    let lookup = |gloss: &str| -> Option<&Entry> {
        let es = st.entries;
        es.iter().find(|e| e.gloss == gloss && e.core && !e.retired() && !truthy(e.get("paradigm")))
            .or_else(|| es.iter().find(|e| e.gloss == gloss && !e.retired() && !truthy(e.get("paradigm"))))
            .or_else(|| es.iter().find(|e| e.gloss == gloss && !truthy(e.get("paradigm"))))
    };
    let words_in: Vec<Value> = g(sentence, "words").and_then(|w| w.as_array()).cloned().unwrap_or_default();
    let built: Vec<Map<String, Value>> = words_in.iter().map(|w| {
        let mut o = w.as_object().cloned().unwrap_or_default();
        let gloss = gs(w, "gloss").map(|s| s.to_string()).unwrap_or_else(|| crate::js::JsStr::js_str(&w.get("gloss").cloned().unwrap_or(Value::Null)));
        let Some(entry) = lookup(&gloss) else { o.insert("missing".into(), json!(true)); return o };
        let cell = w.get("cell").filter(|c| truthy(Some(c))).map(|c| crate::js::JsStr::js_str(c));
        let form = inflect(Some(entry), cell.as_deref(), st).unwrap_or_default();
        o.insert("entryId".into(), json!(entry.id));
        o.insert("form".into(), json!(form));
        o.insert("ipa".into(), json!(word_to_ipa(&form)));
        o.insert("spelling".into(), json!(st.romanisation.spell(&form)));
        o.insert("replaced".into(), json!(truthy(entry.get("replaced"))));
        o.insert("inflected".into(), json!(cell.is_some() && word_to_ipa(&form) != entry.ipa));
        o
    }).collect();
    let adj_after = order_of(syntax.or(st.syntax), "adjective").as_deref() == Some("NAdj");
    let role = |i: usize| built[i].get("role").and_then(|r| r.as_str());
    let mut positioned: Vec<usize> = vec![];
    for r in roles {
        for i in 0..built.len() {
            if role(i) != Some(r) { continue; }
            let before = if i > 0 { Some(i - 1) } else { None };
            if let Some(b) = before {
                let modifier_first = role(b) == Some("modifier") && !adj_after;
                if (modifier_first || role(b) == Some("particle")) && !positioned.contains(&b) { positioned.push(b); }
            }
            positioned.push(i);
            if let Some(b) = before {
                if role(b) == Some("modifier") && adj_after && !positioned.contains(&b) { positioned.push(b); }
            }
            if i + 1 < built.len() && role(i + 1) == Some("particle") && !positioned.contains(&(i + 1)) { positioned.push(i + 1); }
        }
    }
    for i in 0..built.len() { if !positioned.contains(&i) { positioned.push(i); } }
    let missing = |i: &usize| truthy(built[*i].get("missing"));
    let words: Vec<&Map<String, Value>> = positioned.iter().filter(|i| !missing(i)).map(|i| &built[*i]).collect();
    let ipa = words.iter().map(|w| gs_m(w, "ipa")).collect::<Vec<_>>().join(" ");
    let spelling = words.iter().map(|w| gs_m(w, "spelling")).collect::<Vec<_>>().join(" ");
    let mut o = Map::new();
    set(&mut o, "id", g(sentence, "id"));
    set(&mut o, "english", g(sentence, "english"));
    set(&mut o, "note", g(sentence, "note"));
    o.insert("words".into(), json!(words));
    o.insert("ipa".into(), json!(ipa));
    o.insert("readerIpa".into(), json!(reader_safe(&ipa)));
    o.insert("spelling".into(), json!(capitalise_first(&spelling) + "."));
    o.insert("missing".into(), Value::Array(positioned.iter().filter(|i| missing(i)).map(|i| built[*i].get("gloss").cloned().unwrap_or(Value::Null)).collect()));
    Value::Object(o)
}
fn gs_m(m: &Map<String, Value>, k: &str) -> String { m.get(k).map_or("undefined".into(), crate::js::JsStr::js_str) }

/// `renderAll(state, opts)`: every sentence for one language.
pub fn render_all(st: &SState, order: Option<&str>, syntax: Option<&Syntax>) -> Vec<Value> {
    sentences().as_array().unwrap().iter().map(|s| render_sentence(st, s, order, syntax)).collect()
}

/// READER_MAP: what an online IPA reader cannot say, as the nearest thing it can.
fn reader_map(c: char) -> Option<&'static str> {
    Some(match c {
        '\u{0261}' => "g", '\u{0262}' => "g", 'q' => "k", 'c' => "k", '\u{025F}' => "g", '\u{0294}' => "",
        '\u{0255}' => "\u{0283}", '\u{0291}' => "\u{0292}", '\u{0282}' => "\u{0283}", '\u{0290}' => "\u{0292}", '\u{00E7}' => "h", '\u{029D}' => "j",
        '\u{03B2}' => "v", '\u{0278}' => "f", '\u{028B}' => "v", '\u{0271}' => "m",
        'x' => "h", '\u{0263}' => "g", '\u{03C7}' => "h", '\u{0281}' => "r", '\u{0127}' => "h", '\u{0295}' => "", '\u{0266}' => "h",
        '\u{0288}' => "t", '\u{0256}' => "d", '\u{0273}' => "n", '\u{027D}' => "r", '\u{027B}' => "r", '\u{026D}' => "l",
        '\u{0272}' => "nj", '\u{0274}' => "\u{014B}", '\u{028E}' => "l", '\u{029F}' => "l", '\u{026C}' => "l", '\u{026E}' => "l",
        '\u{027E}' => "r", '\u{0280}' => "r", '\u{0299}' => "b", '\u{0270}' => "w", '\u{0265}' => "w",
        '\u{0253}' => "b", '\u{0257}' => "d", '\u{1D91}' => "d", '\u{0284}' => "g", '\u{0260}' => "g", '\u{029B}' => "g",
        'y' => "i", '\u{00F8}' => "e", '\u{0153}' => "\u{025B}", '\u{0276}' => "\u{00E6}",
        '\u{0268}' => "\u{026A}", '\u{0289}' => "u", '\u{026F}' => "u", '\u{0258}' => "\u{0259}", '\u{0275}' => "\u{0259}",
        '\u{0264}' => "\u{028C}", '\u{025C}' => "\u{028C}", '\u{025E}' => "\u{028C}", '\u{0250}' => "\u{028C}", '\u{00E4}' => "\u{0251}", '\u{0252}' => "\u{0254}",
        'a' => "\u{0251}",
        _ => return None,
    })
}

/// READER_MAP as the JS lists it, for the parity harness.
pub const READER_KEYS: &str = "\u{0261}\u{0262}qc\u{025F}\u{0294}\u{0255}\u{0291}\u{0282}\u{0290}\u{00E7}\u{029D}\u{03B2}\u{0278}\u{028B}\u{0271}x\u{0263}\u{03C7}\u{0281}\u{0127}\u{0295}\u{0266}\u{0288}\u{0256}\u{0273}\u{027D}\u{027B}\u{026D}\u{0272}\u{0274}\u{028E}\u{029F}\u{026C}\u{026E}\u{027E}\u{0280}\u{0299}\u{0270}\u{0265}\u{0253}\u{0257}\u{1D91}\u{0284}\u{0260}\u{029B}y\u{00F8}\u{0153}\u{0276}\u{0268}\u{0289}\u{026F}\u{0258}\u{0275}\u{0264}\u{025C}\u{025E}\u{0250}\u{00E4}\u{0252}a";

/// `readerSafe(ipa)`: IPA an online reader can pronounce.
pub fn reader_safe(ipa: &str) -> String {
    let stripped: String = ipa.chars().filter(|c| {
        !matches!(*c, '\u{0361}' | '\u{02E5}'..='\u{02E9}' | '\u{02B0}' | '\u{02BC}' | '\u{02B2}' | '\u{02B7}'
            | '\u{0303}' | '\u{031E}' | '\u{031D}' | '\u{032C}' | '\u{0325}' | '\u{0339}' | '\u{031F}' | '\u{0330}' | '\u{032A}')
    }).collect();
    let mut out = String::new();
    for ch in stripped.chars() { match reader_map(ch) { Some(r) => out += r, None => out.push(ch) } }
    // .replace(/\s+/g, ' ').trim()
    let mut collapsed = String::new();
    let mut in_ws = false;
    for ch in out.chars() {
        if js::is_js_space(ch) { if !in_ws { collapsed.push(' '); } in_ws = true; } else { collapsed.push(ch); in_ws = false; }
    }
    js::trim(&collapsed).to_string()
}

/// READER_ALPHABET: every character `readerSafe` may emit.
pub const READER_ALPHABET: &str = "pbtdkgfv\u{03B8}\u{00F0}sz\u{0283}\u{0292}hmn\u{014B}lr\u{0279}wjie\u{025B}\u{00E6}\u{0251}\u{0254}ou\u{028A}\u{028C}\u{0259}\u{026A} ,.\u{02C8}\u{02CC}\u{02D0}";

/// `describeLanguage(state)`: how a language sounds, in prose. `survival` is `state.erosion?.survival` (None for
/// null or absent).
pub fn describe_language(inv: &Inventory, pt: &PtView, entries: &[Entry], survival: Option<f64>) -> String {
    let mut bits: Vec<String> = vec![];
    let qualities: crate::fx::IndexSet<String> = inv.vowels.iter()
        .map(|v| v.ipa.chars().filter(|c| !matches!(c, '\u{02D0}' | '\u{02E9}' | '\u{02E8}' | '\u{02E7}' | '\u{02E6}' | '\u{02E5}' | '\u{0303}')).collect()).collect();
    bits.push(format!("{} consonants and {} vowel qualities", inv.consonants.len(), qualities.len()));
    let tone = |v: &Ph| v.vow().and_then(|f| f.tone).filter(|t| *t != 0.0 && !t.is_nan());
    if inv.vowels.iter().any(|v| tone(v).is_some()) {
        let levels: crate::fx::IndexSet<u64> = inv.vowels.iter().filter_map(|v| tone(v)).map(|t| t.to_bits()).collect();
        bits.push(if levels.len() == 1 { "a marginal pitch contrast".to_string() } else { format!("{} tones", levels.len()) });
    }
    let (mut open, mut total, mut clustered, mut syl, mut words) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for e in entries.iter().take(400) {
        if truthy(e.get("paradigm")) { continue; }
        words += 1.0;
        let ss = syllabify(&e.form, pt);
        syl += ss.len() as f64;
        for s in &ss {
            total += 1.0;
            if s.coda.is_empty() { open += 1.0; }
            if s.appendix.as_ref().map_or(0, |a| a.len()) + s.onset.len() > 1 { clustered += 1.0; }
        }
    }
    let open_pct = if total != 0.0 { open / total } else { 0.0 };
    let cluster_pct = if total != 0.0 { clustered / total } else { 0.0 };
    let per_word = if words != 0.0 { syl / words } else { 0.0 };
    bits.push((if open_pct > 0.8 { "mostly open syllables" } else if open_pct > 0.55 { "a mix of open and closed syllables" } else { "mostly closed syllables" }).into());
    if cluster_pct > 0.15 { bits.push("frequent consonant clusters".into()); } else if cluster_pct < 0.04 { bits.push("almost no consonant clusters".into()); }
    bits.push((if per_word < 1.6 { "short words, often one syllable" } else if per_word < 2.2 { "words of one or two syllables" } else { "longer words of two or three syllables" }).into());
    if inv.vowels.iter().any(|v| v.vow().is_some_and(|f| f.nasal)) { bits.push("nasal vowels".into()); }
    if inv.vowels.iter().any(|v| v.vow().is_some_and(|f| f.long)) { bits.push("a length contrast".into()); }
    if inv.consonants.iter().any(|c| c.cons().is_some_and(|f| f.aspirated)) { bits.push("aspirated stops".into()); }
    if let Some(s) = survival {
        bits.push((if s > 0.8 { "and a fully intact case system" } else if s > 0.5 { "and a partly collapsed case system" } else { "and heavily eroded inflection" }).into());
    }
    // .replace(/,([^,]*)$/, ',$1') changes nothing
    bits.join(", ")
}
