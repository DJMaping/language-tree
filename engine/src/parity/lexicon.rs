//! Parity for js/engine/lexicon/{roots,compounds,derivation,environment,calendar,people}.js and
//! js/engine/morphology/incorporation.js (scripts/engine-parity/export-lexicon.mjs).
//!
//! Each export's case 0 is `$phonemes`, the table every `{"$ph": i}` in the file refers to; calendar and people
//! write each language once (`$state`), kept here under its id. Outputs are packed against the same table before
//! they are compared. An rng is `{seedLabel}` (a fresh `derive(label)`), a stream function `{$stream: prefix}`
//! (`k => derive(prefix, k)`) or `{$shared: label}` (the main stream itself: lexicon/species.js).
use crate::js::{self, JsStr};
use crate::lexicon::calendar::{self as cal, CalendarCustoms, StateView};
use crate::lexicon::compounds as cmp;
use crate::lexicon::derivation as der;
use crate::lexicon::environment as env;
use crate::lexicon::people as peo;
use crate::lexicon::roots::{self, Concept, Lexicon, LexOpts, LexStats, Phonology, Pools, Weighted};
use crate::morphology::incorporation as inc;
use crate::phonology::phonotactics::PtView;
use crate::phonology::romanise::Romanisation;
use crate::rng::{derive, Rng};
use crate::types::{Entry, Inventory, Ph, Phoneme};
use crate::fx::IndexMap;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::sync::Arc;

thread_local! {
    static TABLE: RefCell<(Vec<Ph>, IndexMap<String, usize>)> = RefCell::new((vec![], IndexMap::default()));
    static STATES: RefCell<IndexMap<String, Value>> = RefCell::new(IndexMap::default());
}

fn set_table(list: &Value) {
    TABLE.with(|t| {
        let mut t = t.borrow_mut();
        t.0 = list.as_array().unwrap().iter().map(|p| Arc::new(serde_json::from_value::<Phoneme>(p.clone()).expect("phoneme"))).collect();
        t.1 = list.as_array().unwrap().iter().enumerate().map(|(i, p)| (js::stringify(p), i)).collect();
    });
}

/// Put the phonemes back.
fn unpack(v: &Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.iter().map(unpack).collect()),
        Value::Object(o) => {
            if o.len() == 1 { if let Some(i) = o.get("$ph").and_then(|i| i.as_u64()) { return TABLE.with(|t| serde_json::to_value(&*t.borrow().0[i as usize]).unwrap()); } }
            Value::Object(o.iter().map(|(k, v)| (k.clone(), unpack(v))).collect())
        }
        _ => v.clone(),
    }
}

fn is_ph(o: &serde_json::Map<String, Value>) -> bool {
    o.get("ipa").map_or(false, |x| x.is_string()) && matches!(o.get("type").and_then(|t| t.as_str()), Some("C") | Some("V")) && o.get("f").map_or(false, |f| f.is_object())
}

/// Phonemes as `{"$ph": i}` (one the table lacks stays whole, and shows as a difference).
fn pack(v: Value) -> Value {
    match v {
        Value::Array(a) => Value::Array(a.into_iter().map(pack).collect()),
        Value::Object(o) => {
            if is_ph(&o) {
                let k = js::stringify(&Value::Object(o.clone()));
                if let Some(i) = TABLE.with(|t| t.borrow().1.get(&k).copied()) { return json!({"$ph": i}); }
                return Value::Object(o);
            }
            Value::Object(o.into_iter().map(|(k, v)| (k, pack(v))).collect())
        }
        _ => v,
    }
}

