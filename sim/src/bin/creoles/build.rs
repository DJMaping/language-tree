//! `creoles build`: each proposal becomes a proposed creole language.
//!
//! Method (see the readme in each output for the sources):
//!  * Lexifier = the dominant parent. About 80-95% of the words come from it
//!    (Haitian is ~90% French by DeGraff's estimate; the share here falls with
//!    the substrate's weight in the proposal, domain by domain: local plants,
//!    foods and crafts survive, grammar words almost never).
//!  * Substrate = the local parent: some words, and the order of the noun
//!    phrase (Mufwene's founder principle: the grammar follows who was there).
//!  * Sounds simplified toward what both parents share: the shared segments
//!    stay, the rest of the inventory shrinks to the commonest unmarked ones,
//!    vowel length, nasality and tone go, clusters break by epenthesis, codas
//!    shrink to sonorants (McWhorter's prototype: no tone, little marking).
//!  * Inflection stripped; preverbal TMA particles grown from lexifier words
//!    ("finish" > completive, "go" > future, "stay" > progressive, "not" > negation);
//!    SVO (Bickerton's bioprogram; APiCS: about 61% of its 76 languages are
//!    exclusively SVO).
//!  * Every word keeps its derivation: which parent, which word, which steps.

use super::{f, read, s, write, OUT};
use anyhow::Result;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Clone, Debug)]
pub struct Cons { pub ipa: String, pub place: String, pub manner: String, pub voice: bool, pub marked: u32, pub lateral: bool }
#[derive(Clone, Debug)]
pub struct Vow { pub ipa: String, pub h: f64, pub b: f64, pub round: bool }

pub struct Parent {
    pub id: String, pub name: String,
    pub cons: Vec<Cons>, pub vows: Vec<Vow>,
    pub syntax: Value, pub grammar: Value,
    pub words: HashMap<String, Vec<Value>>, // gloss -> entries (best first)
    pub coda: Vec<String>,
}

fn load_parent(id: &str) -> Result<Parent> {
    let v = read(&format!("{OUT}/parents/{id}.json"))?;
    let cons = v["consonants"].as_array().unwrap().iter().map(|c| {
        let marked = ["aspirated", "glottalised", "palatalised", "labialised", "long"].iter().filter(|k| c[**k].as_bool() == Some(true)).count() as u32;
        Cons { ipa: s(c, "ipa").into(), place: s(c, "place").into(), manner: s(c, "manner").into(), voice: c["voice"].as_bool() == Some(true), marked, lateral: c["lateral"].as_bool() == Some(true) }
    }).collect();
    let vows = v["vowels"].as_array().unwrap().iter().map(|c| Vow { ipa: strip_v(s(c, "ipa")), h: f(c, "height"), b: f(c, "back"), round: c["round"].as_bool() == Some(true) }).collect();
    let mut words: HashMap<String, Vec<Value>> = HashMap::new();
    for e in v["entries"].as_array().unwrap() { words.entry(s(e, "gloss").to_string()).or_default().push(e.clone()); }
    // best first: a plain root before a derived one, then the shorter
    for l in words.values_mut() {
        l.sort_by_key(|e| (!e["derivedFrom"].is_null(), s(e, "ipa").chars().count()));
    }
    let coda = v["phonotactics"]["codaAllowed"].as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default();
    Ok(Parent { id: id.into(), name: s(&v, "name").into(), cons, vows, syntax: v["syntax"].clone(), grammar: v["grammar"].clone(), words, coda })
}

fn is_mark(c: char) -> bool { matches!(c as u32, 0x0300..=0x036F) && c != '\u{0361}' && c != '\u{035C}' }
fn strip_v(x: &str) -> String { x.chars().filter(|c| !is_mark(*c) && *c != 'ː' && *c != 'ˑ' && !"˥˦˧˨˩ˈˌ".contains(*c)).collect() }

/// Splits a word into the parent's segments (longest match of its inventory).
fn tokenise(w: &str, cons: &[Cons], vows: &[(String, String)]) -> Vec<String> {
    let mut inv: Vec<String> = cons.iter().map(|c| c.ipa.clone()).collect();
    for (full, _) in vows { inv.push(full.clone()); }
    inv.sort_by_key(|x| std::cmp::Reverse(x.chars().count()));
    let ch: Vec<char> = w.chars().filter(|c| !"ˈˌ.".contains(*c)).collect();
    let mut out = vec![]; let mut i = 0;
    while i < ch.len() {
        let mut hit = false;
        for t in &inv {
            let tc: Vec<char> = t.chars().collect();
            if i + tc.len() <= ch.len() && ch[i..i + tc.len()] == tc[..] { out.push(t.clone()); i += tc.len(); hit = true; break; }
        }
        if !hit {
            let c = ch[i];
            if (is_mark(c) || "ːʰʲʷˠˀʼ".contains(c)) && !out.is_empty() { out.last_mut().unwrap().push(c); } else { out.push(c.to_string()); }
            i += 1;
        }
    }
    out
}

