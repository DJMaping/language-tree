//! The lost languages, made into more than names (DJ's picks 1 and 11, 19 Dec 2026).
//!
//! `andah-sim lost [run]` reads the steered run's own record and writes
//! data/sim/lost/<id>.json for every language in lost-languages.json, plus
//! index.html, summary.json and causes.png. For each language:
//!
//! 1. A wordlist of 46 basic meanings and one sample sentence. The word engine
//!    (js/engine/project.js) derives words only for nodes of the chart, and
//!    these 2,118 invented languages are not on it (1,277 of them are older
//!    peoples with no family on the chart at all), so the engine is not asked.
//!    Instead: a language of one of DJ's families takes the words of the
//!    chart relative of its family that was alive nearest in time (data/views.json,
//!    the engine's own 207 basic words), then undergoes sound changes of its
//!    own, drawn from a table of changes attested on Earth, three or more, more
//!    the further it lies in time from that relative. An older people gets a
//!    wordlist made from its own invented sound inventory (Maddieson 2013,
//!    WALS 1A and 2A: a median of about 22 consonants and 5 vowels, small
//!    inventories commonest in the simple end; CV(C) syllables, the commonest
//!    syllable type, WALS 12A/Maddieson). Words are therefore consistent with a
//!    family, but they are NOT engine derivations and do not change if the
//!    chart changes. Sentence order follows the relative's order, else WALS 81A
//!    frequencies (SOV 565, SVO 488, VSO 95, VOS 25, OVS 11).
//! 2. Why it died, from the run's own record at its last century: who ruled
//!    the land (DJ's maps), whether settlers were there, whether the replacing
//!    speech was the rulers', whether the rulers' faith was shared, and how the
//!    replacing speech was already spoken as a second language. The sim has no
//!    plague, famine or massacre, so none is reported (see README).
//!    Earth: most language death is gradual shift under a dominant language,
//!    speakers surviving but their children not learning it (Campbell & Muntzel
//!    1989, "The structural consequences of language death", in Dorian (ed.),
//!    Investigating Obsolescence, CUP, 181-196; Crystal 2000, Language Death;
//!    Nettle & Romaine 2000, Vanishing Voices). Sudden or radical death by
//!    epidemic or genocide (Tasmanian, Taino) is the minority.
//! 3. Names it left behind: the canon cities of the old land whose names it
//!    coined, or whose names a later people took over from it
//!    (data/sim/city-names.json, how = borrowed), and that were not renamed
//!    afterwards. Earth: river and place names outlive the language that gave
//!    them (Krahe 1964, Unsere aeltesten Fluszenamen, "Old European"
//!    hydronymy; Celtic river names in England, Coates & Breeze 2000, Celtic
//!    Voices, English Places; Mississippi, Connecticut from Algonquian).
//!    Canon holds only cities, no regions or rivers, so only cities are listed.

use crate::export::romanise;
use crate::grid::{root, Land};
use crate::langs::History;
use crate::prep::{FaithMap, Frames, Kind, FAITHS};
use crate::sim::{Run, NONE};
use anyhow::Result;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

const GLOSSES: [&str; 46] = [
    "I", "you (sg)", "we", "this", "who", "what", "not", "all", "one", "two", "three", "big", "small", "woman",
    "man (human)", "child", "dog", "fish", "bird", "tree", "water", "fire", "sun", "moon", "star", "stone",
    "mountain", "river", "earth", "hand", "eye", "mouth", "foot", "head", "blood", "bone", "tongue", "name",
    "eat", "drink", "see", "die", "come", "night", "new", "good",
];

fn h64(s: &str) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in s.bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
    h
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize { (self.next() % n.max(1) as u64) as usize }
    fn chance(&mut self, p: f64) -> bool { ((self.next() >> 11) as f64 / (1u64 << 53) as f64) < p }
}

// ---------------------------------------------------------------- IPA segments

const MODS: &str = "ʰʷʲˠʼːˑ\u{303}\u{325}\u{32c}";
const VOW: &str = "aeiouyɨɯʉɪʊəɘɛɔæɑɐøœɤɜɞ";

fn seg(s: &str) -> Vec<String> {
    let cs: Vec<char> = s.chars().filter(|c| !"˥˦˧˨˩ˈˌ.".contains(*c)).collect();
    let mut out = vec![];
    let mut i = 0;
    while i < cs.len() {
        let mut t = String::new();
        t.push(cs[i]);
        i += 1;
        loop {
            if i + 1 < cs.len() && cs[i] == '͡' { t.push(cs[i]); t.push(cs[i + 1]); i += 2; }
            else if i < cs.len() && MODS.contains(cs[i]) { t.push(cs[i]); i += 1; }
            else { break; }
        }
        out.push(t);
    }
    out
}
fn first(s: &str) -> char { s.chars().next().unwrap_or(' ') }
fn is_v(s: &str) -> bool { VOW.contains(first(s)) }
fn rest(s: &str) -> String { s.chars().skip(1).collect() }
fn base_is(s: &str, set: &str) -> bool { s.chars().count() == 1 && set.contains(first(s)) }

type Ch = fn(&Vec<String>) -> Vec<String>;
fn map_each(w: &Vec<String>, f: impl Fn(usize, &Vec<String>) -> Option<String>) -> Vec<String> {
    (0..w.len()).map(|i| f(i, w).unwrap_or_else(|| w[i].clone())).collect()
}
fn between_v(w: &Vec<String>, i: usize) -> bool { i > 0 && i + 1 < w.len() && is_v(&w[i - 1]) && is_v(&w[i + 1]) }