fn word(v: &Value) -> Vec<Ph> { serde_json::from_value(v.clone()).expect("a word") }
fn entry(v: &Value) -> Entry {
    let mut v = v.clone();
    // Lastnu's entries carry no syllables (Entry requires it; nothing here reads it)
    if v.get("syllables").is_none() { v["syllables"] = json!(0); }
    serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("entry {}: {}", e, js::stringify(&v)))
}
fn entries(v: &Value) -> Vec<Entry> { v.as_array().expect("entries").iter().map(entry).collect() }
fn to<T: serde::Serialize>(x: &T) -> Value { serde_json::to_value(x).unwrap() }
fn rng_of(v: &Value) -> Rng { derive(&[v["seedLabel"].as_str().expect("seedLabel")]) }
fn opt_num(v: Option<&Value>) -> Option<f64> { v.filter(|x| !x.is_null()).and_then(|x| x.as_f64()) }
fn seg_map(v: Option<&Value>) -> IndexMap<String, String> {
    v.and_then(|m| m.as_array()).map(|a| a.iter().map(|p| (p[0].js_str(), p[1].as_str().map(|s| s.to_string()).unwrap_or_default())).collect()).unwrap_or_default()
}
fn inventory(v: &Value) -> Inventory { serde_json::from_value(v.clone()).expect("inventory") }
fn pools_of(v: &Value) -> Pools {
    let l = |k: &str| v[k].as_array().unwrap().iter().map(|x| Weighted { ph: Arc::new(serde_json::from_value(x["ph"].clone()).unwrap()), w: x["w"].as_f64().unwrap_or(f64::NAN) }).collect();
    Pools { onsets: l("onsets"), codas: l("codas"), vowels: l("vowels") }
}
/// A `{$stream: prefix}` as a stream function; None for no function or `{$shared}`.
fn stream_prefix(v: Option<&Value>) -> Option<String> { v.and_then(|s| s.get("$stream")).and_then(|p| p.as_str()).map(|p| p.to_string()) }

fn lexicon_value(l: &Lexicon) -> Value { json!({"roots": to(&l.roots), "stats": l.stats.to_value()}) }

pub fn eval(module: &str, f: &str, args: &[Value]) -> Result<Value, String> {
    if f == "$phonemes" { set_table(&args[0]); return Ok(Value::Null); }
    if f == "$state" { STATES.with(|s| s.borrow_mut().insert(args[0].as_str().unwrap().to_string(), unpack(&args[1]))); return Ok(Value::Null); }
    let a: Vec<Value> = args.iter().map(unpack).collect();
    let out = match module {
        "roots" => roots_case(f, &a),
        "compounds" => compounds_case(f, &a),
        "derivation" => derivation_case(f, &a),
        "environment" => environment_case(f, &a),
        "incorporation" => incorporation_case(f, &a),
        "calendar" => calendar_case(f, &a),
        "people" => people_case(f, &a),
        _ => panic!("lexicon parity has no module {}", module),
    }?;
    Ok(pack(out))
}

// ---------------------------------------------------------------------------------------------------------------

fn roots_case(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "SUPPLETION_CANDIDATES" => json!(roots::SUPPLETION_CANDIDATES),
        "classOf" => json!(roots::class_of(&word(&a[0]), a[1].as_str().unwrap_or(""))),
        "shapeStats" => roots::shape_stats(&a[0]).to_value(),
        "buildPools" => roots::build_pools(&inventory(&a[0]), &a[1], &seg_map(a.get(2))).to_value(),
        "makeRootForm" => {
            let ph = &a[0];
            let pools = roots::build_pools(&inventory(&ph["inventory"]), &ph["profile"], &seg_map(ph.get("segmentMap")));
            let stats = roots::shape_stats(&ph["profile"]);
            let mut rng = rng_of(&a[4]);
            to(&roots::make_root_form(&pools, &PtView::from_value(&a[1]), &stats, &mut rng, a[2].as_f64().unwrap(), crate::types::truthy(a.get(3))))
        }
        "generateLexicon" => {
            let concepts: Vec<Concept> = a[0].as_array().unwrap().iter().map(Concept::from_value).collect();
            let ph = &a[1];
            let inv = inventory(&ph["inventory"]);
            let pt = PtView::from_value(&ph["phonotactics"]);
            let sm = seg_map(ph.get("segmentMap"));
            let phon = Phonology { inventory: &inv, pt: &pt, profile: &ph["profile"], segment_map: &sm };
            let opts = a.get(3).cloned().unwrap_or(Value::Null);
            let prefix = stream_prefix(opts.get("streamFor"));
            let stream = |k: &str| derive(&[prefix.as_deref().unwrap(), k]);
            let lo = LexOpts { max_retries: opt_num(opts.get("maxRetries")), jitter_block: opt_num(opts.get("jitterBlock")),
                stream_for: if prefix.is_some() { Some(&stream) } else { None } };
            lexicon_value(&roots::generate_lexicon(&concepts, &phon, &mut rng_of(&a[2]), &lo))
        }
        "formatLexicon" => {
            let lex = Lexicon { roots: entries(&a[0]["roots"]), stats: LexStats::from_value(&a[0]["stats"]) };
            let rom = a[1].get("romanisation").map(|r| Romanisation::from_value(r).unwrap());
            json!(roots::format_lexicon(&lex, opt_num(a[1].get("limit")), rom.as_ref()))
        }
        _ => panic!("roots has no {}", f),
    })
}

