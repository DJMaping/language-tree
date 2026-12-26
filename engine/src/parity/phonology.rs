//! Parity for js/engine/phonology/{phonotactics,profile,inventory,romanise,tidy}.js and js/engine/speech/{stress,
//! synth}.js, and the Unicode they use (scripts/engine-parity/export-phonology.mjs writes one file per module).
use crate::js::{self, JsStr};
use crate::phonology::inventory::{self as inv, GeneratedInventory, InvOpts};
use crate::phonology::phonotactics::{self as pt, PtOpts, PtView, Syll};
use crate::phonology::profile::{self as pr, Profile, ProfileOpts};
use crate::phonology::romanise::{self as rom, DepthEntry, Romanisation};
use crate::phonology::tidy;
use crate::rng::derive;
use crate::speech::{stress, synth};
use crate::types::{truthy, Entry, Ph, Phonotactics, Phoneme};
use crate::fx::IndexMap;
use serde_json::{json, Value};
use std::sync::Arc;

fn to<T: serde::Serialize>(x: &T) -> Value { serde_json::to_value(x).expect("serialize") }
fn ph(v: &Value) -> Phoneme { serde_json::from_value(v.clone()).unwrap_or_else(|e| panic!("phoneme {}: {}", e, v)) }
fn word(v: &Value) -> Vec<Ph> { v.as_array().map(|a| a.iter().map(|p| Arc::new(ph(p))).collect()).unwrap_or_default() }
fn phs(v: &Value) -> Vec<Phoneme> { v.as_array().map(|a| a.iter().map(ph).collect()).unwrap_or_default() }
fn pt_of(v: Option<&Value>) -> Option<PtView> { v.filter(|x| !x.is_null()).map(PtView::from_value) }
fn num(v: Option<&Value>) -> Option<f64> { v.and_then(|x| x.as_f64()) }
fn s_of(v: Option<&Value>) -> Option<String> { v.and_then(|x| x.as_str()).map(|s| s.to_string()) }
fn entries_map(v: &Value) -> IndexMap<String, String> {
    v.as_array().map(|a| a.iter().filter_map(|p| Some((p[0].as_str()?.to_string(), p[1].as_str()?.to_string()))).collect()).unwrap_or_default()
}
fn sylls(v: &Value) -> Vec<Syll> { serde_json::from_value(v.clone()).expect("sylls") }

// ---------------------------------------------------------------------------------------------------------------