fn place_ix(p: &str) -> f64 {
    match p { "bilabial" => 0.0, "labiodental" => 1.0, "labiovelar" => 1.5, "dental" => 2.0, "alveolar" => 3.0, "postalveolar" => 4.0, "retroflex" => 4.5, "alveolopalatal" => 4.7, "palatal" => 5.0, "velar" => 6.0, "uvular" => 7.0, "pharyngeal" => 8.0, "glottal" => 9.0, _ => 3.0 }
}
fn manner_d(a: &str, b: &str) -> f64 {
    if a == b { return 0.0; }
    let liq = |m: &str| matches!(m, "trill" | "tap" | "approximant" | "lateral");
    let sib = |m: &str| matches!(m, "fricative" | "affricate");
    if liq(a) && liq(b) { return 1.0; }
    if sib(a) && sib(b) { return 1.0; }
    if (a == "stop" && b == "affricate") || (b == "stop" && a == "affricate") { return 1.0; }
    if (a == "nasal" && b == "stop") || (b == "nasal" && a == "stop") { return 2.0; }
    if (liq(a) && sib(b)) || (liq(b) && sib(a)) { return 2.5; }
    3.0
}
fn cdist(a: &Cons, b: &Cons) -> f64 {
    (place_ix(&a.place) - place_ix(&b.place)).abs() + manner_d(&a.manner, &b.manner) + if a.voice != b.voice { 0.7 } else { 0.0 } + 0.5 * (a.marked as f64 - b.marked as f64).max(0.0) + if a.lateral != b.lateral { 0.4 } else { 0.0 }
}
fn vdist(a: &Vow, b: &Vow) -> f64 { (a.h - b.h).abs() + (a.b - b.b).abs() + if a.round != b.round { 0.6 } else { 0.0 } }

pub struct Inv {
    pub cons: Vec<Cons>, pub vows: Vec<Vow>,
    pub cmap: HashMap<String, (String, bool)>, // parent ipa -> (creole ipa, changed)
    pub vmap: HashMap<String, (String, bool)>,
    pub coda: BTreeSet<String>,
    pub shared_c: usize, pub shared_v: usize,
}

fn build_inv(lex: &Parent, sub: &Parent, freq_c: &HashMap<String, f64>, freq_v: &HashMap<String, f64>) -> Inv {
    // consonants
    let shared: BTreeSet<String> = lex.cons.iter().filter(|c| sub.cons.iter().any(|d| d.ipa == c.ipa)).map(|c| c.ipa.clone()).collect();
    let target = ((lex.cons.len() as f64 * 0.62).round() as usize).clamp(13, 22);
    let mut kept: Vec<Cons> = lex.cons.iter().filter(|c| shared.contains(&c.ipa) && c.marked == 0).cloned().collect();
    let mut rest: Vec<&Cons> = lex.cons.iter().filter(|c| !kept.iter().any(|k| k.ipa == c.ipa)).collect();
    rest.sort_by(|a, b| {
        let sa = freq_c.get(&a.ipa).copied().unwrap_or(0.0) / (1.0 + 3.0 * a.marked as f64);
        let sb = freq_c.get(&b.ipa).copied().unwrap_or(0.0) / (1.0 + 3.0 * b.marked as f64);
        sb.partial_cmp(&sa).unwrap().then(a.ipa.cmp(&b.ipa))
    });
    for c in rest { if kept.len() >= target { break; } if c.marked == 0 { kept.push(c.clone()); } }
    let nearest_c = |c: &Cons| -> Cons { kept.iter().min_by(|a, b| cdist(c, a).partial_cmp(&cdist(c, b)).unwrap().then(a.ipa.cmp(&b.ipa))).unwrap().clone() };
    let mut cmap = HashMap::new();
    for c in lex.cons.iter().chain(sub.cons.iter()) {
        if cmap.contains_key(&c.ipa) { continue; }
        if kept.iter().any(|k| k.ipa == c.ipa) { cmap.insert(c.ipa.clone(), (c.ipa.clone(), false)); }
        else { cmap.insert(c.ipa.clone(), (nearest_c(c).ipa, true)); }
    }
    // vowels: by quality label (length, nasality, tone dropped)
    let mut quals: BTreeMap<String, Vow> = BTreeMap::new();
    let mut vf: HashMap<String, f64> = HashMap::new();
    for v in &lex.vows { quals.entry(v.ipa.clone()).or_insert_with(|| v.clone()); *vf.entry(v.ipa.clone()).or_default() += freq_v.get(&v.ipa).copied().unwrap_or(0.0); }
    let sub_q: BTreeSet<String> = sub.vows.iter().map(|v| v.ipa.clone()).collect();
    let shared_v: BTreeSet<String> = quals.keys().filter(|q| sub_q.contains(*q)).cloned().collect();
    let vtarget = shared_v.len().clamp(5, 7).min(quals.len());
    let mut vk: Vec<String> = shared_v.iter().cloned().collect();
    let mut order: Vec<&String> = quals.keys().filter(|q| !vk.contains(q)).collect();
    order.sort_by(|a, b| vf[*b].partial_cmp(&vf[*a]).unwrap().then(a.cmp(b)));
    for q in order { if vk.len() >= vtarget { break; } vk.push(q.clone()); }
    vk.sort();
    let kept_v: Vec<Vow> = vk.iter().map(|q| quals[q].clone()).collect();
    let mut vmap = HashMap::new();
    for v in lex.vows.iter().chain(sub.vows.iter()) {
        if vmap.contains_key(&v.ipa) { continue; }
        if vk.contains(&v.ipa) { vmap.insert(v.ipa.clone(), (v.ipa.clone(), false)); }
        else { let n = kept_v.iter().min_by(|a, b| vdist(v, a).partial_cmp(&vdist(v, b)).unwrap().then(a.ipa.cmp(&b.ipa))).unwrap(); vmap.insert(v.ipa.clone(), (n.ipa.clone(), true)); }
    }
    // codas: sonorants and s that survive and are codas in the lexifier
    let mut coda = BTreeSet::new();
    for c in &kept {
        let son = matches!(c.manner.as_str(), "nasal" | "trill" | "tap" | "lateral") || (c.manner == "approximant" && c.place != "labiovelar") || c.ipa == "s";
        if son && (lex.coda.is_empty() || lex.coda.contains(&c.ipa) || c.manner == "nasal") { coda.insert(c.ipa.clone()); }
    }
    if coda.is_empty() { if let Some(n) = kept.iter().find(|c| c.manner == "nasal") { coda.insert(n.ipa.clone()); } }
    Inv { shared_c: kept.iter().filter(|c| shared.contains(&c.ipa)).count(), shared_v: shared_v.len(), cons: kept, vows: kept_v, cmap, vmap, coda }
}