fn compounds_case(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "WIDER_COMPOUNDS" => Value::Object(cmp::WIDER_COMPOUNDS.iter().map(|(g, r)| (g.to_string(), json!(r))).collect()),
        "compoundWider" => {
            let prefix = stream_prefix(a.get(3)).expect("a streamFor");
            to(&cmp::compound_wider(&entries(&a[0]), a[1].as_str().unwrap_or(""), &PtView::from_value(&a[2]), &|k: &str| derive(&[&prefix, k])))
        }
        "composeTens" => {
            let (vig, roots) = cmp::compose_tens(&entries(&a[0]), &PtView::from_value(&a[1]), &a[2].js_str());
            json!({"vigesimal": vig, "roots": to(&roots)})
        }
        _ => panic!("compounds has no {}", f),
    })
}

fn derivation_case(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "DERIVATIONS" => der::derivations_value(),
        "glosses" => Value::Array(a[0].as_array().unwrap().iter().map(|g| {
            let g = g.as_str().unwrap();
            Value::Array(der::DERIVATIONS.iter().map(|d| json!([d.gloss(g, "v"), d.gloss(g, "n"), d.gloss(g, "adj")])).collect())
        }).collect()),
        "generateAffixes" => {
            let pt = PtView::from_value(&a[0]["phonotactics"]);
            let share = a.get(3).and_then(|o| opt_num(o.get("suffixShare")));
            Value::Array(der::generate_affixes(&pt, &pools_of(&a[1]), &mut rng_of(&a[2]), share).iter().map(|x| x.to_value()).collect())
        }
        "deriveLexemes" => {
            let affixes: Vec<der::Affix> = a[1].as_array().unwrap().iter().map(der::Affix::from_value).collect();
            let pt = PtView::from_value(&a[2]["phonotactics"]);
            let opts = a.get(4).cloned().unwrap_or(Value::Null);
            let prefix = stream_prefix(opts.get("streamFor"));
            let stream = |k: &str| derive(&[prefix.as_deref().unwrap(), k]);
            let limit = opts.get("limit").filter(|x| !x.is_null()).map(|x| x.as_f64().unwrap_or(f64::NAN));
            to(&der::derive_lexemes(&entries(&a[0]), &affixes, &pt, &mut rng_of(&a[3]), limit, if prefix.is_some() { Some(&stream) } else { None }))
        }
        "formatAffixes" => json!(der::format_affixes(&a[0].as_array().unwrap().iter().map(der::Affix::from_value).collect::<Vec<_>>())),
        _ => panic!("derivation has no {}", f),
    })
}

fn environment_case(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "ENV_WORDS" => env::env_words_value(),
        "environmentConcepts" => Value::Array(env::environment_concepts(a.first()).iter().map(env::concept_value).collect()),
        "coinEnvironment" => {
            let st = &a[1];
            let inv = inventory(&st["inventory"]);
            let pt = PtView::from_value(&st["phonotactics"]);
            let sm = seg_map(st["inventory"].get("segmentMap"));
            let phon = Phonology { inventory: &inv, pt: &pt, profile: &st["profile"], segment_map: &sm };
            let prefix = stream_prefix(a.get(2)).expect("rngFor");
            to(&env::coin_environment(a.first(), &entries(&st["entries"]), &phon, &|k: &str| derive(&[&prefix, k]), &a[3]))
        }
        _ => panic!("environment has no {}", f),
    })
}

fn incorporation_case(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "INCORPORATIONS" => inc::incorporations_value(),
        "incorporate" => {
            // `{share}` from the options (null compares as 0)
            let share = a.get(3).and_then(|o| o.get("share")).map(|s| s.as_f64().unwrap_or(0.0));
            to(&inc::incorporate(&entries(&a[0]), &PtView::from_value(&a[1]["phonotactics"]), &mut rng_of(&a[2]), share))
        }
        _ => panic!("incorporation has no {}", f),
    })
}

// ---------------------------------------------------------------------------------------------------------------
// calendar and people: a state kept by `$state`, and a variant of it
// ---------------------------------------------------------------------------------------------------------------

struct Held { entries: Vec<Entry>, pt: PtView, rom: Romanisation, syntax: Value }

fn held(id: &str) -> Held {
    let st = STATES.with(|s| s.borrow().get(id).cloned()).expect("a $state");
    Held { entries: entries(&st["entries"]), pt: PtView::from_value(&st["phonotactics"]), rom: Romanisation::from_value(&st["romanisation"]).unwrap(), syntax: st.get("syntax").cloned().unwrap_or(Value::Null) }
}