pub fn phonotactics(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "STRESS_RULES" => pt::stress_rules_value(),
        "DEFAULT_PT" => {
            let v = PtView::default_pt_value();
            assert_eq!(PtView::from_value(&v), PtView::default_pt(), "DEFAULT_PT as a view");
            v
        }
        "syllabify" => {
            let p = pt_of(a.get(1)).unwrap_or_else(PtView::default_pt);
            to(&pt::syllabify(&word(&a[0]), &p))
        }
        "shapeOf" => json!(pt::shape_of(&serde_json::from_value::<Syll>(a[0].clone()).expect("syll"))),
        "weightOf" => json!(pt::weight_of(&serde_json::from_value::<Syll>(a[0].clone()).expect("syll"))),
        "isHeavy" => json!(pt::is_heavy(&serde_json::from_value::<Syll>(a[0].clone()).expect("syll"))),
        "flatten" => to(&pt::flatten(&sylls(&a[0]))),
        "assignStress" => {
            let mut s = sylls(&a[0]);
            pt::assign_stress(&mut s, a.get(1).and_then(|r| r.as_str()).unwrap_or("penultimate"));
            to(&s)
        }
        "markStress" => {
            let force = a.get(2).map_or(false, |o| truthy(o.get("force")));
            to(&pt::mark_stress(&word(&a[0]), &pt_of(a.get(1)).expect("pt"), force))
        }
        "repairHiatus" => to(&pt::repair_hiatus(&word(&a[0]), pt_of(a.get(1)).as_ref())),
        "repairClusters" => to(&pt::repair_clusters(&word(&a[0]), pt_of(a.get(1)).as_ref())),
        "repairCodas" => to(&pt::repair_codas(&word(&a[0]), pt_of(a.get(1)).as_ref())),
        "absorbGlides" => to(&pt::absorb_glides(&word(&a[0]))),
        "isLegalOnset" => json!(pt::is_legal_onset(&word(&a[0]), &pt_of(a.get(1)).expect("pt"))),
        "isLegalCoda" => json!(pt::is_legal_coda(&word(&a[0]), &pt_of(a.get(1)).expect("pt"))),
        "buildPhonotactics" => {
            let profile: Profile = serde_json::from_value(a[0].clone()).expect("profile");
            let label = a[1]["seedLabel"].as_str().expect("seedLabel");
            let rng = derive(&[label]);
            let o = a.get(2).cloned().unwrap_or(json!({}));
            let opts = PtOpts {
                segment_map: o.get("segmentMap").map(entries_map),
                cluster_cutoff: num(o.get("clusterCutoff")),
                coda_cutoff: num(o.get("codaCutoff")),
                diphthong_cutoff: num(o.get("diphthongCutoff")),
                inventory_consonants: o.get("inventory").filter(|i| truthy(Some(i))).map(|i| i["consonants"].as_array().unwrap().iter().map(|c| c["ipa"].as_str().unwrap().to_string()).collect()),
                stress: s_of(o.get("stress")).filter(|s| !s.is_empty()),
                vowel_length: truthy(o.get("vowelLength")),
            };
            to(&pt::build_phonotactics(&profile, &rng, &opts))
        }
        "formatPhonotactics" => json!(pt::format_phonotactics(&serde_json::from_value::<Phonotactics>(a[0].clone()).expect("phonotactics"))),
        _ => panic!("phonotactics has no {}", f),
    })
}

// ---------------------------------------------------------------------------------------------------------------

pub fn profile(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "QUALIFIERS" => json!(pr::QUALIFIERS),
        "GLOSSONYM_SUFFIXES" => json!(pr::GLOSSONYM_SUFFIXES),
        "READINGS" => json!({"generic": pr::READING_GENERIC, "pinyin": pr::READING_PINYIN}),
        "stemsOf" => json!(pr::stems_of(&a[0].js_str())),
        "detectReading" => {
            let stems: Vec<String> = a[0].as_array().unwrap().iter().map(|s| s.js_str()).collect();
            to(&pr::detect_reading(&stems))
        }
        "readStem" => {
            let (p, u) = pr::read_stem(a[0].as_str().unwrap(), a.get(1).and_then(|r| r.as_str()).unwrap_or("generic"));
            json!({"phonemes": to(&p), "unknown": u})
        }
        "mineProfile" => {
            let names: Vec<String> = a[0].as_array().unwrap().iter().map(|s| s.js_str()).collect();
            let o = a.get(1).cloned().unwrap_or(json!({}));
            let opts = ProfileOpts { reading: s_of(o.get("reading")).filter(|s| !s.is_empty()), diphthong_cutoff: num(o.get("diphthongCutoff")) };
            to(&pr::mine_profile(&names, &opts))
        }
        "formatProfile" => {
            let p: Profile = serde_json::from_value(a[0].clone()).expect("profile");
            let limit = a.get(1).and_then(|o| num(o.get("limit"))).unwrap_or(24.0);
            json!(pr::format_profile(&p, limit as usize))
        }
        _ => panic!("profile has no {}", f),
    })
}

// ---------------------------------------------------------------------------------------------------------------

