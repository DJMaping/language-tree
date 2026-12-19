//! A language as the translator reads it: the exported entries, paradigm cells and syntax
//! (scripts/translator-export.mjs), and the few helpers that act on forms made at render time:
//! repairHiatus, absorbGlides, inflect (js/engine/text/sentence.js), reduce.
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub type Form = Vec<u32>;

#[derive(Clone, Debug, Default)]
pub struct Seg {
    pub ipa: String, pub typ: char, pub sp: String, pub h: i64, pub r: bool, pub b: i64, pub st: i64, pub so: i64,
    pub pl: String, pub pal: bool, pub lab: bool, pub asp: bool, pub lg: i64,
}

#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub id: String, pub gloss: String, pub pos: String, pub form: Form, pub ipa: String, pub sp: Option<String>,
    pub core: bool, pub retired: bool, pub paradigm: bool, pub class: Option<String>, pub article: Option<String>, pub mood: Option<String>,
    pub bound: Option<String>, pub classifier: Option<String>, pub domain: Option<String>, pub gender: Option<String>,
    pub incorp: Option<(String, String)>, pub derived_from: Option<(String, String)>, pub clf: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Class { pub pos: String, pub members: f64, pub exemplar_id: String, pub cells: Vec<(String, Form)>, pub cell_ix: HashMap<String, usize> }
impl Class {
    pub fn cell(&self, name: &str) -> Option<&Form> { self.cell_ix.get(name).map(|&i| &self.cells[i].1) }
    pub fn has(&self, name: &str) -> bool { self.cell_ix.contains_key(name) }
}

#[derive(Clone, Debug, Default)]
pub struct Month { pub missing: bool, pub meaning: String, pub form: Form, pub ipa: String }

#[derive(Clone, Debug, Default)]
pub struct Term { pub term: String, pub coding: String, pub marker: Option<String>, pub position: Option<String>, pub by_contrast: bool, pub slot: Option<String> }

#[derive(Clone, Debug, Default)]
pub struct ClfSys { pub use_: String, pub bound: bool, pub order: String, pub with_dem: bool, pub definite: bool }

#[derive(Clone, Debug, Default)]
pub struct Polite { pub person: String }
#[derive(Clone, Debug, Default)]
pub struct SubjectCl { pub stage: String, pub host: String }

pub struct Lang {
    pub lang_id: String,
    pub segs: Vec<Seg>,
    pub entries: Vec<Rc<Entry>>,
    pub by_id: HashMap<String, usize>,
    /// entry indices by gloss, in entry order
    pub by_gloss: HashMap<String, Vec<usize>>,
    pub classes: Vec<(String, Class)>,
    pub class_ix: HashMap<String, usize>,
    pub cats: Value,
    pub syntax: Value,
    pub diphthongs: HashSet<String>,
    pub long_vowels: bool,
    pub months: Vec<Month>,
    pub clf_words: HashMap<String, String>,
    pub rich: bool,
    pub rng_rel: (f64, f64),
    pub rng_comp: f64,
    pub jg: u32, pub wg: u32, pub trill: u32,
    // categories, read once
    pub tenses: HashSet<String>,
    pub numbers: Vec<String>,
    pub erg: bool,
    pub clf_sys: Option<ClfSys>,
    pub clf_classes: Vec<String>,
    pub art_def: Option<String>, pub art_indef: Option<String>,
    pub genders: Vec<String>,
    pub definite_cat: bool,
    pub clusivity: bool,
    pub polite: Option<Polite>,
    pub subj_cl: Option<SubjectCl>,
    pub cases_len: usize,
    pub personpos_prefix: bool,
    pub noun_class_prefix: bool,
    pub agreement_abs: bool,
    // caches
    pub coined: RefCell<HashMap<String, Option<Rc<Entry>>>>,
    pub shapes: RefCell<HashMap<String, Option<(bool, Form)>>>,
    pub rel_strategy: RefCell<Option<RelHow>>,
    pub comp_strategy: RefCell<Option<CompHow>>,
}

#[derive(Clone, Debug, Default)]
pub struct RelHow { pub before: bool, pub marker: Option<String>, pub resumptive: bool }
#[derive(Clone, Debug, Default)]
pub struct CompHow { pub final_: bool, pub word: Option<String> }