fn c_lenition(w: &Vec<String>) -> Vec<String> {
    map_each(w, |i, w| if between_v(w, i) { match w[i].as_str() { "p" => Some("b".into()), "t" => Some("d".into()), "k" => Some("g".into()), _ => None } } else { None })
}
fn c_apocope(w: &Vec<String>) -> Vec<String> {
    let mut o = w.clone();
    if o.iter().filter(|s| is_v(s)).count() >= 3 && o.last().map_or(false, |s| is_v(s)) { o.pop(); }
    o
}
fn c_palatal(w: &Vec<String>) -> Vec<String> {
    map_each(w, |i, w| if w[i] == "k" && i + 1 < w.len() && "ieɛy".contains(first(&w[i + 1])) { Some("t͡ʃ".into()) } else { None })
}
fn c_hloss(w: &Vec<String>) -> Vec<String> {
    let mut o = w.clone();
    if o.len() > 2 && base_is(&o[0], "hx") { o.remove(0); }
    o
}
fn c_devoice(w: &Vec<String>) -> Vec<String> {
    map_each(w, |i, w| if i + 1 == w.len() { match w[i].as_str() { "b" => Some("p".into()), "d" => Some("t".into()), "g" | "ɡ" => Some("k".into()), _ => None } } else { None })
}
fn c_raise(w: &Vec<String>) -> Vec<String> {
    map_each(w, |i, w| { let r = rest(&w[i]); match first(&w[i]) { 'e' => Some(format!("i{r}")), 'o' => Some(format!("u{r}")), 'ɛ' => Some(format!("e{r}")), 'ɔ' => Some(format!("o{r}")), _ => None } })
}
fn c_s_h(w: &Vec<String>) -> Vec<String> {
    map_each(w, |i, w| if w[i] == "s" && ((i == 0 && w.len() > 1 && is_v(&w[1])) || between_v(w, i)) { Some("h".into()) } else { None })
}
fn c_p_f(w: &Vec<String>) -> Vec<String> { map_each(w, |i, w| if w[i] == "p" { Some("f".into()) } else { None }) }
fn c_rhot(w: &Vec<String>) -> Vec<String> { map_each(w, |i, w| if w[i] == "z" { Some("r".into()) } else { None }) }
fn c_initial(w: &Vec<String>) -> Vec<String> {
    let mut o = w.clone();
    if o.len() >= 3 && !is_v(&o[0]) && !is_v(&o[1]) { o.remove(0); }
    o
}
fn c_monoph(w: &Vec<String>) -> Vec<String> {
    let mut o: Vec<String> = vec![];
    let mut i = 0;
    while i < w.len() {
        if i + 1 < w.len() && base_is(&w[i], "a") && base_is(&w[i + 1], "i") { o.push("e".into()); i += 2; }
        else if i + 1 < w.len() && base_is(&w[i], "a") && base_is(&w[i + 1], "u") { o.push("o".into()); i += 2; }
        else { o.push(w[i].clone()); i += 1; }
    }
    o
}
fn c_short(w: &Vec<String>) -> Vec<String> { w.iter().map(|s| s.replace('ː', "")).collect() }
fn c_w_v(w: &Vec<String>) -> Vec<String> { map_each(w, |i, w| if w[i] == "w" { Some("v".into()) } else { None }) }
fn c_spirant(w: &Vec<String>) -> Vec<String> {
    map_each(w, |i, w| if between_v(w, i) { match w[i].as_str() { "b" => Some("β".into()), "d" => Some("ð".into()), "g" | "ɡ" => Some("ɣ".into()), _ => None } } else { None })
}
fn c_syncope(w: &Vec<String>) -> Vec<String> {
    let nv = w.iter().filter(|s| is_v(s)).count();
    if nv < 3 { return w.clone(); }
    for i in 2..w.len().saturating_sub(1) {
        if is_v(&w[i]) && !is_v(&w[i - 1]) && !is_v(&w[i + 1]) {
            let mut o = w.clone();
            o.remove(i);
            return o;
        }
    }
    w.clone()
}

/// (id, what happens, attested where)
const CHANGES: [(&str, &str, &str, Ch); 15] = [
    ("lenition", "p t k between vowels become b d g", "Latin to Spanish (lupu > lobo)", c_lenition),
    ("apocope", "a final vowel is lost", "Latin to French, Middle to Modern English", c_apocope),
    ("palatalisation", "k before a front vowel becomes tch", "Latin to Italian, Slavic first palatalisation", c_palatal),
    ("h-loss", "initial h is lost", "Latin to the Romance languages", c_hloss),
    ("final devoicing", "final b d g become p t k", "German, Russian, Dutch", c_devoice),
    ("vowel raising", "mid vowels rise (e > i, o > u)", "English Great Vowel Shift, Romance", c_raise),
    ("s-weakening", "initial and intervocalic s becomes h", "Greek, Brythonic Celtic", c_s_h),
    ("p-fricativisation", "p becomes f", "Grimm's law, Japanese", c_p_f),
    ("rhotacism", "z becomes r", "Latin, North Germanic", c_rhot),
    ("initial cluster loss", "the first consonant of an initial cluster is lost", "Old English hl- hn- hr-", c_initial),
    ("monophthongisation", "ai becomes e, au becomes o", "Latin to Romance (ae > e, au > o)", c_monoph),
    ("vowel shortening", "long vowels shorten", "Latin to Romance", c_short),
    ("w to v", "w becomes v", "Latin to Romance", c_w_v),
    ("spirantisation", "b d g between vowels become fricatives", "Spanish, Celtic lenition", c_spirant),
    ("syncope", "a weak middle vowel drops out", "Latin calidu > French chaud", c_syncope),
];

// ---------------------------------------------------------------- invented lexicon