/// One word through the creole's sounds. Returns the creole segments and the steps taken.
fn adapt(word: &str, p: &Parent, inv: &Inv) -> (Vec<(String, bool)>, Vec<String>) {
    let vfull: Vec<(String, String)> = p.vows.iter().map(|v| (v.ipa.clone(), v.ipa.clone())).collect();
    let cn: BTreeSet<&str> = p.cons.iter().map(|c| c.ipa.as_str()).collect();
    let mut steps = vec![];
    // parent's vowel inventory has stripped labels; raw entry words carry marks, so tokenise on raw characters
    let toks = tokenise(word, &p.cons, &vfull);
    let mut seq: Vec<(String, bool)> = vec![]; // (segment, is_vowel)
    for t in toks {
        if cn.contains(t.as_str()) || inv.cmap.contains_key(&t) {
            if let Some((m, ch)) = inv.cmap.get(&t) { if *ch { steps.push(format!("{t} > {m}")); } seq.push((m.clone(), false)); continue; }
        }
        let q = strip_v(&t);
        if q.is_empty() { continue; }
        if let Some((m, ch)) = inv.vmap.get(&q) { if *ch { steps.push(format!("{q} > {m}")); } else if q != t { steps.push(format!("{t} > {m} (length, nasality, tone lost)")); } seq.push((m.clone(), true)); continue; }
        // unknown character: nearest by first letter
        if let Some(v) = inv.vows.iter().find(|v| v.ipa.starts_with(q.chars().next().unwrap())) { steps.push(format!("{t} > {} (unknown)", v.ipa)); seq.push((v.ipa.clone(), true)); }
    }
    // geminates
    let mut i = 1;
    while i < seq.len() { if !seq[i].1 && !seq[i - 1].1 && seq[i].0 == seq[i - 1].0 { steps.push(format!("{0}{0} > {0}", seq[i].0)); seq.remove(i); } else { i += 1; } }
    // epenthesis in clusters, coda restriction
    let first_vowel = |from: usize, seq: &Vec<(String, bool)>| seq[from..].iter().find(|x| x.1).map(|x| x.0.clone()).unwrap_or_else(|| inv.vows.iter().find(|v| v.ipa == "i").or(inv.vows.first()).unwrap().ipa.clone());
    let mut out: Vec<(String, bool)> = vec![];
    let mut k = 0;
    while k < seq.len() {
        if seq[k].1 { out.push(seq[k].clone()); k += 1; continue; }
        let st = k; while k < seq.len() && !seq[k].1 { k += 1; }
        let run: Vec<(String, bool)> = seq[st..k].to_vec();
        let initial = st == 0; let fin = k == seq.len();
        let vowel_after = first_vowel(k.min(seq.len().saturating_sub(1)), &seq);
        if fin && !initial {
            // word-final run: keep at most one coda, and only an allowed one
            if inv.coda.contains(&run[0].0) { out.push(run[0].clone()); if run.len() > 1 { steps.push(format!("final {} lost", run[1..].iter().map(|x| x.0.clone()).collect::<String>())); } }
            else { steps.push(format!("final {} lost", run.iter().map(|x| x.0.clone()).collect::<String>())); }
        } else if fin { for r in run { out.push(r); } }
        else if initial || run.len() == 1 {
            if run.len() == 1 { out.push(run[0].clone()); }
            else { for (n, r) in run.iter().enumerate() { out.push(r.clone()); if n + 1 < run.len() { out.push((vowel_after.clone(), true)); steps.push(format!("{} epenthesis in the cluster {}", vowel_after, run.iter().map(|x| x.0.clone()).collect::<String>())); } } }
        } else {
            // medial: first may close the syllable if allowed and only two consonants
            if run.len() == 2 && inv.coda.contains(&run[0].0) { out.push(run[0].clone()); out.push(run[1].clone()); }
            else { for (n, r) in run.iter().enumerate() { out.push(r.clone()); if n + 1 < run.len() { out.push((vowel_after.clone(), true)); steps.push(format!("{} epenthesis in the cluster {}", vowel_after, run.iter().map(|x| x.0.clone()).collect::<String>())); } } }
        }
    }
    (out, steps)
}