fn s(v: &Value) -> String { v.as_str().unwrap_or("").to_string() }
fn os(v: &Value) -> Option<String> { v.as_str().map(|x| x.to_string()) }
fn truthy(v: &Value) -> bool { !(v.is_null() || v == &Value::Bool(false) || v.as_str() == Some("") || v.as_f64() == Some(0.0)) }
fn form_of(v: &Value) -> Form { v.as_array().map(|a| a.iter().map(|x| x.as_u64().unwrap() as u32).collect()).unwrap_or_default() }
fn strs(v: &Value) -> Vec<String> { v.as_array().map(|a| a.iter().map(s).collect()).unwrap_or_default() }

impl Lang {
    pub fn load(path: &str) -> Lang {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let v: Value = serde_json::from_str(&text).unwrap();
        let segs: Vec<Seg> = v["segs"].as_array().unwrap().iter().map(|x| Seg {
            ipa: s(&x["i"]), typ: s(&x["t"]).chars().next().unwrap_or('C'), sp: s(&x["s"]), h: x["h"].as_i64().unwrap_or(0), r: truthy(&x["r"]), b: x["b"].as_i64().unwrap_or(0),
            st: x["st"].as_i64().unwrap_or(0), so: x["so"].as_i64().unwrap_or(1), pl: x["pl"].as_str().unwrap_or("").to_string(), pal: truthy(&x["pal"]), lab: truthy(&x["lab"]), asp: truthy(&x["asp"]), lg: x["lg"].as_i64().unwrap_or(-1),
        }).collect();
        let entries: Vec<Rc<Entry>> = v["entries"].as_array().unwrap().iter().map(|x| Rc::new(Entry {
            id: s(&x["id"]), gloss: s(&x["gloss"]), pos: s(&x["pos"]), form: form_of(&x["form"]), ipa: s(&x["ipa"]), sp: os(&x["sp"]),
            core: truthy(&x["core"]), retired: truthy(&x["retired"]), paradigm: truthy(&x["paradigm"]), class: os(&x["class"]).or_else(|| x["class"].as_i64().map(|n| n.to_string())),
            article: os(&x["article"]), mood: os(&x["mood"]), bound: os(&x["bound"]), classifier: os(&x["classifier"]), domain: os(&x["domain"]), gender: os(&x["gender"]),
            incorp: if x["incorp"].is_object() { Some((s(&x["incorp"]["head"]), s(&x["incorp"]["modifier"]))) } else { None },
            derived_from: if x["derivedFrom"].is_object() { Some((s(&x["derivedFrom"]["affix"]), s(&x["derivedFrom"]["base"]))) } else { None },
            clf: os(&x["clf"]),
        })).collect();
        let mut by_id = HashMap::new();
        let mut by_gloss: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, e) in entries.iter().enumerate() { by_id.entry(e.id.clone()).or_insert(i); by_gloss.entry(e.gloss.clone()).or_default().push(i); }
        let mut classes = vec![]; let mut class_ix = HashMap::new();
        for (k, c) in v["classes"].as_object().unwrap().iter() {
            let cells: Vec<(String, Form)> = c["cells"].as_object().unwrap().iter().map(|(n, f)| (n.clone(), form_of(f))).collect();
            let cell_ix = cells.iter().enumerate().map(|(i, (n, _))| (n.clone(), i)).collect();
            class_ix.insert(k.clone(), classes.len());
            classes.push((k.clone(), Class { pos: s(&c["pos"]), members: c["members"].as_f64().unwrap_or(0.0), exemplar_id: s(&c["exemplarId"]), cells, cell_ix }));
        }
        let cats = v["categories"].clone();
        let syntax = v["syntax"].clone();
        let months = v["months"].as_array().unwrap().iter().map(|m| if truthy(&m["missing"]) { Month { missing: true, ..Default::default() } } else {
            Month { missing: false, meaning: s(&m["meaning"]), form: form_of(&m["form"]), ipa: s(&m["ipa"]) } }).collect();
        let clf_words = v["clfWords"].as_object().map(|o| o.iter().map(|(k, x)| (k.clone(), s(x))).collect()).unwrap_or_default();
        let clf_sys = if cats["classifiers"].is_object() { let c = &cats["classifiers"]; Some(ClfSys { use_: s(&c["use"]), bound: truthy(&c["bound"]), order: s(&c["order"]), with_dem: truthy(&c["withDem"]), definite: truthy(&c["definite"]) }) } else { None };
        let polite = if cats["pronouns"]["polite"].is_object() { Some(Polite { person: s(&cats["pronouns"]["polite"]["person"]) }) } else { None };
        let subj_cl = if cats["pronouns"]["subject"].is_object() { Some(SubjectCl { stage: s(&cats["pronouns"]["subject"]["stage"]), host: s(&cats["pronouns"]["subject"]["host"]) }) } else { None };
        let numbers = if cats["numbers"].is_array() { strs(&cats["numbers"]) } else { vec!["SG".to_string()] };
        Lang {
            lang_id: s(&v["langId"]), segs, entries, by_id, by_gloss, classes, class_ix,
            diphthongs: strs(&v["pt"]["diphthongs"]).into_iter().collect(), long_vowels: truthy(&v["pt"]["longVowels"]),
            months, clf_words, rich: truthy(&v["rich"]),
            rng_rel: (v["rng"]["relative"][0].as_f64().unwrap(), v["rng"]["relative"][1].as_f64().unwrap()), rng_comp: v["rng"]["complementiser"].as_f64().unwrap(),
            jg: v["aux"]["j"].as_u64().unwrap() as u32, wg: v["aux"]["w"].as_u64().unwrap() as u32, trill: v["aux"]["trill"].as_u64().unwrap() as u32,
            tenses: strs(&cats["tenses"]).into_iter().collect(), numbers, erg: cats["alignment"].as_str() == Some("erg-abs"),
            clf_classes: strs(&cats["classifiers"]["classes"]), clf_sys,
            art_def: os(&cats["articles"]["definite"]), art_indef: os(&cats["articles"]["indefinite"]),
            genders: strs(&cats["genders"]), definite_cat: truthy(&cats["definite"]), clusivity: truthy(&cats["pronouns"]["clusivity"]),
            polite, subj_cl, cases_len: cats["cases"].as_array().map(|a| a.len()).unwrap_or(0),
            personpos_prefix: cats["personPosition"].as_str() == Some("prefix"), noun_class_prefix: truthy(&cats["nounClassPrefix"]), agreement_abs: cats["agreement"].as_str() == Some("absolutive"),
            cats, syntax,
            coined: RefCell::new(HashMap::new()), shapes: RefCell::new(HashMap::new()), rel_strategy: RefCell::new(None), comp_strategy: RefCell::new(None),
        }
    }

    pub fn syn(&self, key: &str) -> String { self.syntax[key].as_str().unwrap_or("").to_string() }
    /// syntax/parameters.js orderOf: a mixed parameter reads as its `<key>Was` or the correlate's VO value.
    pub fn order_of(&self, key: &str) -> String {
        let v = self.syn(key);
        if v == "mixed" {
            let was = self.syn(&format!("{key}Was"));
            if !was.is_empty() { return was; }
            return correlate_vo(key).to_string();
        }
        v
    }
    pub fn seg(&self, i: u32) -> &Seg { &self.segs[i as usize] }
    pub fn ipa_of(&self, f: &Form) -> String { f.iter().map(|&i| self.segs[i as usize].ipa.as_str()).collect() }
    pub fn spell(&self, f: &Form) -> String { f.iter().map(|&i| self.segs[i as usize].sp.as_str()).collect() }
    pub fn is_v(&self, i: u32) -> bool { self.segs[i as usize].typ == 'V' }

    pub fn absorb_glides(&self, segs: &Form) -> Form {
        let mut out: Form = vec![];
        for i in 0..segs.len() {
            let b = segs[i];
            if let Some(&a) = out.last() {
                let (sa, sb) = (self.seg(a), self.seg(b));
                if sa.typ == 'C' && sb.typ == 'C' {
                    let j = sb.ipa == "j" && (sa.pal || sa.pl == "palatal" || sa.pl == "alveolopalatal");
                    let w = sb.ipa == "w" && (sa.lab || sa.pl == "labiovelar");
                    let geminate = sa.ipa == sb.ipa && i >= 2 && self.is_v(segs[i - 2]) && i + 1 < segs.len() && self.is_v(segs[i + 1]);
                    if (j || w) && !geminate { continue; }
                    if sb.ipa == "h" && sa.asp { continue; }
                    let rhotic = |x: &Seg| x.ipa == "\u{27e}" || x.ipa == "r";
                    if rhotic(sa) && rhotic(sb) && (sa.ipa == "\u{27e}" || sb.ipa == "\u{27e}") { let n = out.len(); out[n - 1] = self.trill; continue; }
                }
            }
            out.push(b);
        }
        out
    }

    pub fn repair_hiatus(&self, segments: &Form) -> Form {
        let mut out = self.absorb_glides(segments);
        let pair = |a: u32, b: u32| format!("{}{}", self.seg(a).ipa, self.seg(b).ipa);
        if out.len() >= 2 && out.iter().all(|&x| self.is_v(x)) && !(out.len() == 2 && self.diphthongs.contains(&pair(out[0], out[1]))) {
            let a = self.seg(out[0]);
            let mut r = vec![out[0], if a.r || a.b == 3 { self.wg } else { self.jg }];
            r.extend_from_slice(&out[1..]);
            return r;
        }
        for _pass in 0..4 {
            let mut changed = false;
            let mut next: Form = vec![];
            let mut i = 0;
            while i < out.len() {
                let a = out[i];
                let b = out.get(i + 1).copied();
                let Some(b) = b else { next.push(a); i += 1; continue };
                if !self.is_v(a) || !self.is_v(b) || self.diphthongs.contains(&pair(a, b)) { next.push(a); i += 1; continue; }
                let (sa, sb) = (self.seg(a), self.seg(b));
                if sa.ipa == sb.ipa {
                    next.push(if self.long_vowels { sa.lg as u32 } else { a });
                    i += 1;
                } else if sa.h <= 1 {
                    next.push(if sa.r || sa.b == 3 { self.wg } else { self.jg });
                } else {
                    let drop_first = !(sa.st != 0 && sb.st == 0);
                    next.push(if drop_first { b } else { a });
                    i += 1;
                }
                changed = true;
                i += 1;
            }
            out = next;
            if !changed { break; }
        }
        out
    }

    pub fn reduce(&self, form: &Form, position: &str) -> Form {
        let n = form.len();
        let keep = if n <= 2 { n } else { std::cmp::max(2, ((n as f64) / 2.0).round() as usize) };
        let cut: Form = if position == "suffix" { form[n - keep..].to_vec() } else { form[..keep].to_vec() };
        let has_vowel = cut.iter().any(|&p| self.is_v(p));
        if has_vowel || n <= 2 { return cut; }
        if position == "suffix" {
            match form.iter().rposition(|&p| self.is_v(p)) { Some(i) => form[i..].to_vec(), None => cut }
        } else {
            match form.iter().position(|&p| self.is_v(p)) { Some(i) => form[..i + 1].to_vec(), None => cut }
        }
    }

    // ---- paradigm.js splitting ----
    fn split_around(&self, stem: &Form, form: Option<&Form>, exact: bool) -> (Form, Form, bool) {
        let Some(form) = form else { return (vec![], vec![], false) };
        if stem.is_empty() || form.is_empty() { return (vec![], form.clone(), false); }
        let ipa = |i: u32| &self.segs[i as usize].ipa;
        let mut p = 0;
        while p < stem.len() && p < form.len() && ipa(stem[p]) == ipa(form[p]) { p += 1; }
        if p == stem.len() { return (vec![], form[p..].to_vec(), true); }
        let (m, n) = (stem.len(), form.len());
        let mut d_prev: Vec<i64> = vec![0; n + 1];
        let mut s_prev: Vec<i64> = (0..=n as i64).collect();
        for i in 1..=m {
            let mut d = vec![i as i64];
            let mut sv = vec![0i64];
            for j in 1..=n {
                let sub = d_prev[j - 1] + if ipa(stem[i - 1]) == ipa(form[j - 1]) { 0 } else { 1 };
                let del = d_prev[j] + 1;
                let ins = d[j - 1] + 1;
                if sub <= del && sub <= ins { d.push(sub); sv.push(s_prev[j - 1]); }
                else if del <= ins { d.push(del); sv.push(s_prev[j]); }
                else { d.push(ins); sv.push(sv[j - 1]); }
            }
            d_prev = d; s_prev = sv;
        }
        let mut best: Option<(i64, i64, i64)> = None; // cost, start, end
        for j in 1..=n {
            let cand = (d_prev[j], s_prev[j], j as i64);
            match best {
                None => best = Some(cand),
                Some(b) => {
                    if cand.0 < b.0 || (cand.0 == b.0 && ((cand.2 - cand.1 - m as i64).abs() < (b.2 - b.1 - m as i64).abs())) { best = Some(cand); }
                }
            }
        }
        let limit = if exact { 0 } else { (m / 3) as i64 };
        match best {
            Some(b) if b.0 <= limit => (form[..b.1 as usize].to_vec(), form[b.2 as usize..].to_vec(), true),
            _ => (vec![], form[p..].to_vec(), false),
        }
    }

    fn shared_suffix(&self, a: &Form, b: &Form) -> usize {
        let mut i = 0;
        while i < a.len() && i < b.len() && self.seg(a[a.len() - 1 - i]).ipa == self.seg(b[b.len() - 1 - i]).ipa { i += 1; }
        i
    }

    fn paradigm_split(&self, cls: &Class, cell: &str) -> Option<(Form, Form)> {
        let form = cls.cell(cell)?;
        if form.is_empty() { return None; }
        let right_of = |slot: &str, f: &Form| -> Option<Form> {
            let fi = self.ipa_of(f);
            let mut others: Vec<usize> = cls.cells.iter().filter(|(k, x)| slot_of(k) == slot && !x.is_empty() && self.ipa_of(x) != fi).map(|(_, x)| self.shared_suffix(f, x)).collect();
            if others.is_empty() { return None; }
            others.sort_by(|a, b| b.cmp(a));
            let k = others[std::cmp::max(0, ((others.len() as f64) * 0.6).ceil() as isize - 1) as usize];
            if k > 0 { Some(f[f.len() - std::cmp::min(k, f.len())..].to_vec()) } else { None }
        };
        let slot = slot_of(cell);
        let right = right_of(slot, form)?;
        let pre: Form = form[..form.len() - right.len()].to_vec();
        let other = cls.cells.iter().find(|(k, x)| slot_of(k) != slot && !is_mood_cell(k) && !x.is_empty());
        let other_right = other.and_then(|(k, x)| right_of(slot_of(k), x));
        let Some(other_right) = other_right else { return Some((pre, vec![])) };
        let mut i = 0;
        while i < right.len() && i < other_right.len() && self.seg(right[i]).ipa == self.seg(other_right[i]).ipa { i += 1; }
        let j = self.shared_suffix(&right, &other_right);
        if j > i { let mut p = pre; p.extend_from_slice(&right[..right.len() - j]); return Some((p, vec![])); }
        Some((pre, if i > 0 { right[i..].to_vec() } else { vec![] }))
    }

    fn split_form(&self, stem: &Form, cls: &Class, cell: &str) -> Option<(Form, Form)> {
        let form = cls.cell(cell);
        let a = self.split_around(stem, form, true);
        if a.2 { return Some((a.0, a.1)); }
        if let Some(p) = self.paradigm_split(cls, cell) { return Some(p); }
        let t = self.split_around(stem, form, false);
        if t.2 { Some((t.0, t.1)) } else { None }
    }

    /// js/engine/text/sentence.js inflect(entry, cell, state), the entry given as (id, class, form).
    pub fn inflect(&self, id: &str, class: &Option<String>, eform: &Form, cell: &str) -> Form {
        let Some(class) = class else { return eform.clone() };
        let Some(&ci) = self.class_ix.get(class) else { return eform.clone() };
        let cls = &self.classes[ci].1;
        let Some(target) = cls.cell(cell) else { return eform.clone() };
        if cls.exemplar_id == id && !target.is_empty() { return target.clone(); }
        let stem = match self.by_id.get(&cls.exemplar_id) { Some(&i) => &self.entries[i].form, None => return eform.clone() };
        let ex = target;
        if (self.personpos_prefix && cls.pos == "v") || (self.noun_class_prefix && cls.pos == "n") {
            if let Some((pre, post)) = self.split_form(stem, cls, cell) {
                if !pre.is_empty() || !post.is_empty() {
                    let mut f = pre; f.extend_from_slice(eform); f.extend_from_slice(&post);
                    return self.repair_hiatus(&f);
                }
                return eform.clone();
            }
        }
        let ip = |i: u32| &self.segs[i as usize].ipa;
        let mut shared = 0;
        while shared < stem.len() && shared < ex.len() && ip(stem[shared]) == ip(ex[shared]) { shared += 1; }
        let mut tail = 0;
        while tail < stem.len() && tail < ex.len() && ip(stem[stem.len() - 1 - tail]) == ip(ex[ex.len() - 1 - tail]) { tail += 1; }
        if tail > shared && tail >= std::cmp::max(1, stem.len() as isize - 1) as usize && ex.len() > tail {
            let mut f: Form = ex[..ex.len() - tail].to_vec();
            f.extend_from_slice(eform);
            return self.repair_hiatus(&f);
        }
        let ending = &ex[shared..];
        if ending.is_empty() { return eform.clone(); }
        let mut f = eform.clone();
        f.extend_from_slice(ending);
        self.repair_hiatus(&f)
    }

    // ---- the translator's views of the lexicon ----
    pub fn class_for(&self, e: &Entry) -> Option<String> {
        if let Some(c) = &e.class { if self.class_ix.contains_key(c) { return Some(c.clone()); } }
        if e.pos == "pron" && self.noun_class_prefix { return None; }
        let kind = if e.pos == "v" { 'v' } else if e.pos == "n" || e.pos == "pron" { 'n' } else { return None };
        let mut best: Option<usize> = None;
        for (i, (k, c)) in self.classes.iter().enumerate() {
            if !k.starts_with(kind) { continue; }
            if best.is_none() || c.members > self.classes[best.unwrap()].1.members { best = Some(i); }
        }
        best.map(|i| self.classes[i].0.clone())
    }
    pub fn cells_of(&self, e: &Entry) -> Option<&Class> {
        self.class_for(e).and_then(|c| self.class_ix.get(&c).map(|&i| &self.classes[i].1))
    }
    pub fn has_cell(&self, e: &Entry, cell: &str) -> bool { self.cells_of(e).map(|c| c.has(cell)).unwrap_or(false) }
}