/// The variant `{syntax: 'same' | 'none' | {...}, drop: [glosses]}` of a held state.
fn view<'a>(h: &Held, spec: &Value, kept: &'a [Entry]) -> StateView<'a> {
    let syntax = match spec.get("syntax") {
        Some(Value::String(s)) if s == "same" => h.syntax.clone(),
        Some(Value::String(s)) if s == "none" => Value::Null,
        Some(Value::Object(o)) => { let mut s = if h.syntax.is_object() { h.syntax.clone() } else { json!({}) }; for (k, v) in o { s[k] = v.clone(); } s }
        _ => h.syntax.clone(),
    };
    let field = |k: &str| syntax.get(k).and_then(|x| x.as_str()).map(|x| x.to_string());
    StateView { entries: kept, pt: h.pt.clone(), romanisation: h.rom.clone(), adjective: field("adjective"), genitive: field("genitive") }
}

fn kept(h: &Held, spec: &Value) -> Vec<Entry> {
    let drop: Vec<String> = spec.get("drop").and_then(|d| d.as_array()).map(|d| d.iter().map(|x| x.as_str().unwrap().to_string()).collect()).unwrap_or_default();
    h.entries.iter().filter(|e| !drop.contains(&e.gloss)).cloned().collect()
}

fn customs_of(v: &Value) -> CalendarCustoms { CalendarCustoms { weekdays: v["weekdays"].js_str(), date_order: v["dateOrder"].js_str() } }

fn calendar_case(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "MONTH_MEANINGS" => json!(cal::MONTH_MEANINGS),
        "ENGLISH_MONTHS" => json!(cal::ENGLISH_MONTHS),
        "calendarCustoms" => cal::calendar_customs(&a[0]).to_value(),
        "numberWords" => {
            let h = held(a[0].as_str().unwrap());
            let es = kept(&h, &json!({}));
            let st = view(&h, &json!({"syntax": "same"}), &es);
            Value::Array(a[1].as_array().unwrap().iter().map(|n| cal::number_words(&st, js::str_to_num(n.as_str().unwrap())).map_or(Value::Null, |x| x.to_value())).collect())
        }
        "calendar" => {
            let h = held(a[0].as_str().unwrap());
            let es = kept(&h, &a[1]);
            let st = view(&h, &a[1], &es);
            let customs: Vec<CalendarCustoms> = a[2].as_array().unwrap().iter().map(customs_of).collect();
            let dates = a[3].as_array().unwrap();
            let n = |v: &Value| v.as_f64().unwrap_or(f64::NAN);
            json!({
                "months": cal::month_names(&st).iter().map(|m| m.to_value()).collect::<Vec<_>>(),
                "weekdays": customs.iter().map(|c| Value::Array(cal::weekday_names(&st, c).iter().map(|d| d.to_value()).collect())).collect::<Vec<_>>(),
                "dates": customs.iter().zip(dates).map(|(c, d)| cal::date_words(&st, c, n(&d["day"]), n(&d["month"]), n(&d["year"])).map_or(Value::Null, |x| x.to_value())).collect::<Vec<_>>(),
            })
        }
        _ => panic!("calendar has no {}", f),
    })
}

fn people_case(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "SURNAMES_FROM" => json!(peo::SURNAMES_FROM),
        "cap" => Value::Array(a[0].as_array().unwrap().iter().map(|s| json!(peo::cap(s.as_str().unwrap()))).collect()),
        "namingCustoms" => peo::naming_customs(&a[0], &a[1], a[2].get("syntax").and_then(|s| s.get("genitive")).and_then(|g| g.as_str())).to_value(),
        "describeCustoms" => json!(peo::describe_customs(&peo::NamingCustoms::from_value(&a[0]))),
        "makePeople" => {
            let h = held(a[0].as_str().unwrap());
            let mut out = vec![];
            for r in a[1].as_array().unwrap() {
                let es = kept(&h, &r["spec"]);
                let st = view(&h, &r["spec"], &es);
                let o = &r["opts"];
                let opts = peo::PeopleOpts {
                    count: opt_num(o.get("count")), sex: o.get("sex").map(|s| s.js_str()), year: opt_num(o.get("year")), seed: o.get("seed").map(|s| s.js_str()),
                };
                out.push(match peo::make_people(&st, &peo::NamingCustoms::from_value(&r["customs"]), &opts) {
                    Ok(ps) => Value::Array(ps.iter().map(|p| p.to_value()).collect()),
                    Err(m) => return Err(m),
                });
            }
            Value::Array(out)
        }
        _ => panic!("people has no {}", f),
    })
}