pub fn inventory(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "SIZE_BANDS" => Value::Object(inv::SIZE_BANDS.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()),
        "CANONICAL_VOWELS" => Value::Object(inv::CANONICAL_VOWELS.iter().map(|(n, s)| (n.to_string(), json!(s.iter().map(|(i, h, b, r)| json!([i, h, b, r])).collect::<Vec<_>>()))).collect()),
        "CONSONANT_PRIOR" => json!(inv::CONSONANT_PRIOR.iter().map(|(i, p)| json!([i, p])).collect::<Vec<_>>()),
        "estimateUnseen" => to(&inv::estimate_unseen(&a[0].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>())),
        "reconstructVoicingBehindAspiration" => {
            let (p, n) = inv::reconstruct_voicing_behind_aspiration(&phs(&a[0]));
            json!({"phonemes": to(&p), "notes": n})
        }
        "enforceUniversals" => {
            let (c, l) = inv::enforce_universals(&phs(&a[0]));
            json!({"consonants": to(&c), "log": l})
        }
        "sortConsonants" => to(&inv::sort_consonants(&phs(&a[0]))),
        "buildVowels" => {
            let o = a.get(1).cloned().unwrap_or(json!({}));
            to(&inv::build_vowels(a[0].as_f64().unwrap_or(f64::NAN), truthy(o.get("length")), truthy(o.get("nasal"))))
        }
        "generateInventory" => {
            let profile: Profile = serde_json::from_value(a[0].clone()).expect("profile");
            let mut rng = derive(&[a[1]["seedLabel"].as_str().expect("seedLabel")]);
            let o = a.get(2).cloned().unwrap_or(json!({}));
            for k in ["marginalCutoff", "vowelCount", "laryngeal"] { assert!(!o.get(k).map_or(false, |v| v.is_null()), "{} null: not modelled", k); }
            let opts = InvOpts {
                laryngeal: s_of(o.get("laryngeal")),
                marginal_cutoff: num(o.get("marginalCutoff")),
                vowel_count: num(o.get("vowelCount")),
                vowel_length: truthy(o.get("vowelLength")),
                withhold: o.get("withhold").and_then(|w| w.as_array()).map(|w| w.iter().map(|x| x.js_str()).collect()).unwrap_or_default(),
                derive_from: o.get("deriveFrom").and_then(|d| d.as_object()).map(|d| d.iter().map(|(k, v)| (k.clone(), v.js_str())).collect()).unwrap_or_default(),
                consonant_target: num(o.get("consonantTarget")),
            };
            to(&inv::generate_inventory(&profile, &mut rng, &opts))
        }
        "formatInventory" => json!(inv::format_inventory(&serde_json::from_value::<GeneratedInventory>(a[0].clone()).expect("inventory"))),
        _ => panic!("inventory has no {}", f),
    })
}

// ---------------------------------------------------------------------------------------------------------------

fn rom_of(v: &Value) -> Romanisation { Romanisation::from_value(v).expect("romanisation") }