fn spell_seg(x: &str) -> String {
    let t = match x {
        "ʃ" | "ɕ" => "sh", "ʒ" | "ʑ" => "zh", "t͡ʃ" | "tʃ" | "t͡ɕ" => "ch", "d͡ʒ" | "dʒ" | "d͡ʑ" => "j", "ŋ" => "ng", "j" => "y", "ɲ" => "ny", "x" | "χ" | "ħ" => "kh",
        "ɣ" | "ʁ" => "gh", "θ" => "th", "ð" => "dh", "ɸ" => "f", "β" => "v", "ɾ" | "ɹ" | "r" | "ɻ" => "r", "ɬ" => "lh", "ʔ" => "'", "ɡ" => "g",
        "ɛ" | "e̞" => "e", "ɔ" | "o̞" => "o", "ɪ" | "ɨ" => "i", "ʊ" | "ɯ" => "u", "ə" | "æ" | "ɑ" | "ɐ" | "ʌ" | "ä" => "a", "ø" | "œ" | "ɤ" | "ɒ" => "o", "y" => "u", "ɜ" => "e",
        "ʈ" => "t", "ɖ" => "d", "ʂ" => "sh", "ʐ" => "zh", "ɳ" => "n", "ɭ" => "l", "ʎ" => "ly", "ɓ" => "b", "ɗ" => "d", "ʋ" => "w", "ɱ" => "m", "c" => "ty", "ɟ" => "dy", "q" => "k", "ɢ" => "g", "ʕ" => "'", "ɦ" => "h",
        _ => "",
    };
    if !t.is_empty() { return t.into(); }
    let c: String = x.chars().filter(|c| c.is_ascii_alphabetic()).collect();
    if c.is_empty() { "?".into() } else { c }
}
fn spell(segs: &[(String, bool)]) -> String { segs.iter().map(|x| spell_seg(&x.0)).collect() }
fn ipa_of(segs: &[(String, bool)]) -> String { segs.iter().map(|x| x.0.clone()).collect() }

fn past(v: &str) -> String { match v { "bite" => "bit", "see" => "saw", "eat" => "ate", "make" => "made", "take" => "took", "give" => "gave", "find" => "found", "know" => "knew", x => x }.to_string() }
fn slug(x: &str) -> String {
    let mut o = String::new();
    for c in x.to_lowercase().chars() { if c.is_ascii_alphanumeric() { o.push(c); } else if !o.ends_with('-') { o.push('-'); } }
    o.trim_matches('-').to_string()
}
fn hash(x: &str) -> u64 { let mut h = 1469598103934665603u64; for b in x.bytes() { h ^= b as u64; h = h.wrapping_mul(1099511628211); } h }

fn domain_mult(d: &str, pos: &str) -> f64 {
    if matches!(pos, "pron" | "dem" | "interrog" | "neg" | "adp" | "conj" | "aux" | "num" | "quant") { return 0.12; }
    match d { "nature" | "species" | "food" | "plant" | "animal" => 1.9, "craft" | "dwelling" | "tools" | "agriculture" => 1.3, "kinship" | "society" => 1.0, "body" | "quantity" | "time" | "grammar" | "space" => 0.5, _ => 1.0 }
}