fn invented_words(rng: &mut Rng) -> (Vec<String>, Vec<String>, Vec<String>) {
    let pool = ["p", "t", "k", "m", "n", "s", "l", "j", "w", "b", "d", "g", "h", "t͡ʃ", "ʔ", "f", "r", "ŋ", "ʃ", "z", "x", "ɲ", "d͡ʒ", "q"];
    let nc = 9 + rng.below(9);
    // earlier in the pool is commoner: take each with a falling chance, then fill
    let mut cons: Vec<String> = vec![];
    for (k, c) in pool.iter().enumerate() {
        if cons.len() >= nc { break; }
        if rng.chance(1.0 - k as f64 * 0.025) || k < 4 { cons.push(c.to_string()); }
    }
    let mut vows: Vec<String> = vec!["a".into(), "i".into(), "u".into()];
    if rng.chance(0.7) { vows.push("e".into()); }
    if rng.chance(0.6) { vows.push("o".into()); }
    let coda: Vec<String> = cons.iter().filter(|c| "nmkstlrŋ".contains(first(c))).cloned().take(4).collect();
    let mut seen = std::collections::HashSet::new();
    let mut words = vec![];
    for g in GLOSSES.iter() {
        let short = matches!(*g, "I" | "you (sg)" | "we" | "this" | "who" | "what" | "not" | "one" | "two" | "three");
        for _ in 0..40 {
            let syl = if short { 1 + rng.below(2) } else { 1 + rng.below(3) };
            let mut w = String::new();
            for s in 0..syl {
                if s > 0 || rng.chance(0.85) { w.push_str(&cons[rng.below(cons.len())]); }
                w.push_str(&vows[rng.below(vows.len())]);
                if !coda.is_empty() && rng.chance(0.25) { w.push_str(&coda[rng.below(coda.len())]); }
            }
            if seen.insert(w.clone()) { words.push(w); break; }
        }
        if words.len() < seen.len() { continue; }
    }
    while words.len() < GLOSSES.len() { words.push(format!("{}a", words.len())); }
    (words, cons, vows)
}

// ---------------------------------------------------------------- the pass

struct Views { gloss_ix: HashMap<String, usize>, langs: Vec<(String, String, Vec<String>, String)> } // id, family root, words, order

fn load_views() -> Result<Views> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(root().join("data/views.json"))?)?;
    let gl: Vec<String> = v["glosses"].as_array().unwrap().iter().map(|g| g.as_str().unwrap_or("").to_string()).collect();
    let gloss_ix = gl.iter().enumerate().map(|(i, g)| (g.clone(), i)).collect();
    let mut langs = vec![];
    if let Some(o) = v["languages"].as_object() {
        for (id, l) in o {
            let words: Vec<String> = l["words"].as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default();
            langs.push((id.clone(), l["family"].as_str().unwrap_or("").to_string(), words, l["features"]["order"].as_str().unwrap_or("").to_string()));
        }
    }
    langs.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(Views { gloss_ix, langs })
}

fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }
fn yl(y: i64) -> String { if y < 0 { format!("{} BFA", -y) } else { format!("{} AFA", y) } }