pub fn romanise(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "PREFERENCES" => Value::Object(rom::PREFERENCES.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()),
        "SOFT_LETTER" => Value::Object(rom::SOFT_LETTER.iter().map(|(k, v)| (k.to_string(), json!(v))).collect()),
        "SUPRASEGMENTAL_MARKS" => json!(rom::SUPRASEGMENTAL_SOURCE),
        "TONE_MARKS_ORTHO" => json!(rom::TONE_MARKS_ORTHO),
        "buildRomanisation" => {
            let name = a.get(1).and_then(|o| s_of(o.get("name")));
            to(&rom::build_romanisation(&word(&a[0]["consonants"]), &word(&a[0]["vowels"]), name.as_deref()))
        }
        "spell" => json!(rom_of(&a[0]).spell(&word(&a[1]))),
        "formatRomanisation" => json!(rom::format_romanisation(&rom_of(&a[0]), &word(&a[1]["consonants"]), &word(&a[1]["vowels"]))),
        "freezeSpellings" => {
            let es: Vec<(String, Vec<Ph>)> = a[0].as_array().unwrap().iter().map(|e| (e["id"].as_str().unwrap().to_string(), word(&e["form"]))).collect();
            let m = rom::freeze_spellings(es.iter().map(|(i, f)| (i.as_str(), f.as_slice())), &rom_of(&a[1]));
            json!(m.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>())
        }
        "spellEntry" => {
            let st = &a[0];
            let sp = st.get("spellings").filter(|s| !s.is_null()).map(entries_map);
            json!(rom::spell_entry(sp.as_ref(), &rom_of(&st["romanisation"]), a[1]["id"].as_str().unwrap(), &word(&a[1]["form"])))
        }
        "orthographicDepth" => {
            let st = &a[0];
            let examples = a.get(1).and_then(|o| num(o.get("examples"))).unwrap_or(8.0);
            let r = st.get("romanisation").filter(|v| v.is_object()).map(rom_of);
            let p = st.get("phonemicRomanisation").filter(|v| v.is_object()).map(rom_of);
            let sp = st.get("spellings").filter(|s| !s.is_null()).map(entries_map);
            let es: Vec<DepthEntry> = st["entries"].as_array().unwrap().iter().map(|e| DepthEntry {
                id: e["id"].as_str().unwrap().into(), form: word(&e["form"]), ipa: s_of(e.get("ipa")), gloss: s_of(e.get("gloss")),
                retired: truthy(e.get("retired")), paradigm: truthy(e.get("paradigm")),
            }).collect();
            match rom::orthographic_depth(r.as_ref(), p.as_ref(), sp.as_ref(), &es, num(st.get("orthographyFrozenAt")), examples as usize) {
                Some(d) => to(&d),
                None => Value::Null,
            }
        }
        _ => panic!("romanise has no {}", f),
    })
}

// ---------------------------------------------------------------------------------------------------------------

/// The entries, their key orders, and which had no `syllables` (Lastnu's are built, not derived, and carry none; Entry requires it, so a
/// 0 stands in and is taken out again on the way back; tidy never reads or writes it).
/// Lastnu's entries also list their keys in another order than a derived language's, and Entry writes one order; the
/// harness puts each changed entry's keys back in its input's order (tidy writes `{ ...e, form, ipa }`, which keeps it).
fn entries(v: &Value) -> (Vec<Entry>, Vec<(Vec<String>, bool)>) {
    v.as_array().unwrap().iter().map(|e| {
        let keys: Vec<String> = e.as_object().unwrap().keys().cloned().collect();
        let mut e = e.clone();
        let missing = e.get("syllables").is_none();
        if missing { e["syllables"] = json!(0); }
        (serde_json::from_value(e.clone()).unwrap_or_else(|x| panic!("entry {}: {}", x, js::stringify(&e).chars().take(200).collect::<String>())), (keys, missing))
    }).unzip()
}
fn entry_out(e: &Entry, (keys, missing): &(Vec<String>, bool)) -> Value {
    let mut v = to(e);
    let o = v.as_object_mut().unwrap();
    if *missing { o.shift_remove("syllables"); }
    let mut out = serde_json::Map::new();
    for k in keys { if let Some(x) = o.shift_remove(k) { out.insert(k.clone(), x); } }
    for (k, x) in std::mem::take(o) { out.insert(k, x); }
    Value::Object(out)
}
fn summary(es: &[Entry], changed: &[bool], info: &[(Vec<String>, bool)]) -> (Vec<usize>, Vec<Value>) {
    let idx: Vec<usize> = (0..es.len()).filter(|&i| changed[i]).collect();
    let vals = idx.iter().map(|&i| entry_out(&es[i], &info[i])).collect();
    (idx, vals)
}