pub fn slot_of(cell: &str) -> &str { cell.split('.').next().unwrap_or("") }
pub fn is_mood_cell(cell: &str) -> bool { matches!(slot_of(cell), "IMP" | "IRR" | "NFH") }

/// syntax/parameters.js CORRELATES[key].vo
fn correlate_vo(key: &str) -> &'static str {
    match key {
        "adposition" => "preposition", "genitive" => "NGen", "relative" => "NRel", "complementiser" => "initial", "auxiliary" => "AuxV",
        "comparative" => "adjective-marker-standard", "question" => "initial", "manner" => "VAdv", "adjective" => "NAdj", _ => "",
    }
}

impl Lang {
    /// features.js wordToIpaStressed: the stress mark walked back over a rising onset.
    pub fn ipa_stressed(&self, w: &Form) -> String {
        let mut mark_at: HashMap<usize, &str> = HashMap::new();
        for i in 0..w.len() {
            let ph = self.seg(w[i]);
            if ph.typ != 'V' || ph.st == 0 { continue; }
            let mut start = i;
            while start > 0 && self.seg(w[start - 1]).typ == 'C' {
                let cand = &w[start - 1..i];
                let mut rising = true;
                for k in 1..cand.len() { if self.seg(cand[k]).so <= self.seg(cand[k - 1]).so { rising = false; break; } }
                if !rising { break; }
                start -= 1;
            }
            mark_at.entry(start).or_insert(if ph.st == 1 { "\u{2c8}" } else { "\u{2cc}" });
        }
        let mut out = String::new();
        for (i, &p) in w.iter().enumerate() { if let Some(m) = mark_at.get(&i) { out.push_str(m); } out.push_str(&self.seg(p).ipa); }
        out
    }
}