pub fn write(name: &str, run: &Run, h: &History, land: &Land, fr: &Frames, faith: &[FaithMap], ch: &crate::chart::Chart) -> Result<()> {
    let r = root();
    let lost: Value = serde_json::from_str(&std::fs::read_to_string(r.join(format!("data/sim/{name}/lost-languages.json")))?)?;
    let list = lost["languages"].as_array().cloned().unwrap_or_default();
    let views = load_views()?;
    let cities = crate::config::cities()?;
    let cl: Value = serde_json::from_str(&std::fs::read_to_string(r.join(format!("data/sim/{name}/city-languages.json")))?)?;
    let cn: Value = serde_json::from_str(&std::fs::read_to_string(r.join("data/sim/city-names.json"))?)?;
    let idx: HashMap<i32, usize> = run.snapshots.iter().enumerate().map(|(k, s)| (s.year, k)).collect();

    // the run must be the one that wrote lost-languages.json
    let mut bad = 0;
    for l in &list {
        let id: usize = l["id"].as_str().unwrap_or("sim-0").trim_start_matches("sim-").parse()?;
        let ok = h.langs.get(id).map_or(false, |x| x.born as i64 == l["born"].as_i64().unwrap_or(0) && x.died.map(|d| d as i64) == l["died"].as_i64());
        if !ok { bad += 1; }
    }
    anyhow::ensure!(bad == 0, "{bad} lost languages do not match langs-{name}.bin: rerun `andah-sim run --steer --export` first");

    // stage chains: a lost line's earlier stages are the same language
    let mut line_of: HashMap<String, String> = HashMap::new();
    for l in &list {
        let id = l["id"].as_str().unwrap().to_string();
        let mut cur: usize = id.trim_start_matches("sim-").parse()?;
        line_of.insert(id.clone(), id.clone());
        while h.langs[cur].how == "stage" {
            match h.langs[cur].parent { Some(p) => { cur = p as usize; line_of.insert(format!("sim-{cur}"), id.clone()); } None => break }
        }
    }
    // names left behind, by lost line
    let mut left: HashMap<String, Vec<Value>> = HashMap::new();
    let mut replaced: HashMap<String, Vec<Value>> = HashMap::new();
    let (cl_c, cn_c) = (cl["cities"].as_array().unwrap(), cn["cities"].as_array().unwrap());
    for (ci, cc) in cl_c.iter().enumerate() {
        let Some(nc) = cn_c.get(ci) else { continue };
        let cent: Vec<(i64, String)> = cc["centuries"].as_array().unwrap_or(&vec![]).iter().map(|c| (c["year"].as_i64().unwrap_or(0), c["sim"].as_str().unwrap_or("").to_string())).collect();
        let sim_at = |y: i64, strict: bool| -> Option<&String> { cent.iter().rev().find(|c| if strict { c.0 < y } else { c.0 <= y }).map(|c| &c.1) };
        let names = nc["names"].as_array().cloned().unwrap_or_default();
        let (cname, nation) = (nc["name"].as_str().unwrap_or(""), nc["nation"].as_str().unwrap_or(""));
        for (k, e) in names.iter().enumerate() {
            let y = e["century"].as_i64().unwrap_or(0);
            let how = e["how"].as_str().unwrap_or("");
            let donor = match how { "coined" => sim_at(y, false), "borrowed" => sim_at(y, true), _ => None };
            let Some(donor) = donor else { continue };
            let Some(line) = line_of.get(donor) else { continue };
            let renamed_after = names[k + 1..].iter().find(|x| x["how"] == "renamed");
            let last = names.last().unwrap();
            let rec = json!({
                "city": cname, "nation": nation, "step": how, "century": y,
                "name": e["name"], "ipa": e["ipa"], "meaning": e["meaning"],
                "nameNow": last["name"], "ipaNow": last["ipa"],
                "renamedIn": renamed_after.map(|x| x["century"].clone()),
            });
            if renamed_after.is_some() { replaced.entry(line.clone()).or_default().push(rec); } else { left.entry(line.clone()).or_default().push(rec); }
        }
    }

    // frame cache: dominant faith per polity
    let mut ruling_faith: HashMap<i32, HashMap<u16, u8>> = HashMap::new();
    let faith_at = |y: i32| faith.iter().rev().find(|m| m.year <= y).or(faith.first());

    let out = r.join("data/sim/lost");
    std::fs::create_dir_all(&out)?;
    let mut recs: Vec<Value> = vec![];
    let mut causes: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_century: BTreeMap<i64, usize> = BTreeMap::new();
    let mut by_cause_family: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    let mut with_names = 0usize;
    let mut name_total = 0usize;
    let mut method: BTreeMap<String, usize> = BTreeMap::new();

    for l in &list {
        let sid = l["id"].as_str().unwrap().to_string();
        let id: usize = sid.trim_start_matches("sim-").parse()?;
        let lang = &h.langs[id];
        let died = l["died"].as_i64().unwrap_or(0) as i32;
        let stock = &run.stocks[lang.stock as usize];
        let fam_name: Option<String> = stock.family.map(|f| run.families[f].clone());
        let lname = l["name"].as_str().unwrap_or("").to_string();
        let mut rng = Rng(h64(&sid) ^ 0xA11D);

        // ---- where: its cells in its last century
        let kd = idx.get(&died).copied();
        let kl = kd.and_then(|k| k.checked_sub(1));
        let mut region = json!({});
        let mut cause_id = "unknown".to_string();
        let mut detail = String::new();
        let mut cause_obj = json!({});
        if let (Some(kd), Some(k)) = (kd, kl) {
            let s = &run.snapshots[k];
            let cells: Vec<usize> = (0..land.n).filter(|&i| h.labels[k][i] == id as u32).collect();
            let (mut km, mut sx, mut sy) = (0f64, 0f64, 0f64);
            let (mut x0, mut x1, mut y0, mut y1) = (9999u16, 0u16, 9999u16, 0u16);
            let mut biome: HashMap<u8, f64> = HashMap::new();
            for &i in &cells {
                let a = land.km2[i] as f64;
                km += a; sx += land.x[i] as f64 * a; sy += land.y[i] as f64 * a;
                x0 = x0.min(land.x[i]); x1 = x1.max(land.x[i]); y0 = y0.min(land.y[i]); y1 = y1.max(land.y[i]);
                *biome.entry(land.biome[i]).or_default() += a;
            }
            let (cx, cy) = if km > 0.0 { ((sx / km) as f32, (sy / km) as f32) } else { (lang.x, lang.y) };
            let near = cities.iter().min_by(|a, b| ((a.2 as f32 - cx).powi(2) + (a.3 as f32 - cy).powi(2)).partial_cmp(&((b.2 as f32 - cx).powi(2) + (b.3 as f32 - cy).powi(2))).unwrap());
            let biome_name = biome.iter().max_by(|a, b| a.1.partial_cmp(b.1).unwrap().then(b.0.cmp(a.0))).map(|(b, _)| ["jungle", "savanna", "desert", "steppe", "Mediterranean", "temperate", "continental", "boreal", "tundra", "ice"][(*b as usize).min(9)]).unwrap_or("");
            region = json!({
                "lastKm2": km.round(), "x": cx, "y": cy, "box": [x0, y0, x1, y1],
                "nearestCity": near.map(|c| c.0.clone()), "nation": near.map(|c| c.1.clone()), "climate": biome_name,
                "nearestCityDistanceCells": near.map(|c| (((c.2 as f32 - cx).powi(2) + (c.3 as f32 - cy).powi(2)).sqrt()).round()),
            });

            // ---- why
            let by: Option<usize> = l["endedBy"].as_str().and_then(|b| b.trim_start_matches("sim-").parse().ok());
            let rep_stock = by.map(|b| h.langs[b].stock);
            let frame = fr.frames.iter().rev().find(|f| f.year <= s.year);
            let rf = ruling_faith.entry(frame.map_or(0, |f| f.year)).or_insert_with(|| {
                let mut m: HashMap<u16, HashMap<u8, u32>> = HashMap::new();
                if let (Some(f), Some(fm)) = (frame, faith_at(s.year)) {
                    for i in 0..land.n { let p = f.polity[i]; if p != 0 { *m.entry(p).or_default().entry(fm.faith[i]).or_default() += 1; } }
                }
                m.into_iter().map(|(p, c)| (p, c.into_iter().filter(|(f, _)| *f != 0).max_by_key(|(f, n)| (*n, 255 - *f)).map_or(0, |x| x.0))).collect()
            }).clone();
            let (mut ruled, mut same, mut settled, mut bil, mut shared, mut civ_y) = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
            let mut civs: HashMap<String, f64> = HashMap::new();
            let mut faiths: HashMap<u8, f64> = HashMap::new();
            for &i in &cells {
                let a = land.km2[i] as f64;
                civ_y += s.civ_years[i] as f64 * a;
                if s.settled_years[i] > 0.0 { settled += a; }
                if let Some(rs) = rep_stock { if s.second[i] == rs && s.second_share[i] >= 0.3 { bil += a; } }
                if s.ruler[i] != NONE {
                    ruled += a;
                    if Some(s.ruler[i]) == rep_stock { same += a; }
                    if let Some(f) = frame {
                        let p = f.polity[i];
                        if p != 0 {
                            let pol = &f.polities[p as usize - 1];
                            if pol.kind == Kind::Civ && pol.civ >= 0 { *civs.entry(fr.civs[pol.civ as usize].name.clone()).or_default() += a; }
                            let rfth = rf.get(&p).copied().unwrap_or(0);
                            if rfth != 0 { if let Some(fm) = faith_at(s.year) { if fm.faith[i] == rfth { shared += a; } *faiths.entry(rfth).or_default() += a; } }
                        }
                    }
                }
            }
            let sh = |x: f64| if km > 0.0 { x / km } else { 0.0 };
            let mut top: Vec<(String, f64)> = civs.into_iter().collect();
            top.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
            let rulers: Vec<String> = top.iter().take(2).map(|t| t.0.clone()).collect();
            let rfaith = faiths.iter().max_by(|a, b| a.1.partial_cmp(b.1).unwrap().then(b.0.cmp(a.0))).map(|(f, _)| FAITHS[*f as usize]);
            // successors' share of nobody (for languages with no replacer)
            let nobody = if km > 0.0 { cells.iter().filter(|&&i| h.labels[kd][i] == u32::MAX).map(|&i| land.km2[i] as f64).sum::<f64>() / km } else { 0.0 };
            let pop_then: f64 = cells.iter().map(|&i| s.pop[i] as f64).sum();
            let pop_after: f64 = cells.iter().map(|&i| run.snapshots[kd].pop[i] as f64).sum();
            let ending = l["ending"].as_str().unwrap_or("");
            let replacer_family = rep_stock.map_or(false, |r| run.stocks[r as usize].family.is_some());
            let (cid, text) = if ending.is_empty() {
                ("speakers-gone", "No other speech took its land: its places fell out of the run's count of people. This is the only route to death by loss of speakers in the sim, which has no plague, famine or massacre.".to_string())
            } else if ending.starts_with("replaced") {
                if sh(settled) >= 0.5 { ("settlers", "Settlers from a state's colonising people took the land and their speech replaced the locals' (the sim's settler style S).".to_string()) }
                else if sh(ruled) >= 0.5 && sh(same) >= 0.5 { ("rulers-language", "A state ruled the land and its people's speech spread down to ordinary speakers over generations, by way of a second language first.".to_string()) }
                else if stock.family.is_none() && replacer_family && sh(ruled) < 0.5 { ("farmers", "No state yet: farming people spread in from outside, outgrew the older foragers and their speech went with the numbers.".to_string()) }
                else if sh(ruled) >= 0.5 { ("ruled-by-others", "The land was under a state of another people, yet a neighbouring people's speech spread in instead.".to_string()) }
                else { ("neighbour-spread", "No state: a neighbouring people's speech spread over the land by contact and intermarriage.".to_string()) }
            } else if sh(ruled) >= 0.5 {
                ("state-levelling", "Under a state its dialects were pulled toward the capital's speech until it merged into a kindred language (like Occitan into French).".to_string())
            } else {
                ("chain-levelling", "No state: it was one stretch of a dialect chain and neighbouring dialects levelled into a kindred language.".to_string())
            };
            cause_id = cid.to_string();
            detail = text;
            cause_obj = json!({
                "rulersLast": rulers, "rulingFaith": rfaith,
                "shares": {"ruled": (sh(ruled)*100.0).round()/100.0, "rulerSpeechIsReplacer": (sh(same)*100.0).round()/100.0, "settled": (sh(settled)*100.0).round()/100.0,
                           "replacerAlreadySpoken": (sh(bil)*100.0).round()/100.0, "sharedFaithWithRulers": (sh(shared)*100.0).round()/100.0, "landEmptied": (nobody*100.0).round()/100.0},
                "meanYearsUnderStates": if km > 0.0 { (civ_y / km).round() } else { 0.0 },
                "populationRatioNextCentury": if pop_then > 0.0 { (pop_after / pop_then * 100.0).round() / 100.0 } else { 0.0 },
                "faithHelped": ruled > 0.0 && sh(shared) >= 0.5 && cid != "state-levelling" && cid != "chain-levelling",
            });
        }
        *causes.entry(cause_id.clone()).or_default() += 1;
        *by_century.entry((died as i64).div_euclid(1000) * 1000).or_default() += 1;
        *by_cause_family.entry(cause_id.clone()).or_default().entry(fam_name.clone().unwrap_or("older peoples".into())).or_default() += 1;

        // ---- words
        let mid = (lang.born + died) / 2;
        let mut rel: Option<(&(String, String, Vec<String>, String), i32)> = None;
        if let Some(root_id) = fam_name.as_ref().and_then(|f| ch.family_root.get(f)) {
            let mut best: Option<(i32, u64, usize)> = None;
            for (k, v) in views.langs.iter().enumerate() {
                if &v.1 != root_id || v.2.len() < 207 { continue; }
                let Some(&ci) = ch.index.get(&v.0) else { continue };
                let c = &ch.langs[ci];
                if c.generated { continue; }
                let end = c.died.unwrap_or(1765);
                let d = if mid < c.born { c.born - mid } else if mid > end { mid - end } else { 0 };
                let key = (d, h64(&format!("{sid}{}", v.0)), k);
                if best.map_or(true, |b| (key.0, key.1) < (b.0, b.1)) { best = Some(key); }
            }
            if let Some((d, _, k)) = best { rel = Some((&views.langs[k], d)); }
        }
        let (mut words, mut applied, order, relname, meth): (Vec<(String, String)>, Vec<Value>, String, Option<String>, &str);
        if let Some((rv, dist)) = rel {
            let mut ws: Vec<Vec<String>> = GLOSSES.iter().map(|g| seg(&rv.2[views.gloss_ix[*g]])).collect();
            let n = 3 + ((dist / 400).min(4) as usize);
            let mut order_ix: Vec<usize> = (0..CHANGES.len()).collect();
            for i in (1..order_ix.len()).rev() { let j = rng.below(i + 1); order_ix.swap(i, j); }
            applied = vec![];
            for &ci in &order_ix {
                if applied.len() >= n { break; }
                let new: Vec<Vec<String>> = ws.iter().map(|w| (CHANGES[ci].3)(w)).collect();
                let changed = new.iter().zip(&ws).filter(|(a, b)| a != b).count();
                if changed >= 2 {
                    ws = new;
                    applied.push(json!({"change": CHANGES[ci].0, "what": CHANGES[ci].1, "attested": CHANGES[ci].2, "wordsChanged": changed}));
                }
            }
            words = ws.iter().map(|w| { let p: String = w.concat(); (p.clone(), romanise(&p)) }).collect();
            order = if rv.3.is_empty() { "SOV".into() } else { rv.3.clone() };
            relname = Some(ch.langs[ch.index[&rv.0]].name.clone());
            meth = "family: chart relative's words plus sound changes of its own";
        } else {
            let (ws, cons, vows) = invented_words(&mut rng);
            words = ws.iter().map(|w| (w.clone(), romanise(w))).collect();
            applied = vec![json!({"change": "own inventory", "what": format!("{} consonants ({}) and {} vowels, CV(C) syllables", cons.len(), cons.join(" "), vows.len()), "attested": "Maddieson 2013 (WALS 1A, 2A, 12A)", "wordsChanged": 0})];
            let r81 = rng.below(1200);
            order = if r81 < 565 { "SOV" } else if r81 < 1053 { "SVO" } else if r81 < 1148 { "VSO" } else { "VOS" }.to_string();
            relname = None;
            meth = "older people: invented from its own sound inventory, no ancestry on the chart";
        }
        *method.entry(meth.to_string()).or_default() += 1;
        let word_of = |g: &str| -> &(String, String) { &words[GLOSSES.iter().position(|x| *x == g).unwrap()] };

        // ---- one sentence
        let subj = ["woman", "man (human)", "child", "dog"][rng.below(4)];
        let (verb, obj, en_v) = [("drink", "water", "drinks"), ("eat", "fish", "eats"), ("see", "mountain", "sees"), ("see", "river", "sees"), ("see", "fire", "sees")][rng.below(5)];
        let en_s = if subj == "man (human)" { "man" } else { subj };
        let slot = |c: char| match c { 'S' => subj, 'V' => verb, _ => obj };
        let ord: Vec<char> = order.chars().filter(|c| "SVO".contains(*c)).collect();
        let ord = if ord.len() == 3 { ord } else { vec!['S', 'V', 'O'] };
        let toks: Vec<(String, String, String)> = ord.iter().map(|&c| { let g = slot(c); let w = word_of(g); (w.1.clone(), w.0.clone(), g.to_string()) }).collect();
        let sentence = json!({
            "order": ord.iter().collect::<String>(),
            "text": toks.iter().map(|t| t.0.clone()).collect::<Vec<_>>().join(" "),
            "ipa": toks.iter().map(|t| t.1.clone()).collect::<Vec<_>>().join(" "),
            "gloss": toks.iter().map(|t| t.2.clone()).collect::<Vec<_>>().join(" "),
            "translation": format!("The {en_s} {en_v} the {obj}.").replace("the water", "water").replace("the fire", "the fire"),
            "note": "bare stems: no endings or articles are modelled for these languages",
        });

        // ---- names
        let lf = left.remove(&sid).unwrap_or_default();
        let rp = replaced.remove(&sid).unwrap_or_default();
        if !lf.is_empty() || !rp.is_empty() { with_names += 1; }
        name_total += lf.len();

        let rec = json!({
            "id": sid, "name": lname, "family": fam_name, "people": l["people"],
            "born": lang.born, "died": died, "lineBegan": l["lineBegan"], "peakKm2": l["peakKm2"], "peakYear": l["peakYear"], "peakSpeakers": l["peakSpeakers"],
            "region": region,
            "death": {"cause": cause_id, "century": died, "endedBy": l["endedByName"], "ending": l["ending"], "detail": detail, "record": cause_obj},
            "lexicon": {"method": meth, "relative": relname, "soundChanges": applied,
                        "words": GLOSSES.iter().zip(&words).map(|(g, w)| json!({"gloss": g, "ipa": w.0, "text": w.1})).collect::<Vec<_>>()},
            "sentence": sentence,
            "placeNames": {"left": lf, "replaced": rp},
        });
        std::fs::write(out.join(format!("{sid}.json")), serde_json::to_string(&rec)?)?;
        recs.push(rec);
    }

    // ---- summary
    let n = recs.len();
    let labels: BTreeMap<&str, &str> = [
        ("rulers-language", "Rulers' language spread"), ("settlers", "Settlers replaced the locals"), ("farmers", "Farmers outgrew foragers"),
        ("neighbour-spread", "Neighbour's speech spread (no state)"), ("ruled-by-others", "Neighbour's speech spread under another state"),
        ("state-levelling", "Levelled toward a state's standard"), ("chain-levelling", "Levelled in a dialect chain"),
        ("speakers-gone", "Speakers gone"), ("unknown", "Unknown"),
    ].into_iter().collect();
    let faith_helped = recs.iter().filter(|r| r["death"]["record"]["faithHelped"] == true).count();
    let summary = json!({
        "_readme": "Lost languages of the steered run, with why each died. Causes come from the run's own record at each language's last century (see sim/src/lost.rs). The sim has no plague, famine or massacre, so no language is recorded as dying of one.",
        "count": n, "byCause": causes, "labels": labels, "byMillennium": by_century, "wordMethod": method,
        "faithHelpedAmongReplaced": faith_helped, "languagesWithNamesLeft": with_names, "namesLeft": name_total,
        "earth": "Most Earth language death is gradual shift to a dominant language: speakers live on but children stop learning it (Campbell & Muntzel 1989; Crystal 2000; Nettle & Romaine 2000). Death by loss of speakers (epidemic, genocide: Tasmanian, Taino) is the minority; the sim models only shift, so 'speakers gone' is the only analogue.",
        "byFamily": by_cause_family,
    });
    std::fs::write(out.join("summary.json"), serde_json::to_string_pretty(&summary)?)?;

    // a compact list for the tree app (js/lost-overlay.js): one row per language
    let idx_rows: Vec<Value> = recs.iter().map(|r| json!([r["id"], r["name"], r["family"].as_str().unwrap_or(""), r["born"], r["died"], r["death"]["cause"], r["region"]["nearestCity"], r["region"]["nation"], r["peakKm2"]])).collect();
    std::fs::write(out.join("index.json"), serde_json::to_string(&json!({"_cols": ["id","name","family","born","died","cause","nearestCity","nation","peakKm2"], "labels": labels, "rows": idx_rows}))?)?;
    chart_png(&out.join("causes.png"), &causes, &labels, n)?;
    html(&out.join("index.html"), &recs, &summary, &labels)?;
    eprintln!("lost: {n} languages; causes {:?}; {with_names} with names left ({name_total} names)", causes);
    Ok(())
}