pub fn tidy(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "tidyLexicon" => {
            let (es, miss) = entries(&a[0]);
            let r = tidy::tidy_lexicon(&es);
            let (c, e) = summary(&r.entries, &r.changed, &miss);
            json!({"changed": c, "entries": e, "merges": r.merges})
        }
        "reduceFrequent" => {
            let o = a.get(1).cloned().unwrap_or(json!({}));
            let (es, miss) = entries(&a[0]);
            let r = tidy::reduce_frequent(&es, num(o.get("rankCutoff")).unwrap_or(300.0), num(o.get("maxSteps")).unwrap_or(2.0));
            let (c, e) = summary(&r.entries, &r.changed, &miss);
            json!({"changed": c, "entries": e, "reduced": r.reduced})
        }
        "planPruning" => {
            let (es, _) = entries(&a[0]);
            let refs: Vec<&Entry> = es.iter().collect();
            json!(tidy::plan_pruning(&refs).iter().map(|(k, v)| json!([k, to(v)])).collect::<Vec<_>>())
        }
        "capGeminates" => to(&tidy::cap_geminates(&word(&a[0]))),
        _ => panic!("tidy has no {}", f),
    })
}

// ---------------------------------------------------------------------------------------------------------------

pub fn stress(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "withStress" => {
            let st = &a[0];
            let text = a[1].as_str().unwrap();
            if st.is_null() { return Ok(json!(text)); }
            let p = pt_of(st.get("phonotactics"));
            json!(stress::with_stress(st.get("langId").and_then(|x| x.as_str()), p.as_ref(), text))
        }
        _ => panic!("stress has no {}", f),
    })
}

// ---------------------------------------------------------------------------------------------------------------

fn b64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

fn speak_args(a: &[Value]) -> Vec<f32> {
    let o = a.get(1).cloned().unwrap_or(json!({}));
    synth::speak(a[0].as_str().unwrap(), num(o.get("pitch")).unwrap_or(120.0), num(o.get("rate")).unwrap_or(1.0), num(o.get("scale")).unwrap_or(1.0))
}

pub fn synth(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "PLACE" => Value::Object(synth::PLACE.iter().map(|(k, l, n)| (k.to_string(), json!({"locus": l, "noise": n}))).collect()),
        "RATE" => json!(synth::RATE),
        "vowelFormants" => {
            let o = &a[0];
            to(&synth::vowel_formants(num(o.get("height")), num(o.get("back")), truthy(o.get("round"))))
        }
        "speak" => {
            let s = speak_args(a);
            let bytes: Vec<u8> = s.iter().flat_map(|x| x.to_le_bytes()).collect();
            json!({"n": s.len(), "b64": b64(&bytes)})
        }
        "speakSamples" => json!(speak_args(a).iter().map(|x| *x as f64).collect::<Vec<_>>()),
        "wav" => json!(b64(&synth::wav(&speak_args(a)))),
        _ => panic!("synth has no {}", f),
    })
}

// ---------------------------------------------------------------------------------------------------------------

pub fn unicode(f: &str, a: &[Value]) -> Result<Value, String> {
    use crate::unicode::*;
    let norm = |s: &str, form: &str| match form { "NFD" => nfd(s), "NFC" => nfc(s), _ => panic!("form {}", form) };
    Ok(match f {
        "ranges" => {
            let test: fn(char) -> bool = if a[0] == "L" { is_letter } else { is_mark };
            let mut r: Vec<[u32; 2]> = vec![];
            let mut start: Option<u32> = None;
            for cp in 0..=0x110000u32 {
                let yes = char::from_u32(cp).map_or(false, test);
                if yes && start.is_none() { start = Some(cp); }
                if !yes { if let Some(s) = start.take() { r.push([s, cp - 1]); } }
            }
            json!(r)
        }
        "table" => {
            let form = a[0].as_str().unwrap();
            let mut out = vec![];
            for cp in 0..0x110000u32 {
                let Some(c) = char::from_u32(cp) else { continue };
                let s = c.to_string();
                let n = norm(&s, form);
                if n != s { out.push(json!([cp, n])); }
            }
            json!(out)
        }
        "normalize" => json!(norm(a[0].as_str().unwrap(), a[1].as_str().unwrap())),
        _ => panic!("unicode has no {}", f),
    })
}
