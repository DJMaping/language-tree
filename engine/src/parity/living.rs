//! Parity for lexicon/academy.js, lexicon/court.js, calendar.js oldMonths, text/land-sayings.js and text/lessons.js
//! (scripts/engine-parity/export-living.mjs). A `$state` case writes a language once and is kept here by id, with the
//! translator's answers for the sentences these ask of it.
use super::pack::unpack;
use crate::lexicon::academy::{one_word_for, rulings, Verdict};
use crate::lexicon::calendar::{old_months, StateView};
use crate::lexicon::court::{court_speech, Spoken};
use crate::phonology::phonotactics::PtView;
use crate::phonology::romanise::Romanisation;
use crate::text::{land_sayings::land_sayings, lessons::{lessons, Grammar}};
use crate::types::{Entry, History, Ph};
use crate::fx::IndexMap;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;

struct Held { v: Value, entries: Vec<Entry>, rom: Romanisation, spellings: Option<IndexMap<String, String>>, histories: HashMap<String, History>, consonants: Vec<Ph>, vowels: Vec<Ph> }
thread_local! { static HELD: RefCell<HashMap<String, Held>> = RefCell::new(HashMap::new()); }

fn read<T: serde::de::DeserializeOwned>(v: &Value) -> T { serde_json::from_value(v.clone()).expect("a state's part") }

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    let id = a[0].as_str().unwrap_or("").to_string();
    if f == "$state" {
        let s = &a[1];
        let h = Held {
            entries: unpack(&s["entries"]), rom: Romanisation::from_value(&s["romanisation"]).expect("romanisation"),
            spellings: s["spellings"].as_array().map(|x| x.iter().map(read::<(String, String)>).collect()),
            histories: s["histories"].as_array().unwrap().iter().map(read::<(String, History)>).collect(),
            consonants: read(&s["consonants"]), vowels: read(&s["vowels"]), v: s.clone(),
        };
        HELD.with(|m| m.borrow_mut().insert(id, h));
        return Ok(Value::Null);
    }
    HELD.with(|m| {
        let m = m.borrow();
        let h = m.get(&id).unwrap_or_else(|| panic!("no $state {id}"));
        let pt = PtView::from_value(&h.v["phonotactics"]);
        let st = Spoken { entries: &h.entries, romanisation: &h.rom, spellings: h.spellings.as_ref(), histories: &h.histories, syntax: &h.v["syntax"] };
        let say = |en: &str| { let r = h.v["say"].get(en).unwrap_or_else(|| panic!("the JS never said {en:?}")); r.get("$throw").map_or_else(|| Ok(r.clone()), |t| Err(t.to_string())) };
        let text = |i: usize| a[i].as_str().unwrap();
        Ok(match f {
            "rulings" => Value::Array(rulings(&h.entries, &pt, a[1].as_f64().unwrap()).into_iter().map(|r| match r.verdict {
                Verdict::Own(e) => json!([r.foreign.id, r.year, "own", e.id]),
                Verdict::Coined { ipa, parts, analogue, .. } => json!([r.foreign.id, r.year, "coined", ipa, parts.map(|p| &p.id), analogue]),
                Verdict::Kept => json!([r.foreign.id, r.year, "kept"]),
            }).collect()),
            "oneWordFor" => one_word_for(&h.entries, &read::<Vec<String>>(&a[1]).iter().map(|s| s.as_str()).collect::<Vec<_>>())
                .map_or(Value::Null, |(ipa, es)| json!([ipa, es.iter().map(|e| &e.id).collect::<Vec<_>>()])),
            "courtSpeech" => court_speech(&st, text(1), text(2), a[3].as_f64().unwrap(), 300.0),
            "oldMonths" => {
                let set = |k: &str| h.v["syntax"][k].as_str().map(|s| s.to_string());
                old_months(&StateView { entries: &h.entries, pt, romanisation: h.rom.clone(), adjective: set("adjective"), genitive: set("genitive") }, &a[1], a[2].as_bool().unwrap())
            }
            "landSayings" => Value::Array(land_sayings(&say, text(1), Some(&a[2]), a[3].as_u64().unwrap() as usize)),
            "lessons" => Value::Array(lessons(&st, &Grammar { categories: &h.v["categories"], phonotactics: &h.v["phonotactics"], consonants: &h.consonants, vowels: &h.vowels }, &say, text(1))),
            _ => panic!("living has no {f}"),
        })
    })
}