fn chart_png(path: &std::path::Path, causes: &BTreeMap<String, usize>, labels: &BTreeMap<&str, &str>, n: usize) -> Result<()> {
    use image::{Rgb, RgbImage};
    let mut rows: Vec<(&String, &usize)> = causes.iter().collect();
    rows.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let (w, hh) = (1100u32, 150 + rows.len() as u32 * 56);
    let mut img = RgbImage::from_pixel(w, hh, Rgb([250, 248, 243]));
    let Some(f) = crate::render::font() else { img.save(path)?; return Ok(()); };
    crate::render::text(&mut img, &f, 24, 18, 28.0, &format!("Why {n} small languages died (steered run, Andah sim)"), [40, 40, 40]);
    crate::render::text(&mut img, &f, 24, 56, 16.0, "Counts by what the run's own record shows at each language's last century. Earth: mostly shift, not loss of speakers.", [100, 100, 100]);
    let max = *rows.first().map(|r| r.1).unwrap_or(&1) as f32;
    for (k, (c, &v)) in rows.iter().enumerate() {
        let y = 110 + k as i32 * 56;
        crate::render::text(&mut img, &f, 24, y + 6, 18.0, labels.get(c.as_str()).copied().unwrap_or(c.as_str()), [40, 40, 40]);
        let bw = (v as f32 / max * 420.0).max(2.0) as i32;
        let col = [[31u8, 119, 180], [255, 127, 14], [44, 160, 44], [148, 103, 189], [140, 86, 75], [23, 190, 207], [127, 127, 127], [214, 39, 40]][k % 8];
        imageproc::drawing::draw_filled_rect_mut(&mut img, imageproc::rect::Rect::at(430, y).of_size(bw as u32, 34), Rgb(col));
        crate::render::text(&mut img, &f, 440 + bw, y + 6, 18.0, &format!("{v} ({:.0}%)", v as f32 * 100.0 / n as f32), [40, 40, 40]);
    }
    img.save(path)?;
    Ok(())
}