pub fn run() -> Result<()> {
    let props = read("data/sim/steered/creole-proposals.json")?;
    let pm = read(&format!("{OUT}/parent-map.json"))?;
    let doc = read("data/languages.json")?;
    let langs: HashMap<String, Value> = doc["languages"].as_array().unwrap().iter().map(|l| (s(l, "id").to_string(), l.clone())).collect();
    let mut parents: HashMap<String, Parent> = HashMap::new();
    let mut get = |id: &str, parents: &mut HashMap<String, Parent>| -> Result<()> { if !parents.contains_key(id) { parents.insert(id.into(), load_parent(id)?); } Ok(()) };
    let mut summaries = vec![]; let mut chart = vec![]; let mut used_names: HashMap<String, usize> = HashMap::new(); let mut used_ids: BTreeSet<String> = langs.keys().cloned().collect();
    for (i, p) in props["proposals"].as_array().unwrap().iter().enumerate() {
        let m = &pm["parents"][i];
        let lex_id = s(&m["lexifier"], "chart").to_string();
        let sub_chart = m["substrate"]["chart"].as_str().map(|x| x.to_string());
        let sub_phon = sub_chart.clone().or_else(|| m["substrate"]["phonologyFrom"].as_str().map(|x| x.to_string())).unwrap();
        get(&lex_id, &mut parents)?; get(&sub_phon, &mut parents)?;
        let lex = &parents[&lex_id]; let sub = &parents[&sub_phon];
        let kind = s(p, "kind"); let cent = p["centuries"].as_f64().unwrap();
        let mut rng = Pcg64::seed_from_u64(0xC2E01E ^ ((i as u64) << 8));

        // the gloss list: the lexifier's commonest ~210 (core first), plus what the grammar and the sentences need
        let must = ["finish", "already", "go", "come", "want", "stay", "live", "sit", "give", "say", "see", "eat", "sleep", "bite", "make", "take", "know", "not", "that", "this", "I", "you (sg)", "he", "we", "you (pl)", "they", "woman", "person", "child", "dog", "fish", "water", "fire", "house", "big", "good", "small", "bird", "and", "in", "at", "with", "for", "who", "what", "where", "when"];
        let mut cand: Vec<(&String, &Value)> = lex.words.iter().filter_map(|(g, es)| es.first().map(|e| (g, e))).collect();
        cand.sort_by(|a, b| (b.1["core"].as_bool().unwrap_or(false)).cmp(&a.1["core"].as_bool().unwrap_or(false)).then(f(b.1, "zipf").partial_cmp(&f(a.1, "zipf")).unwrap()).then(a.0.cmp(b.0)));
        let mut glosses: Vec<String> = must.iter().filter(|g| lex.words.contains_key(**g)).map(|g| g.to_string()).collect();
        for (g, _) in &cand { if glosses.len() >= 210 { break; } if !glosses.contains(g) { glosses.push((*g).clone()); } }

        // frequencies of the lexifier's segments over those words, to choose what to keep
        let vfull: Vec<(String, String)> = lex.vows.iter().map(|v| (v.ipa.clone(), v.ipa.clone())).collect();
        let (mut fc, mut fv): (HashMap<String, f64>, HashMap<String, f64>) = (HashMap::new(), HashMap::new());
        for g in &glosses { let e = &lex.words[g][0]; for t in tokenise(s(e, "ipa"), &lex.cons, &vfull) {
            if lex.cons.iter().any(|c| c.ipa == t) { *fc.entry(t).or_default() += 1.0; } else { *fv.entry(strip_v(&t)).or_default() += 1.0; } } }
        let inv = build_inv(lex, sub, &fc, &fv);

        // how much the substrate gives
        let p_sub = if kind == "colony" { (0.05 + 0.02 * cent).min(0.16) } else { (0.10 + 0.04 * cent).min(0.22) };
        let invented_sub = sub_chart.is_none();
        let sub_has = |g: &str| -> bool { invented_sub || sub.words.contains_key(g) };
        let mut words: Vec<Value> = vec![];
        let (mut n_lex, mut n_sub) = (0usize, 0usize);
        let mut by_domain: BTreeMap<String, (usize, usize)> = BTreeMap::new();
        let mut forms: HashMap<String, (String, String)> = HashMap::new(); // gloss -> (spelling, ipa)
        let sub_cons_weights: Vec<(&Cons, f64)> = sub.cons.iter().map(|c| (c, 1.0 + 2.0 * (c.marked == 0) as u32 as f64)).collect();
        for g in &glosses {
            let le = &lex.words[g][0];
            let dom = s(le, "domain").to_string(); let pos = s(le, "pos").to_string();
            let grammar_core = ["finish", "already", "go", "stay", "not", "that", "this", "want", "I", "you (sg)", "he", "we", "you (pl)", "they"].contains(&g.as_str());
            let take_sub = !grammar_core && sub_has(g) && rng.gen::<f64>() < p_sub * domain_mult(&dom, &pos);
            let (segs, steps, source, par): (Vec<(String, bool)>, Vec<String>, &str, Value);
            if take_sub && !invented_sub {
                let se = &sub.words[g][0];
                let (sg, st) = adapt(s(se, "ipa"), sub, &inv);
                segs = sg; steps = st; source = "substrate";
                par = json!({"language": sub.id, "name": sub.name, "entry": s(se, "id"), "ipa": s(se, "ipa"), "protoForm": se["protoForm"], "protoStage": se["protoStage"], "parentSteps": se["steps"].as_array().map_or(0, |a| a.len())});
            } else if take_sub {
                // an older people with no words anywhere: a root invented on its own sounds (the sounds of the nearest chart language)
                let mut r = Pcg64::seed_from_u64(hash(g) ^ (i as u64) << 20);
                let sy = r.gen_range(2..=3);
                let mut raw = String::new();
                for _ in 0..sy {
                    let tot: f64 = sub_cons_weights.iter().map(|x| x.1).sum(); let mut x = r.gen::<f64>() * tot;
                    for (c, w) in &sub_cons_weights { if x < *w { raw.push_str(&c.ipa); break; } x -= w; }
                    raw.push_str(&sub.vows[r.gen_range(0..sub.vows.len())].ipa);
                }
                let (sg, st) = adapt(&raw, sub, &inv);
                segs = sg; steps = st; source = "substrate-invented";
                par = json!({"language": s(&m["substrate"], "name"), "name": s(&m["substrate"], "name"), "entry": null, "ipa": raw, "note": format!("invented on the sounds of {} (the substrate has no words in the project)", sub.name)});
            } else {
                let (sg, st) = adapt(s(le, "ipa"), lex, &inv);
                segs = sg; steps = st; source = "lexifier";
                par = json!({"language": lex.id, "name": lex.name, "entry": s(le, "id"), "ipa": s(le, "ipa"), "protoForm": le["protoForm"], "protoStage": le["protoStage"], "parentSteps": le["steps"].as_array().map_or(0, |a| a.len())});
            }
            if segs.is_empty() { continue; }
            if source == "lexifier" { n_lex += 1; } else { n_sub += 1; }
            let d = by_domain.entry(dom.clone()).or_default(); if source == "lexifier" { d.0 += 1 } else { d.1 += 1 }
            forms.insert(g.clone(), (spell(&segs), ipa_of(&segs)));
            words.push(json!({"gloss": g, "pos": pos, "domain": dom, "ipa": ipa_of(&segs), "spelling": spell(&segs), "source": source, "from": par, "steps": steps}));
        }
        let total = (n_lex + n_sub) as f64;
        // shape statistics
        let open = words.iter().filter(|w| { let x = s(w, "ipa"); !x.chars().last().map_or(false, |c| inv.cons.iter().any(|k| k.ipa.ends_with(c))) }).count() as f64 / words.len() as f64;
        let is_c = |t: &str| inv.cons.iter().any(|k| k.ipa == t);

        // ---------- grammar ----------
        let w = |g: &str| forms.get(g).cloned();
        let pw = |g: &str| w(g).map(|x| x.0).unwrap_or_else(|| "?".into());
        let pick = |opts: &[&str]| -> Option<String> { opts.iter().find(|g| forms.contains_key(**g)).map(|g| g.to_string()) };
        let src_of = |g: &str| words.iter().find(|x| s(x, "gloss") == g).map(|x| s(x, "source").to_string()).unwrap_or_default();
        let pfv = pick(&["finish", "already"]); let fut = pick(&["go", "come"]); let prog = pick(&["stay", "live", "sit"]); let neg = pick(&["not"]); let des = pick(&["want"]);
        let dem_sub = s(&sub.syntax, "demonstrative"); let adj_sub = s(&sub.syntax, "adjective"); let gen_sub = s(&sub.syntax, "genitive");
        let dem_post = dem_sub.starts_with('N') || (dem_sub.is_empty() && s(&lex.syntax, "demonstrative").starts_with('N'));
        let adj_post = if adj_sub.starts_with("NAdj") || adj_sub == "NA" { true } else if adj_sub.starts_with("Adj") { false } else { s(&lex.syntax, "adjective").starts_with('N') };
        let gen_post = if gen_sub.starts_with('N') { true } else if gen_sub.starts_with("Gen") { false } else { s(&lex.syntax, "genitive").starts_with('N') };
        let prep = !s(&lex.syntax, "adposition").starts_with("post");
        let tma: Vec<Value> = [
            ("PFV", "completive: the action is done", pfv.clone(), "finish"),
            ("FUT", "future / irrealis", fut.clone(), "go"),
            ("PROG", "progressive / locative copula", prog.clone(), "stay"),
            ("NEG", "negation, before the verb", neg.clone(), "not"),
            ("DES", "wanting, before the verb", des.clone(), "want"),
        ].iter().filter_map(|(tag, what, g, src)| g.as_ref().map(|g| json!({"tag": tag, "meaning": what, "form": pw(g), "ipa": w(g).unwrap().1, "grownFrom": format!("{} '{}'", lex.name, g), "clineNote": format!("Earth: a '{}' word turning into this marker is the attested cline", src), "source": src_of(g)}))).collect();
        let dem_form = pick(&["that", "this"]);
        let they = pick(&["they"]);
        let subject_pron: Vec<Value> = ["I", "you (sg)", "he", "we", "you (pl)", "they"].iter().filter(|g| forms.contains_key(**g)).map(|g| json!({"gloss": g, "form": pw(g)})).collect();
        let nphrase = |noun: &str, adj: Option<&str>, def: bool| -> Vec<(String, String)> {
            let mut v = vec![(pw(noun), noun.to_string())];
            if let Some(a) = adj { if adj_post { v.push((pw(a), a.to_string())); } else { v.insert(0, (pw(a), a.to_string())); } }
            if def { if let Some(d) = &dem_form { if dem_post { v.push((pw(d), "DEF".into())); } else { v.insert(0, (pw(d), "DEF".into())); } } }
            v
        };
        // ---------- five sentences ----------
        let noun_pool: Vec<&str> = ["woman", "person", "child"].iter().copied().filter(|g| forms.contains_key(*g)).collect();
        let obj_pool: Vec<&str> = ["dog", "fish", "bird"].iter().copied().filter(|g| forms.contains_key(*g)).collect();
        let place_pool: Vec<&str> = ["house", "water", "fire"].iter().copied().filter(|g| forms.contains_key(*g)).collect();
        let _unused: Vec<&str> = ["dog"].iter().copied().filter(|g| forms.contains_key(*g)).collect();
        let verb_pool: Vec<&str> = ["see", "eat", "bite", "make", "take", "give", "find", "know"].iter().copied().filter(|g| forms.contains_key(*g)).collect();
        let en = |g: &str| g.to_string();
        let mut sentences: Vec<Value> = vec![];
        let mut add = |english: String, parts: Vec<(String, String)>, note: &str| {
            let text: Vec<String> = parts.iter().map(|x| x.0.clone()).collect();
            let gloss: Vec<String> = parts.iter().map(|x| x.1.clone()).collect();
            sentences.push(json!({"english": english, "creole": text.join(" "), "gloss": gloss.join(" "), "words": parts.iter().map(|x| json!({"form": x.0, "gloss": x.1})).collect::<Vec<_>>(), "note": note}));
        };
        if !noun_pool.is_empty() && !obj_pool.is_empty() && !verb_pool.is_empty() {
            let (s1, o1, v1) = (noun_pool[i % noun_pool.len()], obj_pool[i % obj_pool.len()], verb_pool[i % verb_pool.len()]);
            let mut a = nphrase(s1, None, true); a.push((pw(v1), en(v1))); a.extend(nphrase(o1, None, true));
            add(format!("The {s1} {v1}s the {o1}."), a, "plain SVO, no inflection, no agreement");
            let (s2, o2, v2) = (noun_pool[(i + 1) % noun_pool.len()], obj_pool[(i + 2) % obj_pool.len()], verb_pool[(i + 1) % verb_pool.len()]);
            if let Some(pf) = &pfv { let mut a = nphrase(s2, None, true); a.push((pw(pf), "PFV".into())); a.push((pw(v2), en(v2))); a.extend(nphrase(o2, None, false));
                add(format!("The {s2} {} a {o2}.", past(v2)), a, "completive particle before the verb, from the lexifier's word 'finish'"); }
            if let (Some(ft), Some(wep)) = (&fut, pick(&["we", "I"])) { let h = place_pool.get(i % place_pool.len().max(1)).copied().unwrap_or(obj_pool[0]); let mut a = vec![(pw(&wep), en(&wep)), (pw(ft), "FUT".into()), (pw("go"), "go".into())]; if ft != "go" { a.remove(2); a.insert(2, (pw(ft), "go".into())); a.remove(1); a.insert(1, (pw(ft), "FUT".into())); } a.extend(nphrase(h, None, false));
                add(format!("{} will go to the {h}.", if wep == "we" { "We" } else { "I" }), a, "future particle from 'go'; the verb 'go' carries direction, no preposition needed (a serial verb)"); }
            if let (Some(ng), Some(pg), Some(th)) = (&neg, &prog, &they) { let v = pick(&["sleep", "eat", "see"]).unwrap_or(verb_pool[0].to_string());
                add(format!("They are not {v}ing."), vec![(pw(th), "they".into()), (pw(ng), "NEG".into()), (pw(pg), "PROG".into()), (pw(&v), v.clone())], "negation, then the progressive, then the bare verb; no agreement with 'they'"); }
            if let (Some(big), Some(tk)) = (pick(&["big", "good"]), pick(&["give", "take"])) { let s5 = obj_pool[(i + 1) % obj_pool.len()]; let r = noun_pool[(i + 2) % noun_pool.len()];
                let mut a = nphrase(s5, Some(&big), true); a.push((pw(&tk), en(&tk))); a.extend(nphrase(r, None, true)); a.push((pw("water"), "water".into()));
                add(format!("The {big} {s5} {tk}s the {r} water."), a, &format!("adjective {} the noun, following the substrate's order; the object follows the verb with no case", if adj_post { "follows" } else { "precedes" })); }
        }

        // ---------- inventory ----------
        let cons_j: Vec<Value> = inv.cons.iter().map(|c| json!({"ipa": c.ipa, "place": c.place, "manner": c.manner, "voiced": c.voice, "spelling": spell_seg(&c.ipa), "inLexifier": lex.cons.iter().any(|d| d.ipa == c.ipa), "inSubstrate": sub.cons.iter().any(|d| d.ipa == c.ipa)})).collect();
        let vow_j: Vec<Value> = inv.vows.iter().map(|v| json!({"ipa": v.ipa, "spelling": spell_seg(&v.ipa), "height": v.h, "back": v.b, "round": v.round})).collect();
        // ---------- chart entry ----------
        let near = s(p, "near");
        let base = if kind == "colony" { format!("{near} Creole") } else { format!("{near} Trade Pidgin") };
        let n = used_names.entry(base.clone()).or_default(); *n += 1;
        let name = if *n == 1 { base.clone() } else { format!("{base} {}", ["", "", "II", "III", "IV"][*n.min(&mut 4)]) };
        let mut id = slug(&name); while used_ids.contains(&id) { id.push_str("-x"); } used_ids.insert(id.clone());
        let born = p["from"].as_i64().unwrap() + 50; let died = (p["until"].as_i64().unwrap()).max(born);
        // parents on the chart: the stand-in's ancestor alive at the creole's birth
        let anc = |start: &str| -> String { let mut c = start.to_string(); loop { let l = &langs[&c]; if l["born"].as_i64().unwrap_or(0) <= born || l["parentId"].is_null() { return c; } c = s(l, "parentId").to_string(); } };
        let pid = anc(&lex_id);
        let sec = sub_chart.as_ref().map(|c| anc(c)).filter(|c| *c != pid);
        let mut extra = vec![];
        if let Some(sc) = &sec { extra.push(json!({"id": sc, "role": "substrate", "weight": (p_sub * 4.0 * 100.0).round() / 100.0})); }
        let lex_share = n_lex as f64 / total;
        let notes = format!("PROPOSAL from the sim (andah-sim), not canon. A {} formed on the coast near {} ({}) where {} ({}, the {} people) met {} ({}). Words: {:.0}% from the lexifier, {:.0}% from the substrate; sounds simplified, no inflection, SVO with preverbal particles. Dates are placeholders.", if kind == "colony" { "creole" } else { "trade pidgin" }, near, if kind == "colony" { "a colony" } else { "a trading coast" }, s(&m["lexifier"], "name"), lex.name, s(&m["lexifier"], "people"), s(&m["substrate"], "name"), sub.name, lex_share * 100.0, 100.0 - lex_share * 100.0);
        let mut entry = json!({"id": id, "name": name, "born": born, "died": died, "parentId": pid, "relation": "branch"});
        if let Some(sc) = &sec { entry["secondaryParentId"] = json!(sc); }
        entry["kind"] = json!(if kind == "colony" { "creole" } else { "pidgin" });
        if !extra.is_empty() { entry["extraParents"] = json!(extra); }
        entry["bornCirca"] = json!(true); entry["diedCirca"] = json!(true); entry["dateBasis"] = json!("placeholder"); entry["notes"] = json!(notes);
        chart.push(entry.clone());

        let grammar = json!({
            "wordOrder": "SVO (every creole here: the creole prototype; APiCS codes about 61% of its 76 languages as exclusively SVO)",
            "inflection": "none: no case, no gender, no agreement, no tense endings; the parents' paradigms are dropped (lexifier was: ".to_string() + s(&lex.grammar, "type") + ", " + &format!("{} tenses, ", lex.grammar["tenses"].as_array().map_or(0, |a| a.len())) + "substrate: " + s(&sub.grammar, "type") + ")",
            "tone": "none (McWhorter: creoles lack tone; neither parent's tone is kept)",
            "tma": tma,
            "plural": they.as_ref().map(|t| format!("bare noun; a plural may be marked by the lexifier's 'they' ({}) after the noun, as in Haitian 'yo'", pw(t))).unwrap_or("bare noun".into()),
            "definiteness": dem_form.as_ref().map(|d| format!("definite marker from 'that/this' ({}), placed {} the noun (the substrate puts its demonstrative {})", pw(d), if dem_post { "after" } else { "before" }, if dem_post { "after" } else { "before" })),
            "adjective": if adj_post { "follows the noun (substrate order)" } else { "precedes the noun (substrate order)" },
            "possessor": if gen_post { "follows the possessed noun (substrate order)" } else { "precedes the possessed noun (substrate order)" },
            "adpositions": if prep { "prepositions, from the lexifier's" } else { "postpositions, from the lexifier's" },
            "copula": "none before adjectives and nouns (stative predicates are bare); a locative copula from 'stay'",
            "questions": "yes-no by intonation, no inversion; content words stay in place",
            "serialVerbs": "a second verb may carry direction or giving (go, give, take), as in many Atlantic and Pacific creoles",
            "pronouns": subject_pron,
            "orderSources": {"fromLexifier": ["words", "adpositions", "TMA particles"], "fromSubstrate": ["noun phrase order (demonstrative, adjective, possessor)", &format!("{:.0}% of the words", 100.0 - lex_share * 100.0)]},
        });
        let doc_j = json!({
            "_readme": "A PROPOSED creole for DJ to approve; nothing here is on the chart. See ../index.html. Derived from the sim's proposal and the word engine's 1765 states of stand-in parents (the sim's own languages have no words).",
            "id": id, "name": name, "proposal": i, "kind": kind, "bornProposed": born, "diedProposed": died, "near": near, "x": p["x"], "y": p["y"], "km2": p["km2"], "centuries": p["centuries"],
            "parents": {
                "lexifier": {"proposalName": s(p, "lexifier"), "people": s(p, "lexifierPeople"), "standIn": lex.id, "standInName": lex.name, "how": m["lexifier"]["how"], "chartParent": pid, "x": m["lexifier"]["x"], "y": m["lexifier"]["y"]},
                "substrate": {"proposalName": s(p, "substrate"), "people": s(p, "substratePeople"), "standIn": sub.id, "standInName": sub.name, "invented": invented_sub, "how": m["substrate"]["how"], "chartParent": sec},
            },
            "inventory": {"consonants": cons_j, "vowels": vow_j, "codas": inv.coda.iter().collect::<Vec<_>>(), "syllable": "(C)V(C), codas only nasals, liquids and s; no clusters; no tone, length or nasal vowels",
                "lexifierSize": {"consonants": lex.cons.len(), "vowels": lex.vows.len()}, "substrateSize": {"consonants": sub.cons.len(), "vowels": sub.vows.len()},
                "shared": {"consonants": inv.shared_c, "vowels": inv.shared_v}},
            "grammar": grammar, "sentences": sentences,
            "stats": {"words": words.len(), "fromLexifier": n_lex, "fromSubstrate": n_sub, "lexifierShare": lex_share, "substrateShare": 1.0 - lex_share, "openSyllableWordShare": open, "byDomain": by_domain.iter().map(|(k, v)| (k.clone(), json!({"lexifier": v.0, "substrate": v.1}))).collect::<serde_json::Map<_, _>>(), "substrateWeightUsed": p_sub},
            "words": words, "chartEntry": entry,
        });
        let _ = is_c;
        write(&format!("{OUT}/{id}.json"), &doc_j)?;
        summaries.push(json!({"id": id, "name": name, "kind": kind, "near": near, "lexifier": s(p, "lexifier"), "lexifierStandIn": lex.name, "substrate": s(p, "substrate"), "substrateStandIn": sub.name, "substrateInvented": invented_sub, "words": words.len(), "lexifierShare": lex_share, "substrateShare": 1.0 - lex_share, "consonants": inv.cons.len(), "vowels": inv.vows.len(), "lexConsonants": lex.cons.len(), "subConsonants": sub.cons.len(), "x": p["x"], "y": p["y"], "lx": m["lexifier"]["x"], "ly": m["lexifier"]["y"], "born": born, "died": died, "centuries": cent}));
        eprintln!("{:<26} {:>3} words, lexifier {:>4.0}%  C {}->{}  V {}->{}", name, words.len(), lex_share * 100.0, lex.cons.len(), inv.cons.len(), lex.vows.len(), inv.vows.len());
    }
    write(&format!("{OUT}/chart-entries.json"), &json!({"_readme": "Ready-to-paste language entries (docs/schema.md) for DJ to approve. NOT in data/languages.json. Parents are the chart ancestor alive at each creole's birth of the stand-in language of each sim parent. Dates are placeholders.", "languages": chart}))?;
    write(&format!("{OUT}/summary.json"), &json!({"creoles": summaries}))?;
    Ok(())
}