fn html(path: &std::path::Path, recs: &[Value], sum: &Value, labels: &BTreeMap<&str, &str>) -> Result<()> {
    let mut s = String::new();
    s.push_str("<!doctype html><meta charset=utf-8><title>Lost languages of Andah</title><style>body{font:15px/1.45 Segoe UI,sans-serif;max-width:980px;margin:2em auto;padding:0 1em;color:#222}details{border-bottom:1px solid #ddd;padding:.3em 0}summary{cursor:pointer}.m{color:#666;font-size:13px}table{border-collapse:collapse}td,th{padding:2px 10px;text-align:left}.w{columns:3;font-size:13px}.w span{display:block}code{background:#f3efe6;padding:0 3px}input,select{font:inherit;margin-right:8px}</style>");
    s.push_str("<h1>Lost languages of Andah</h1><p>Small languages the steered simulation invented, that died leaving no living descendant. Words are made from the nearest chart relative with sound changes of their own (or, for older peoples, an invented inventory), not derived by the word engine. Why each died is read from the run's record; the sim has no plague or famine. Names left behind are canon cities only (canon has no regions or rivers).</p>");
    s.push_str("<img src=causes.png style='max-width:100%'><h2>Causes</h2><table>");
    let mut rows: Vec<(String, u64)> = sum["byCause"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_u64().unwrap())).collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1));
    for (k, v) in &rows { s.push_str(&format!("<tr><td>{}</td><td>{}</td><td>{:.1}%</td></tr>", esc(labels.get(k.as_str()).copied().unwrap_or(k)), v, *v as f64 * 100.0 / recs.len() as f64)); }
    s.push_str(&format!("</table><p class=m>{}</p><p class=m>Names left behind: {} names in {} languages' old land. Earth: Krahe 1964 (Old European hydronymy), Coates &amp; Breeze 2000 (Celtic river names in England).</p>", esc(sum["earth"].as_str().unwrap()), sum["namesLeft"], sum["languagesWithNamesLeft"]));
    s.push_str("<h2>All languages</h2><p><input id=q placeholder='filter by name, family, place'><select id=c><option value=''>any cause</option>");
    for (k, _) in &rows { s.push_str(&format!("<option value='{k}'>{}</option>", esc(labels.get(k.as_str()).copied().unwrap_or(k)))); }
    s.push_str("</select><span id=n class=m></span></p><div id=l>");
    for r in recs {
        let g = |p: &Value| p.as_str().unwrap_or("").to_string();
        let fam = r["family"].as_str().map(|s| s.to_string()).or_else(|| r["people"].as_str().map(|p| format!("older people ({p})"))).unwrap_or_default();
        let reg = &r["region"];
        let sen = &r["sentence"];
        s.push_str(&format!("<details data-c='{}' data-t='{}'><summary><b>{}</b> <span class=m>{} &middot; {} to {} &middot; near {} ({}) &middot; {}</span></summary>",
            g(&r["death"]["cause"]), esc(&format!("{} {} {} {}", g(&r["name"]), fam, g(&reg["nearestCity"]), g(&reg["nation"])).to_lowercase()),
            esc(&g(&r["name"])), esc(&fam), yl(r["born"].as_i64().unwrap_or(0)), yl(r["died"].as_i64().unwrap_or(0)), esc(&g(&reg["nearestCity"])), esc(&g(&reg["nation"])),
            esc(labels.get(r["death"]["cause"].as_str().unwrap_or("")).copied().unwrap_or(""))));
        s.push_str(&format!("<p>Spoken near ({}, {}) on the grid, {} climate, peak {} km&sup2; in {}. {} {}</p>", reg["x"].as_f64().unwrap_or(0.0).round(), reg["y"].as_f64().unwrap_or(0.0).round(), esc(&g(&reg["climate"])), r["peakKm2"], yl(r["peakYear"].as_i64().unwrap_or(0)), esc(&g(&r["death"]["detail"])),
            if r["death"]["endedBy"].is_null() { String::new() } else { format!("Taken over by {}.", esc(&g(&r["death"]["endedBy"]))) }));
        if let Some(rl) = r["death"]["record"]["rulersLast"].as_array() { if !rl.is_empty() { s.push_str(&format!("<p class=m>Rulers' civilisation in its last century: {}{}.</p>", esc(&rl.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")), if r["death"]["record"]["faithHelped"] == true { format!("; shared faith ({}) hastened the shift", esc(&g(&r["death"]["record"]["rulingFaith"]))) } else { String::new() })); } }
        s.push_str(&format!("<p><b>Sentence</b> ({}): <i>{}</i> /{}/ = {} &mdash; &ldquo;{}&rdquo;</p>", g(&sen["order"]), esc(&g(&sen["text"])), esc(&g(&sen["ipa"])), esc(&g(&sen["gloss"])), esc(&g(&sen["translation"]))));
        s.push_str(&format!("<p class=m>Words: {}{}. Changes: {}</p><div class=w>", esc(&g(&r["lexicon"]["method"])), r["lexicon"]["relative"].as_str().map(|x| format!(" ({})", esc(x))).unwrap_or_default(),
            esc(&r["lexicon"]["soundChanges"].as_array().unwrap().iter().map(|c| format!("{} ({})", g(&c["change"]), g(&c["attested"]))).collect::<Vec<_>>().join("; "))));
        for w in r["lexicon"]["words"].as_array().unwrap() { s.push_str(&format!("<span>{} <b>{}</b> /{}/</span>", esc(&g(&w["gloss"])), esc(&g(&w["text"])), esc(&g(&w["ipa"])))); }
        s.push_str("</div>");
        let lf = r["placeNames"]["left"].as_array().unwrap();
        if lf.is_empty() { s.push_str("<p class=m>No canon city still carries a name from it.</p>"); } else {
            s.push_str("<p><b>Names left behind</b></p><ul>");
            for c in lf { s.push_str(&format!("<li>{} ({}): {} in {} &rarr; now {}{}</li>", esc(&g(&c["city"])), esc(&g(&c["nation"])), if c["step"] == "coined" { "coined" } else { "taken over" }, yl(c["century"].as_i64().unwrap_or(0)), esc(&g(&c["nameNow"])), if c["meaning"].is_null() { String::new() } else { format!(" (&ldquo;{}&rdquo;)", esc(&g(&c["meaning"]))) })); }
            s.push_str("</ul>");
        }
        s.push_str("</details>");
    }
    s.push_str("</div><script>const q=document.getElementById('q'),c=document.getElementById('c'),n=document.getElementById('n'),ds=[...document.querySelectorAll('#l details')];function f(){const t=q.value.toLowerCase();let k=0;for(const d of ds){const ok=(!c.value||d.dataset.c===c.value)&&(!t||d.dataset.t.includes(t));d.style.display=ok?'':'none';if(ok)k++}n.textContent=k+' shown'}q.oninput=c.onchange=f;f()</script>");
    std::fs::write(path, s)?;
    Ok(())
}
