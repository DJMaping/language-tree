//! The render half of translate.js (lines 2436-3295): an analysed sentence into one language's words.
use crate::data::{eng, Prep};
use crate::lang::*;
use crate::lex::DERIVED;
use crate::rng::derive;
use crate::types::*;
use crate::util::*;
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

thread_local! { static UID: Cell<u64> = Cell::new(1); }
fn next_uid() -> u64 { UID.with(|u| { let v = u.get(); u.set(v + 1); v }) }

#[derive(Clone, Debug, Default)]
pub struct Word {
    pub uid: u64,
    pub form: Option<Form>,
    pub ipa: String,
    pub spelling: String,
    pub gloss: String,
    pub entry_id: Option<String>,
    pub head: bool,
    pub adp_needed: bool,
    pub verb: bool,
    pub object_on_verb: bool,
    pub clitic: bool,
}
impl Word {
    fn blank() -> Word { Word { uid: next_uid(), ..Default::default() } }
}

#[derive(Clone)]
pub struct Opts {
    pub missing: Rc<RefCell<Vec<String>>>,
    pub discourse: Option<Rc<RefCell<Option<String>>>>,
    pub polite: bool,
    pub we: String,
    pub addressee: String,
    pub evidence: String,
    pub transitive: bool,
    pub cases: Vec<String>,
    pub adp: Option<String>,
}
impl Opts {
    fn miss(&self, g: &str) { let mut m = self.missing.borrow_mut(); if !m.iter().any(|x| x == g) { m.push(g.to_string()); } }
}

pub fn short_gloss(g: &str) -> String {
    match eng().short.get(g) { Some(s) => s.clone(), None => rl1(g, r"\s*\([^)]*\)$", "") }
}

fn foreign(w: &str) -> Word { Word { uid: next_uid(), form: None, ipa: format!("\u{27e8}{w}\u{27e9}"), spelling: format!("\u{27e8}{w}\u{27e9}"), gloss: format!("\u{27e8}{w}\u{27e9}"), ..Default::default() } }
fn proper_word(w: &str) -> Word { Word { uid: next_uid(), form: None, ipa: w.to_string(), spelling: capitalised(w), gloss: capitalised(w), ..Default::default() } }

pub struct Pr { pub gloss: String, pub shown: String, pub person: String }

pub struct Render<'a> { pub l: &'a Lang }

impl<'a> Render<'a> {
    pub fn new(l: &'a Lang) -> Render<'a> { Render { l } }

    fn pronoun_for(&self, pron: &Pron, opts: &Opts) -> Pr {
        let e = eng();
        let mut gloss = pron.gloss.clone();
        let mut shown = short_gloss(&pron.gloss);
        let mut person = e.person_of.get(&pron.gloss).filter(|x| !x.is_empty()).cloned().or_else(|| if pron.person.is_empty() { None } else { Some(pron.person.clone()) }).unwrap_or_else(|| "3SG".to_string());
        if gloss == "we" && self.l.clusivity {
            let incl = opts.we == "inclusive" || (opts.we != "exclusive" && pron.inclusive);
            if incl { gloss = "we (inclusive)".into(); shown = "we.INCL".into(); } else { shown = "we.EXCL".into(); }
        }
        if gloss == "you (sg)" && opts.polite {
            if let Some(p) = &self.l.polite { gloss = "you (polite)".into(); shown = "you.POL".into(); person = p.person.clone(); }
        }
        Pr { gloss, shown, person }
    }

    pub fn lookup(&self, gloss_in: &str, pos: Option<&str>) -> Option<Rc<Entry>> {
        let l = self.l;
        let mut gloss = gloss_in.to_string();
        if let Some(earth) = crate::an_a::read_gloss(&gloss) {
            if !l.by_gloss.contains_key(&gloss) { gloss = earth.to_string(); }
        }
        let list = l.by_gloss.get(&gloss);
        let find = |f: &dyn Fn(&Entry) -> bool| -> Option<Rc<Entry>> { list.and_then(|v| v.iter().map(|&i| &l.entries[i]).find(|e| f(e)).cloned()) };
        if let Some(pos) = pos {
            if let Some(own) = find(&|e| e.pos == pos && e.core && !e.retired && !e.paradigm).or_else(|| find(&|e| e.pos == pos && !e.retired && !e.paradigm)) { return Some(own); }
        }
        find(&|e| e.core && !e.retired && !e.paradigm)
            .or_else(|| find(&|e| !e.retired && !e.paradigm))
            .or_else(|| find(&|e| !e.paradigm))
            .or_else(|| self.coin_derived(&gloss))
    }

    fn affix_shape(&self, key: &str) -> Option<(bool, Form)> {
        if let Some(c) = self.l.shapes.borrow().get(key) { return c.clone(); }
        let l = self.l;
        let mut tally: Vec<(String, (bool, Form), usize)> = vec![];
        for d in l.entries.iter() {
            let Some((aff, base)) = &d.derived_from else { continue };
            if aff != key || d.retired || d.paradigm || d.form.is_empty() { continue; }
            let Some(&bi) = l.by_id.get(base) else { continue };
            let b = &l.entries[bi];
            if b.form.is_empty() || b.form.len() >= d.form.len() { continue; }
            let ipa = |xs: &[u32]| xs.iter().map(|&p| l.seg(p).ipa.as_str()).collect::<Vec<_>>().join("|");
            let shape = if ipa(&d.form[..b.form.len()]) == ipa(&b.form) { (false, d.form[b.form.len()..].to_vec()) }
                else if ipa(&d.form[d.form.len() - b.form.len()..]) == ipa(&b.form) { (true, d.form[..d.form.len() - b.form.len()].to_vec()) }
                else { continue };
            let k = format!("{}:{}", if shape.0 { "prefix" } else { "suffix" }, ipa(&shape.1));
            if let Some(t) = tally.iter_mut().find(|t| t.0 == k) { t.2 += 1; } else { tally.push((k, shape, 1)); }
        }
        tally.sort_by(|a, b| b.2.cmp(&a.2));
        let best = tally.into_iter().next().map(|t| t.1);
        l.shapes.borrow_mut().insert(key.to_string(), best.clone());
        best
    }

    fn coin_derived(&self, gloss: &str) -> Option<Rc<Entry>> {
        let how = DERIVED.with(|d| d.borrow().get(gloss).cloned())?;
        if let Some(c) = self.l.coined.borrow().get(gloss) { return c.clone(); }
        self.l.coined.borrow_mut().insert(gloss.to_string(), None);
        let base = self.lookup(&how.base, None);
        let mut made = None;
        if let Some(base) = base {
            if !base.form.is_empty() {
                let shape = if how.affix == "CONV" { None } else { self.affix_shape(&how.affix) };
                let form = match shape {
                    None => base.form.clone(),
                    Some((prefix, segs)) => {
                        let mut f: Form = if prefix { segs.clone() } else { base.form.clone() };
                        f.extend_from_slice(if prefix { &base.form } else { &segs });
                        self.l.repair_hiatus(&f)
                    }
                };
                let mut e = (*base).clone();
                e.id = format!("coined:{gloss}"); e.gloss = gloss.to_string(); e.pos = how.pos.clone(); e.ipa = self.l.ipa_of(&form); e.form = form;
                e.class = None; e.core = false; e.sp = None; e.derived_from = Some((how.affix.clone(), base.id.clone()));
                made = Some(Rc::new(e));
            }
        }
        self.l.coined.borrow_mut().insert(gloss.to_string(), made.clone());
        made
    }

    fn make_word(&self, entry: &Entry, cell: Option<&str>, gloss: &str) -> Word {
        let l = self.l;
        let known = cell.map(|c| l.has_cell(entry, c)).unwrap_or(false);
        let class = l.class_for(entry);
        let form: Form = if known { l.inflect(&entry.id, &class, &entry.form, cell.unwrap()) } else { entry.form.clone() };
        let ipa = l.ipa_of(&form);
        let inflected = known && ipa != entry.ipa;
        let spelling = if inflected { l.spell(&form) } else { match &entry.sp { Some(s) if !s.is_empty() => s.clone(), _ => l.spell(&form) } };
        let gl = if known {
            let c = cell.unwrap();
            let base = if test(r"\.(SG|PL)$", c) { rl1(&short_gloss(gloss), r"\.(SG|PL)$", "") } else { short_gloss(gloss) };
            format!("{}{}{}", base, if inflected { "-" } else { "." }, c)
        } else { short_gloss(gloss) };
        Word { uid: next_uid(), form: Some(form), ipa, spelling, gloss: gl, entry_id: Some(entry.id.clone()), ..Default::default() }
    }

    fn fuse(&self, a: &Word, b: &Word, gloss: &str) -> Word {
        let mut f = a.form.clone().unwrap_or_default();
        f.extend_from_slice(b.form.as_deref().unwrap_or(&[]));
        let form = self.l.repair_hiatus(&f);
        let mut w = b.clone();
        w.uid = next_uid();
        w.ipa = self.l.ipa_of(&form); w.spelling = self.l.spell(&form); w.form = Some(form); w.gloss = gloss.to_string();
        w
    }

    fn case_for(&self, e: &Entry, wanted: &[String], number: &str) -> Option<String> {
        let cls = self.l.cells_of(e)?;
        for c in wanted { let k = format!("{c}.{number}"); if cls.has(&k) { return Some(k); } }
        None
    }

    fn classifier_for(&self, entry: &Entry) -> Option<Word> {
        let l = self.l;
        l.clf_sys.as_ref()?;
        let cls = entry.clf.as_ref()?;
        if cls == "SELF" { return None; }
        let w = l.clf_words.get(cls).or_else(|| l.clf_words.get("GEN")).and_then(|id| l.by_id.get(id)).map(|&i| l.entries[i].clone())?;
        Some(Word {
            uid: next_uid(), form: Some(w.form.clone()), ipa: w.ipa.clone(),
            spelling: match &w.sp { Some(s) if !s.is_empty() => s.clone(), _ => l.spell(&w.form) },
            gloss: if w.classifier.as_deref() == Some("GEN") { "CLF".into() } else { format!("CLF.{}", w.classifier.clone().unwrap_or_default()) },
            entry_id: Some(w.id.clone()), ..Default::default()
        })
    }

    pub fn relative_strategy(&self) -> RelHow {
        if let Some(h) = self.l.rel_strategy.borrow().as_ref() { return h.clone(); }
        let l = self.l;
        let before = l.order_of("relative") == "RelN";
        let (x, y) = l.rng_rel;
        let has = |g: &str| self.lookup(g, None).is_some();
        let how = if before {
            let cond = (l.cases_len > 0 || l.cats["tenses"].as_array().map(|a| !a.is_empty()).unwrap_or(false)) && x < 0.75;
            RelHow { before, marker: if cond { None } else if has("that") { Some("that".into()) } else { None }, resumptive: false }
        } else if l.cases_len >= 2 && has("who") && has("which") {
            RelHow { before, marker: Some("pronoun".into()), resumptive: false }
        } else {
            let src = if x < 0.55 { "that" } else if x < 0.7 { "where" } else if x < 0.8 { "place" } else { "which" };
            let ord = l.syn("order");
            RelHow { before, marker: if has(src) { Some(src.into()) } else if has("that") { Some("that".into()) } else { None }, resumptive: ord == "VSO" || ord == "VOS" || y < 0.25 }
        };
        *l.rel_strategy.borrow_mut() = Some(how.clone());
        how
    }

    pub fn complementiser_for(&self) -> CompHow {
        if let Some(h) = self.l.comp_strategy.borrow().as_ref() { return h.clone(); }
        let final_ = self.l.order_of("complementiser") == "final";
        let x = self.l.rng_comp;
        let word: Option<&str> = if final_ { if x < 0.5 { Some("say") } else if x < 0.8 { Some("that") } else { None } } else if x < 0.55 { Some("that") } else if x < 0.8 { Some("say") } else { None };
        let how = CompHow { final_, word: word.filter(|w| self.lookup(w, None).is_some()).map(|w| w.to_string()) };
        *self.l.comp_strategy.borrow_mut() = Some(how.clone());
        how
    }

    fn is_person(&self, np: &Np) -> bool {
        let e = eng();
        if let Some(p) = &np.pron { return !["it", "they"].contains(&p.gloss.as_str()); }
        if np.proper.is_some() { return false; }
        let head = np.head.as_deref().unwrap_or("");
        let en = if head.is_empty() { None } else { self.lookup(head, Some("n")) };
        e.s.people.contains(head) || en.as_ref().and_then(|x| x.domain.as_ref()).map(|d| e.s.people_domains.contains(d)).unwrap_or(false) || test(r"^one who ", head)
    }

    fn render_relative(&self, np: &Np, outer: &Opts) -> Vec<Word> {
        let mut opts = outer.clone();
        opts.discourse = None; opts.adp = None; opts.cases = vec![]; opts.transitive = false;
        let r = np.rel.as_ref().unwrap();
        let how = self.relative_strategy();
        let mut c = r.clause.clone();
        c.interjections = vec![]; c.link = None;
        let human = r.human.unwrap_or_else(|| self.is_person(np));
        let stand = Np { head: np.head.clone(), pron: np.pron.clone(), proper: np.proper.clone(), plural: np.plural, ..Default::default() };
        let back = Np { pron: Some(if np.plural { Pron { gloss: "they".into(), person: "3PL".into(), inclusive: false } } else { Pron { gloss: if human { "he" } else { "it" }.into(), person: "3SG".into(), inclusive: false } }), ..Default::default() };
        let pronoun = how.marker.as_deref() == Some("pronoun");
        let rel_gloss = if r.word == "where" { "where" } else if human { "who" } else { "which" };
        let rel_np = Np { head: Some(rel_gloss.into()), plural: np.plural, rel_pronoun: true, ..Default::default() };
        let mut marker: Vec<Word> = vec![];
        let as_rel = |ws: Vec<Word>| -> Vec<Word> { ws.into_iter().map(|mut m| { m.gloss = rl1(&m.gloss, r"^(who|which|where)", "REL"); m }).collect() };
        if r.gap == "subject" { c.subject = Some(stand.clone()); c.subject_shared = true; }
        else if r.gap == "object" { if how.resumptive && !pronoun { c.object = Some(back.clone()); } else { c.object = Some(stand.clone()); c.object_gap = true; } }
        else if r.gap == "oblique" && how.resumptive && !pronoun { c.obliques.push(Obl { prep: r.prep.clone().unwrap_or_default(), np: back.clone(), join: None }); }
        else if r.gap == "possessor" && pronoun {
            let mut owned = if r.owned.as_deref() == Some("subject") { c.subject.clone() } else if r.owned.as_deref() == Some("object") { c.object.clone() } else { None }.unwrap_or_default();
            owned.possessor = Some(Box::new(rel_np.clone()));
            let mut o2 = opts.clone();
            o2.transitive = r.owned.as_deref() == Some("subject") && c.object.is_some();
            marker = as_rel(self.render_np(Some(&owned), r.owned.as_deref().unwrap_or(""), &o2));
            if r.owned.as_deref() == Some("subject") { c.subject = Some(owned); c.subject_shared = true; } else { c.object = Some(owned); c.object_gap = true; }
        }
        let mut words = self.render_clause(&c, &opts);
        for m in &r.more {
            let mut mc = m.clause.clone();
            mc.interjections = vec![]; mc.link = None;
            if m.gap == "subject" { mc.subject = Some(stand.clone()); mc.subject_shared = true; } else { mc.object = Some(stand.clone()); mc.object_gap = true; }
            if let Some(le) = self.lookup(&m.link, None) { words.push(self.make_word(&le, None, &m.link)); }
            words.extend(self.render_clause(&mc, &opts));
        }
        if pronoun && r.gap != "possessor" {
            if r.gap == "subject" { let mut o = opts.clone(); o.transitive = c.object.is_some(); marker = self.render_np(Some(&rel_np), "subject", &o); }
            else if r.gap == "object" { marker = self.render_np(Some(&rel_np), "object", &opts); }
            else if rel_gloss == "where" { marker = match self.lookup("where", None) { Some(e) => vec![self.make_word(&e, None, "REL")], None => vec![] }; }
            else {
                let p = eng().preps.get(r.prep.as_deref().unwrap_or("")).cloned().unwrap_or_else(|| Prep { cases: vec![], adp: r.prep.clone(), motion_cases: None });
                let mut o = opts.clone(); o.cases = p.cases.clone(); o.adp = p.adp.clone();
                marker = self.render_np(Some(&rel_np), "oblique", &o);
            }
            marker = as_rel(marker);
        } else if !pronoun {
            if let Some(m) = &how.marker { if let Some(e) = self.lookup(m, None) { marker = vec![self.make_word(&e, None, "REL")]; } }
        }
        if how.before { words.extend(marker); words } else { marker.extend(words); marker }
    }

    fn article_word(&self, tag: &str) -> Option<Word> {
        let e = self.l.entries.iter().find(|x| x.article.as_deref() == Some(tag) && !x.retired)?;
        Some(self.make_word(e, None, tag))
    }

    fn say(&self, g: &str, opts: &Opts) -> Word {
        match self.lookup(g, None) { Some(e) => self.make_word(&e, None, g), None => { opts.miss(g); foreign(g) } }
    }

    pub fn render_np(&self, np: Option<&Np>, role: &str, opts: &Opts) -> Vec<Word> {
        let Some(np) = np else { return vec![] };
        let l = self.l;
        let erg = l.erg;
        let numbers = &l.numbers;
        let sys = l.clf_sys.as_ref();
        let counted = sys.is_some() && np.num.is_some();
        let number = if np.plural && !counted { if np.num.as_deref() == Some("two") && numbers.iter().any(|x| x == "DU") { "DU" } else if numbers.iter().any(|x| x == "PL") { "PL" } else { "SG" } } else { "SG" };
        let wanted: Vec<String> = match role {
            "subject" => vec![if erg { if opts.transitive { "ERG" } else { "ABS" } } else { "NOM" }.to_string()],
            "object" => vec![if erg { "ABS" } else { "ACC" }.to_string()],
            "recipient" => vec!["DAT".into()],
            "possessor" => vec!["GEN".into()],
            "predicate" => vec![if erg { "ABS" } else { "NOM" }.to_string()],
            _ => opts.cases.clone(),
        };
        let mut words: Vec<Word> = vec![];
        let pr = np.pron.as_ref().map(|p| self.pronoun_for(p, opts));
        let head_gloss: Option<String> = match &pr { Some(p) => Some(p.gloss.clone()), None => np.head.clone().filter(|h| !h.is_empty()) };
        let head_number = match &pr { Some(p) => if p.person.ends_with("PL") && numbers.iter().any(|x| x == "PL") { "PL" } else { "SG" }, None => number };
        if np.proper.as_deref().map(|p| !p.is_empty()).unwrap_or(false) && head_gloss.is_none() {
            words.push(proper_word(np.proper.as_ref().unwrap()));
        } else if np.unknown.is_some() {
            words.push(foreign(np.unknown.as_ref().unwrap()));
        } else if let Some(hg) = &head_gloss {
            let mut e: Option<Rc<Entry>> = self.lookup(hg, None);
            if let Some(en) = &e { if np.rel_pronoun { let mut c = (**en).clone(); c.pos = "pron".into(); e = Some(Rc::new(c)); } }
            let mut month_shown = false;
            if let (Some(en), Some(mn)) = (&e, np.month) {
                let m = &l.months[mn as usize - 1];
                if !m.missing {
                    let mut c = (**en).clone();
                    c.id = format!("month:{mn}"); c.form = m.form.clone(); c.ipa = m.ipa.clone(); c.gloss = m.meaning.replace(' ', "."); c.sp = None;
                    e = Some(Rc::new(c));
                    month_shown = true;
                }
            }
            match &e {
                None => { opts.miss(hg); words.push(foreign(hg)); }
                Some(en) => {
                    let mut cell = self.case_for(en, &wanted, head_number);
                    let adp_needed = cell.is_none() && opts.adp.as_deref().map(|a| !a.is_empty()).unwrap_or(false);
                    if cell.is_none() { cell = self.case_for(en, &[if erg { "ABS" } else { "NOM" }.to_string()], head_number); }
                    if np.pron.is_none() && np.det.as_deref() == Some("def") && l.definite_cat && (cell.is_none() || test(r"^(NOM|ABS)\.", cell.as_ref().unwrap())) {
                        let d = format!("DEF.{head_number}");
                        if l.has_cell(en, &d) { cell = Some(d); }
                    }
                    let shown = match &pr { Some(p) => p.shown.clone(), None => if month_shown { en.gloss.clone() } else { hg.clone() } };
                    let mut w = self.make_word(en, cell.as_deref(), &shown);
                    w.head = true; w.adp_needed = adp_needed;
                    words.push(w);
                }
            }
        }
        let mut head: Option<Word> = words.first().cloned();
        let head_entry: Option<Rc<Entry>> = head.as_ref().and_then(|h| h.entry_id.as_ref()).and_then(|id| l.by_id.get(id)).map(|&i| l.entries[i].clone());
        let gender = if !l.genders.is_empty() { head_entry.as_ref().and_then(|e| e.gender.clone()).filter(|g| l.genders.contains(g)) } else { None };
        if let (Some(g), Some(h)) = (&gender, head.as_mut()) {
            if np.pron.is_none() { h.gloss = rl1(&h.gloss, r"^([^-.]+)", &format!("$1({g})")); }
        }
        let mut mods: Vec<Word> = vec![];
        for a in &np.adjs {
            let e = self.lookup(a, None);
            let agree = gender.as_ref().map(|g| format!("{g}.{head_number}"));
            mods.push(match e { Some(e) => self.make_word(&e, agree.as_deref(), a), None => { opts.miss(a); foreign(a) } });
        }
        let clf: Option<Word> = if sys.is_some() && head_entry.is_some() && np.pron.is_none() { self.classifier_for(head_entry.as_ref().unwrap()) } else { None };
        let indef_art = if np.det.as_deref() == Some("indef") && np.num.is_none() && np.pron.is_none() { l.art_indef.clone() } else { None };
        let def_art = if np.det.as_deref() == Some("def") && np.dem.is_none() && np.pron.is_none() && np.proper.as_deref().map(|p| p.is_empty()).unwrap_or(true) { l.art_def.clone() } else { None };
        let num: Option<String> = np.num.clone().or_else(|| {
            if np.det.as_deref() == Some("indef") && ((sys.map(|s| s.use_ == "obligatory").unwrap_or(false) && clf.is_some() && indef_art.as_deref() != Some("word") && indef_art.as_deref() != Some("affix")) || indef_art.as_deref() == Some("one")) { Some("one".into()) } else { None }
        });
        let mut num_group: Vec<Word> = vec![];
        if indef_art.as_deref() == Some("word") { if let Some(a) = self.article_word("INDF") { num_group.push(a); } }
        if indef_art.as_deref() == Some("affix") {
            if let Some(h) = head.as_mut() {
                if h.form.is_some() {
                    if let Some(a) = self.article_word("INDF") {
                        if a.form.is_some() {
                            let after = l.syn("numeral") == "NNum";
                            let f = if after { self.fuse(h, &a, &format!("{}-INDF", h.gloss)) } else { self.fuse(&a, h, &format!("INDF-{}", h.gloss)) };
                            h.form = f.form; h.ipa = f.ipa; h.spelling = f.spelling; h.gloss = f.gloss;
                        }
                    }
                }
            }
        }
        if np.how_many { num_group.push(self.say("how", opts)); }
        if let Some(a) = &np.approx { num_group.push(self.say(a, opts)); }
        if let Some(q) = &np.quant { num_group.push(self.say(q, opts)); }
        let num_words = |parts: &[String]| -> Vec<Word> {
            if parts.len() > 1 && self.lookup(&parts.join(" "), None).is_none() { parts.iter().map(|p| self.say(p, opts)).collect() } else { vec![self.say(&parts.join(" "), opts)] }
        };
        if let Some(num) = &num {
            let parts: Vec<String> = if np.num.as_ref() == Some(num) && np.num_parts.is_some() { np.num_parts.clone().unwrap() } else { vec![num.clone()] };
            let ns = num_words(&parts);
            let n = ns.last().unwrap().clone();
            let lead: Vec<Word> = ns[..ns.len() - 1].to_vec();
            match (&clf, sys) {
                (None, _) | (_, None) => num_group.extend(ns),
                (Some(clf), Some(sy)) => {
                    if sy.bound && n.form.is_some() && clf.form.is_some() {
                        if sy.order == "clf-num" { num_group.push(self.fuse(clf, &ns[0], &format!("{}-{}", clf.gloss, ns[0].gloss))); num_group.extend(ns[1..].iter().cloned()); }
                        else { num_group.extend(lead); num_group.push(self.fuse(&n, clf, &format!("{}-{}", n.gloss, clf.gloss))); }
                    } else if sy.order == "clf-num" { num_group.push(clf.clone()); num_group.extend(ns); } else { num_group.extend(ns); num_group.push(clf.clone()); }
                }
            }
        }
        let dem_after = l.syn("demonstrative") == "NDem";
        let num_after = l.syn("numeral") == "NNum";
        let adj_after = l.order_of("adjective") == "NAdj";
        let def_by_clf = clf.is_some() && sys.map(|s| s.definite).unwrap_or(false) && np.det.as_deref() == Some("def") && num.is_none() && np.dem.is_none() && np.possessor.is_none();
        let mut dem_group: Vec<Word> = vec![];
        if !def_by_clf && def_art.as_deref() == Some("word") { if let Some(a) = self.article_word("DEF") { dem_group = vec![a]; } }
        else if !def_by_clf && def_art.as_deref() == Some("demonstrative") { if let Some(e) = self.lookup("that", None) { dem_group = vec![self.make_word(&e, None, "DEF")]; } }
        if let Some(wd) = &np.wh_det { dem_group = vec![self.say(wd, opts)]; }
        if let Some(dm) = &np.dem {
            let d = self.say(dm, opts);
            dem_group = if clf.is_some() && sys.map(|s| s.with_dem).unwrap_or(false) && num.is_none() { if dem_after { vec![clf.clone().unwrap(), d] } else { vec![d, clf.clone().unwrap()] } } else { vec![d] };
        }
        let def_clf: Vec<Word> = if def_by_clf { vec![clf.clone().unwrap()] } else { vec![] };
        let mut ws: Vec<Word> = vec![];
        if !dem_after { ws.extend(dem_group.iter().cloned()); }
        if !num_after { ws.extend(num_group.iter().cloned()); }
        if !adj_after { ws.extend(mods.iter().cloned()); }
        ws.extend(def_clf);
        if let Some(h) = &head { ws.push(h.clone()); }
        if adj_after { ws.extend(mods.iter().cloned()); }
        if num_after { ws.extend(num_group.iter().cloned()); }
        if dem_after { ws.extend(dem_group.iter().cloned()); }
        words = ws;
        if np.proper.as_deref().map(|p| !p.is_empty()).unwrap_or(false) && head_gloss.is_some() && np.pron.is_none() {
            if let Some(h) = &head { if let Some(at) = words.iter().position(|w| w.uid == h.uid) { words.insert(at, proper_word(np.proper.as_ref().unwrap())); } }
        }
        if let Some(day) = &np.day { let d = num_words(day); words = if num_after { words.into_iter().chain(d).collect() } else { d.into_iter().chain(words).collect() }; }
        if let Some(year) = &np.year {
            let n = num_words(year);
            if np.head.as_deref() == Some("year") { words = if num_after { words.into_iter().chain(n).collect() } else { n.into_iter().chain(words).collect() }; }
            else {
                let y = self.say("year", opts);
                let tail: Vec<Word> = if num_after { std::iter::once(y).chain(n).collect() } else { n.into_iter().chain(std::iter::once(y)).collect() };
                words.extend(tail);
            }
        }
        let gen_after = l.order_of("genitive") == "NGen";
        if let Some(poss) = &np.possessor {
            let mut o = opts.clone(); o.adp = None;
            let owner = self.render_np(Some(poss), "possessor", &o);
            words = if gen_after { words.into_iter().chain(owner).collect() } else { owner.into_iter().chain(words).collect() };
        }
        if let Some(pp) = &np.pp {
            let p = eng().preps.get(&pp.prep).cloned().unwrap_or_else(|| Prep { cases: vec![], adp: Some(pp.prep.clone()), motion_cases: None });
            let mut o = opts.clone(); o.cases = p.cases.clone(); o.adp = p.adp.clone();
            let pw = self.render_np(Some(&pp.np), "oblique", &o);
            words = if gen_after { words.into_iter().chain(pw).collect() } else { pw.into_iter().chain(words).collect() };
        }
        if np.rel.is_some() {
            let rc = self.render_relative(np, opts);
            words = if self.relative_strategy().before { rc.into_iter().chain(words).collect() } else { words.into_iter().chain(rc).collect() };
        }
        if let Some(sc) = &np.score { words.push(proper_word(sc)); }
        if let Some(lb) = &np.label { words.push(proper_word(lb)); }
        if let Some(ap) = &np.appos { let mut o = opts.clone(); o.adp = None; words.extend(self.render_np(Some(ap), role, &o)); }
        if let Some(and) = &np.and {
            let link = np.and_link.clone().unwrap_or_else(|| "and".into());
            let and_e = self.lookup(&link, None);
            let mut o = opts.clone(); o.adp = None;
            let other = self.render_np(Some(and), role, &o);
            if let Some(ae) = and_e { words.push(self.make_word(&ae, None, &link)); }
            words.extend(other);
        }
        let has_head = np.head.as_deref().map(|h| !h.is_empty()).unwrap_or(false);
        let has_proper = np.proper.as_deref().map(|h| !h.is_empty()).unwrap_or(false);
        if (head.as_ref().map(|h| h.adp_needed).unwrap_or(false) || (!has_head && np.pron.is_none() && !has_proper && np.unknown.is_none() && np.num.as_deref().map(|n| !n.is_empty()).unwrap_or(false)) || (has_proper && !has_head && np.pron.is_none())) && opts.adp.as_deref().map(|a| !a.is_empty()).unwrap_or(false) {
            let ad = opts.adp.as_ref().unwrap();
            if let Some(e) = self.lookup(ad, None) {
                let adp = self.make_word(&e, None, ad);
                if l.order_of("adposition") == "postposition" { words.push(adp); } else { words.insert(0, adp); }
            }
        }
        words
    }

    fn coordinated_person(&self, np: &Np, opts: &Opts) -> String {
        let mut persons: Vec<String> = vec![];
        let mut x = Some(np);
        while let Some(n) = x { persons.push(match &n.pron { Some(p) => self.pronoun_for(p, opts).person, None => "3SG".into() }); x = n.and.as_deref(); }
        if persons.iter().any(|p| p.starts_with('1')) { "1PL".into() } else if persons.iter().any(|p| p.starts_with('2')) { "2PL".into() } else { "3PL".into() }
    }

    fn choose_term(&self, wanted: &str) -> Option<Term> {
        let order: &[&str] = match wanted { "reported" => &["REP", "NFH"], "inferred" => &["INFR", "NFH"], "seen" => &["DIR"], _ => &[] };
        let t = &self.l.cats["evidentials"]["terms"];
        for k in order {
            let x = &t[*k];
            if x.is_object() {
                let g = |n: &str| x[n].as_str().map(|s| s.to_string());
                return Some(Term { term: k.to_string(), coding: g("coding").unwrap_or_default(), marker: g("marker"), position: g("position"), by_contrast: x["byContrast"].as_bool().unwrap_or(false) || x["byContrast"].as_i64().unwrap_or(0) != 0, slot: g("slot") });
            }
        }
        None
    }

    fn cells_of_class(&self, cls: &Option<String>) -> Option<&Class> { cls.as_ref().and_then(|c| self.l.class_ix.get(c)).map(|&i| &self.l.classes[i].1) }

    fn command_cell(&self, cls: &Option<String>, addressee: &str, polite: Option<&Polite>) -> Option<String> {
        let cells = self.cells_of_class(cls);
        let has = |c: &str| cells.map(|x| x.has(c)).unwrap_or(false);
        if let Some(p) = polite { if p.person.starts_with('3') { for c in [format!("IRR.{}", p.person), format!("PRS.{}", p.person)] { if has(&c) { return Some(c); } } } }
        let pl = addressee == "PL" || polite.map(|p| p.person == "2PL").unwrap_or(false);
        let imp = &self.l.cats["moods"]["imperative"];
        if !imp.is_object() { let c = format!("PRS.2{}", if pl { "PL" } else { "SG" }); return if has(&c) { Some(c) } else { None }; }
        let via = if pl { imp["pl"].as_str().unwrap_or("") } else { imp["sg"].as_str().unwrap_or("") };
        let want = if pl { match via { "own" => "IMP.2PL", "sg" => "IMP.2SG", "irrealis" => "IRR.2PL", _ => "PRS.2PL" } } else { match via { "own" => "IMP.2SG", "irrealis" => "IRR.2SG", _ => "PRS.2SG" } };
        if has(want) { return Some(want.into()); }
        for c in [if pl { "IMP.2PL" } else { "IMP.2SG" }, if pl { "PRS.2PL" } else { "PRS.2SG" }] { if has(c) { return Some(c.into()); } }
        None
    }

    fn prohibitive_form(&self, cls: &Option<String>, addressee: &str, polite: Option<&Polite>) -> Proh {
        let m = &self.l.cats["moods"];
        let p = &m["prohibitive"];
        let (neg, verb, marker, strategy) = if p.is_object() {
            (p["neg"].as_str().unwrap_or("").to_string(), p["verb"].as_str().unwrap_or("").to_string(), p["marker"].as_str().map(|s| s.to_string()), p["strategy"].as_str().map(|s| s.to_string()))
        } else { ("normal".to_string(), "imperative".to_string(), None, None) };
        let command = self.command_cell(cls, addressee, polite);
        if verb == "imperative" { return Proh { cell: command, neg, strategy }; }
        let pl = addressee == "PL";
        let n = if pl { "PL" } else { "SG" };
        let cells = self.cells_of_class(cls);
        let stem_form: Option<Form> = cells.and_then(|c| self.l.by_id.get(&c.exemplar_id)).map(|&i| self.l.entries[i].form.clone());
        let form_of = |c: &Option<String>| -> Option<Form> { match c { Some(c) => cells.and_then(|x| x.cell(c)).cloned(), None => stem_form.clone() } };
        let cmd_form = form_of(&command);
        let irr = format!("IRR.2{n}");
        let prs = format!("PRS.2{n}");
        // options: irrealis (cell or undefined), bare (null cell), indicative
        let options: Vec<(&str, Option<Option<String>>)> = vec![
            ("irrealis", if cells.map(|x| x.has(&irr)).unwrap_or(false) { Some(Some(irr)) } else { None }),
            ("bare", Some(None)),
            ("indicative", if cells.map(|x| x.has(&prs)).unwrap_or(false) { Some(Some(prs)) } else { None }),
        ];
        let mut order: Vec<&str> = vec![];
        for k in [verb.as_str(), "irrealis", "bare", "indicative"] { if !order.contains(&k) && options.iter().any(|(n, o)| *n == k && o.is_some()) { order.push(k); } }
        for k in order {
            let c = options.iter().find(|(n, _)| *n == k).unwrap().1.clone().unwrap();
            let f = form_of(&c);
            let differs = match (&f, &cmd_form) { (Some(a), Some(b)) => self.l.ipa_stressed(a) != self.l.ipa_stressed(b), _ => true };
            if f.as_ref().map(|x| !x.is_empty()).unwrap_or(false) && differs { return Proh { cell: c, neg, strategy }; }
        }
        Proh { cell: command, neg, strategy }
    }

    fn cell_label(&self, cell: &str) -> String {
        let slot = slot_of(cell);
        let rest = cell.split('.').skip(1).collect::<Vec<_>>().join(".");
        if slot == "IMP" { return if self.l.cats["moods"]["imperative"]["pl"].as_str() == Some("sg") { "IMP".into() } else if rest == "2PL" { "IMP.PL".into() } else { "IMP.SG".into() }; }
        if slot == "IRR" { return format!("{}.{}", if self.l.cats["moods"]["irrealis"]["series"].as_str() == Some("OPT") { "OPT" } else { "SBJV" }, rest); }
        cell.to_string()
    }

    fn render_verb(&self, c: &Clause, opts: &Opts) -> VerbOut {
        let l = self.l;
        let mut out = VerbOut::default();
        let Some(mut gloss) = c.verb.clone().filter(|v| !v.is_empty()) else { return out };
        let mut e = self.lookup(&gloss, Some("v"));
        let mut incorporated = false;
        if let (Some(en), Some(obj)) = (&e, &c.object) {
            if obj.head.as_deref().map(|h| !h.is_empty()).unwrap_or(false) && !c.object_gap && obj.adjs.is_empty() && obj.possessor.is_none() && obj.num.as_deref().map(|n| n.is_empty()).unwrap_or(true) {
                if let Some(obj_e) = self.lookup(obj.head.as_ref().unwrap(), None) {
                    let inc = l.entries.iter().find(|x| x.incorp.as_ref().map(|(h, m)| h == &en.id && m == &obj_e.id).unwrap_or(false) && !x.retired).cloned();
                    if let Some(inc) = inc { gloss = rl(&inc.gloss, r"\s+", "."); e = Some(inc); incorporated = true; }
                }
            }
        }
        let Some(e) = e else { opts.miss(&gloss); out.words = vec![foreign(&gloss)]; out.incorporated = incorporated; return out; };
        let tenses = &l.tenses;
        let ct = c.tense.as_str();
        let tense = match ct {
            "FUT" => if tenses.contains("FUT") { "FUT" } else { "PRS" },
            "PRF" => if tenses.contains("PRF") { "PRF" } else if tenses.contains("PFV") { "PFV" } else if tenses.contains("PST") { "PST" } else { "PRS" },
            "PROG" => if tenses.contains("PROG") { "PROG" } else { "PRS" },
            "PST" => if tenses.contains("PST") { "PST" } else if tenses.contains("REM") { "REM" } else if tenses.contains("PFV") { "PFV" } else if tenses.contains("PRF") { "PRF" } else { "PRS" },
            _ => "PRS",
        };
        let polite: Option<&Polite> = if opts.polite { l.polite.as_ref() } else { None };
        let subj_person: String = if c.imperative { polite.map(|p| p.person.clone()).unwrap_or_else(|| "2SG".into()) }
            else if c.subject.as_ref().map(|s| s.and.is_some() && !s.one_thing).unwrap_or(false) { self.coordinated_person(c.subject.as_ref().unwrap(), opts) }
            else if let Some(p) = c.subject.as_ref().and_then(|s| s.pron.as_ref()) { self.pronoun_for(p, opts).person }
            else if c.subject.as_ref().map(|s| s.plural).unwrap_or(false) { "3PL".into() } else { "3SG".into() };
        let obj_person: Option<String> = match &c.object { Some(o) => Some(match &o.pron { Some(p) => self.pronoun_for(p, opts).person, None => "3SG".into() }), None => None };
        let class = l.class_for(&e);
        let cls_obj = self.cells_of_class(&class);
        let cells_has = |cell: &str| cls_obj.map(|x| x.has(cell)).unwrap_or(false);
        let absolutive = l.agreement_abs && obj_person.is_some() && !incorporated;
        let agree: String = if absolutive { obj_person.clone().unwrap() } else { subj_person.clone() };
        let mut cell: Option<String> = None;
        let mood = c.mood.clone().unwrap_or_else(|| "IND".into());
        let addressee = c.addressee.clone().unwrap_or_else(|| if opts.addressee == "several" { "PL".into() } else { "SG".into() });
        let mut pre: Vec<Word> = vec![];
        let mut post: Vec<Word> = vec![];
        let mut proh: Option<Proh> = None;
        let mut drop_subject = false;
        let hort_word = || l.entries.iter().find(|x| x.mood.as_deref() == Some("HORT") && !x.retired).map(|h| self.make_word(h, None, "HORT"));
        let cats_irr_sbjv = l.cats["moods"]["irrealis"]["series"].as_str() == Some("SBJV");
        let irrealis_cell = |person: &str| -> Option<String> { let k = format!("IRR.{person}"); if cells_has(&k) { Some(k) } else { None } };
        if mood == "IMP" || mood == "PROH" {
            if mood == "PROH" { let p = self.prohibitive_form(&class, &addressee, polite); cell = p.cell.clone(); proh = Some(p); }
            else { cell = self.command_cell(&class, &addressee, polite); }
            if let Some(p) = polite { if p.person.starts_with('3') { if let Some(pw) = self.lookup("you (polite)", None) { post.push(self.make_word(&pw, None, "you.POL")); } } }
        } else if mood == "HORT" || mood == "JUSS" || mood == "OPT" {
            let person = if mood == "HORT" { "1PL".to_string() } else { subj_person.clone() };
            cell = irrealis_cell(&person);
            if cell.is_some() && mood == "HORT" { drop_subject = true; }
            if cell.is_none() {
                if let Some(h) = hort_word() { if l.syn("auxiliary") == "VAux" { post.push(h); } else { pre.push(h); } }
                let k = format!("PRS.{person}");
                cell = if cells_has(&k) { Some(k) } else { None };
            }
        } else if mood == "IRR" && cats_irr_sbjv && irrealis_cell(&subj_person).is_some() {
            cell = irrealis_cell(&subj_person);
        } else {
            let t = if mood == "IRR" { if tenses.contains("FUT") { "FUT" } else { "PRS" } } else { tense };
            let trans = match &obj_person { Some(op) if !incorporated && !subj_person.ends_with("PL") && !op.ends_with("PL") => Some(format!("{t}.{subj_person}>{op}")), _ => None };
            if let Some(tr) = trans.as_ref().filter(|x| cells_has(x)) { cell = Some(tr.clone()); }
            else if cells_has(&format!("{t}.{agree}")) { cell = Some(format!("{t}.{agree}")); }
            else if cells_has(&format!("PRS.{agree}")) { cell = Some(format!("PRS.{agree}")); }
            if cell.is_some() && !absolutive {
                if let Some(sp) = c.subject.as_ref().and_then(|s| s.pron.as_ref().map(|p| (s, p))) {
                    if sp.0.and.is_none() && !(opts.polite && test(r"^you", &sp.1.gloss)) {
                        if let Some(d) = &opts.discourse { if d.borrow().as_deref() == subject_key(c).as_deref() && subject_key(c).is_some() && l.rich { drop_subject = true; } }
                    }
                }
            }
        }
        if c.infinitive { cell = None; }
        let mut verb = self.make_word(&e, cell.as_deref(), &gloss);
        verb.verb = true;
        if let Some(cl) = &cell { if cl.contains('>') { verb.object_on_verb = true; } }
        if let Some(cl) = &cell { if is_mood_cell(cl) { verb.gloss = verb.gloss.replacen(cl.as_str(), &self.cell_label(cl), 1); } }
        if mood == "IND" && cell.as_deref() == Some(&format!("PRS.{agree}")) && tense != "PRS" { verb.gloss = verb.gloss.replacen(&format!("PRS.{agree}"), &format!("{tense}.{agree}"), 1); }
        let special_neg = proh.as_ref().map(|p| p.neg != "normal").unwrap_or(false);
        let not_e = if c.neg && !special_neg { self.lookup("not", None) } else { None };
        let not: Option<Word> = not_e.as_ref().map(|n| self.make_word(n, None, "not"));
        let neg: Option<String> = if c.neg && !special_neg { Some(match l.syn("negation").as_str() { "" => "before".to_string(), s => s.to_string() }) } else { None };
        if c.neg && !special_neg && not.is_none() { opts.miss("not"); }
        if special_neg {
            let p = proh.as_ref().unwrap();
            let m = l.entries.iter().find(|x| x.mood.as_deref() == Some("PROH") && !x.retired);
            let pw = m.map(|m| self.make_word(m, None, "PROH"));
            let wh = if p.neg == "auxiliary" { "before".to_string() } else { p.strategy.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| match l.syn("negation").as_str() { "" => "before".to_string(), s => s.to_string() }) };
            if let Some(pw) = pw {
                if wh == "prefix" { let g = format!("PROH-{}", verb.gloss); verb = self.fuse(&pw, &verb, &g); }
                else if wh == "suffix" { let g = format!("{}-PROH", verb.gloss); verb = self.fuse(&verb, &pw, &g); }
                else if wh == "after" { post.insert(0, pw); }
                else { pre.insert(0, pw); }
            }
        }
        if let (Some(n), Some(ng)) = (&not, &neg) {
            if ng == "prefix" { let g = format!("NEG-{}", verb.gloss); verb = self.fuse(n, &verb, &g); }
            if ng == "suffix" { let g = format!("{}-NEG", verb.gloss); verb = self.fuse(&verb, n, &g); }
        }
        let mut neg_verb: Option<Word> = None;
        if let (Some(_), Some(ng), Some(ce), Some(ne)) = (&not, &neg, &cell, &not_e) {
            if ng == "aux" && cells_has(ce) {
                let mut ent = (**ne).clone(); ent.pos = "v".into(); ent.class = class.clone();
                let mut nv = self.make_word(&ent, Some(ce), "NEG");
                nv.verb = true;
                if is_mood_cell(ce) { nv.gloss = nv.gloss.replacen(ce.as_str(), &self.cell_label(ce), 1); }
                if mood == "IND" && ce.as_str() == format!("PRS.{agree}") && tense != "PRS" { nv.gloss = nv.gloss.replacen(&format!("PRS.{agree}"), &format!("{tense}.{agree}"), 1); }
                neg_verb = Some(nv);
                let mut v2 = self.make_word(&e, None, &gloss);
                v2.gloss = format!("{}.CNG", short_gloss(&gloss));
                verb = v2;
            }
        }
        if mood == "IND" && !c.question && !c.infinitive {
            let wanted: Option<String> = c.evidence.clone().filter(|x| !x.is_empty()).or_else(|| if !opts.evidence.is_empty() && opts.evidence != "auto" { Some(opts.evidence.clone()) } else { None });
            let term = wanted.as_ref().and_then(|w| self.choose_term(w));
            let auto = if wanted.is_none() { self.choose_term("seen") } else { None };
            let use_ = term.clone().or_else(|| auto.filter(|a| a.coding == "affix" && tense == "PST"));
            if let Some(u) = use_ {
                let label = u.term.clone();
                if u.coding == "particle" || u.coding == "affix" {
                    let m = l.entries.iter().find(|x| Some(&x.id) == u.marker.as_ref() && !x.retired).cloned();
                    let mw = m.as_ref().map(|m| self.make_word(m, None, &label));
                    if let (Some(mw), true) = (&mw, u.coding == "affix") {
                        if m.as_ref().unwrap().bound.as_deref() == Some("prefix") { let g = format!("{}-{}", label, verb.gloss); verb = self.fuse(mw, &verb, &g); }
                        else { let g = format!("{}-{}", verb.gloss, label); verb = self.fuse(&verb, mw, &g); }
                    } else if let Some(mw) = mw { out.evid_particle = Some((mw, u.position.clone().filter(|p| !p.is_empty()).unwrap_or_else(|| "final".into()))); }
                } else if u.coding == "tense" && (tense == "PST" || tense == "PRF" || tense == "PFV") && !u.by_contrast {
                    let nfh = format!("{}.{}", u.slot.clone().unwrap_or_default(), subj_person);
                    if cells_has(&nfh) {
                        let mut v = self.make_word(&e, Some(&nfh), &gloss); v.verb = true;
                        v.gloss = v.gloss.replacen(&nfh, &format!("NFH.{subj_person}"), 1);
                        verb = v;
                    }
                } else if u.coding == "modal" {
                    let irr = format!("IRR.{subj_person}");
                    if cells_has(&irr) {
                        let mut v = self.make_word(&e, Some(&irr), &gloss); v.verb = true;
                        v.gloss = v.gloss.replacen(&irr, &format!("SBJV.{subj_person}.REP"), 1);
                        verb = v;
                    }
                }
            }
        }
        let q_e = if c.question { self.lookup("question particle", None) } else { None };
        if let Some(q) = &q_e {
            if l.syn("polar") == "verb-suffix" {
                let qw = self.make_word(q, None, "Q");
                if let Some(nv) = neg_verb.take() { let g = format!("{}-Q", nv.gloss); let mut f = self.fuse(&nv, &qw, &g); f.verb = true; neg_verb = Some(f); }
                else { let g = format!("{}-Q", verb.gloss); verb = self.fuse(&verb, &qw, &g); }
            }
        }
        let mut words: Vec<Word> = vec![];
        words.extend(pre);
        let aux_final = l.syn("auxiliary") == "VAux";
        let negs = neg.as_deref();
        if let Some(n) = &not { if negs == Some("before") || (negs == Some("aux") && neg_verb.is_none()) { words.push(n.clone()); } }
        if let Some(n) = &not { if negs == Some("double") { words.push(n.clone()); } }
        if let Some(nv) = &neg_verb { if !aux_final { words.push(nv.clone()); } }
        words.push(verb.clone());
        if let Some(nv) = &neg_verb { if aux_final { words.push(nv.clone()); } }
        if let Some(n) = &not { if negs == Some("after") { words.push(n.clone()); } }
        if not.is_some() && negs == Some("double") { if let Some(no) = self.lookup("nothing", None) { words.push(self.make_word(&no, None, "NEG2")); } }
        words.extend(post);
        for g in [c.complement.as_ref(), c.complement2.as_ref()].into_iter().flatten().filter(|g| !g.is_empty()) {
            words.push(match self.lookup(g, None) { Some(ce) => self.make_word(&ce, None, g), None => { opts.miss(g); foreign(g) } });
        }
        out.words = words; out.incorporated = incorporated; out.drop_subject = drop_subject;
        out
    }

    pub fn render_clause(&self, c: &Clause, opts_in: &Opts) -> Vec<Word> {
        let l = self.l;
        let mut opts = opts_in.clone();
        if c.hortative && (opts.we.is_empty() || opts.we == "auto") { opts.we = "inclusive".into(); }
        let opts = &opts;
        let transitive = c.object.is_some();
        let v = self.render_verb(c, opts);
        let mut s_words: Vec<Word> = if c.imperative || c.subject_shared || v.drop_subject { vec![] } else { let mut o = opts.clone(); o.transitive = transitive; self.render_np(c.subject.as_ref(), "subject", &o) };
        let mut second_position: Option<Word> = None;
        if let Some(sub) = &l.subj_cl {
            if sub.stage == "clitic" && c.subject.as_ref().map(|s| s.pron.is_some() && s.and.is_none()).unwrap_or(false) && s_words.len() == 1 && s_words[0].form.as_ref().map(|f| f.len() > 1).unwrap_or(false) {
                let form = l.reduce(s_words[0].form.as_ref().unwrap(), "prefix");
                let mut cl = s_words[0].clone();
                cl.uid = next_uid();
                cl.ipa = l.ipa_of(&form); cl.spelling = l.spell(&form); cl.gloss = format!("{}=", s_words[0].gloss); cl.clitic = true; cl.form = Some(form);
                if sub.host == "second" { second_position = Some(cl); s_words = vec![]; } else { s_words = vec![cl]; }
            }
        }
        let o_words: Vec<Word> = if v.incorporated || c.object_gap { vec![] } else { self.render_np(c.object.as_ref(), "object", opts) };
        let mut p_words: Vec<Word> = vec![];
        if let Some(pred) = &c.predicate {
            if let Some(adj) = &pred.adj {
                if c.very_predicate { p_words.push(self.say("very", opts)); }
                p_words.push(self.say(adj, opts));
                for m in &pred.more { p_words.push(self.say(&m.link, opts)); p_words.push(self.say(&m.adj, opts)); }
            } else if pred.np.is_some() { p_words = self.render_np(pred.np.as_ref(), "predicate", opts); }
        }
        let mut x_words: Vec<Word> = vec![];
        if let Some(rec) = &c.recipient { let mut o = opts.clone(); o.cases = vec!["DAT".into(), "ALL".into()]; o.adp = Some("towards".into()); x_words.extend(self.render_np(Some(rec), "oblique", &o)); }
        for ob in &c.obliques {
            let p = eng().preps.get(&ob.prep).cloned().unwrap_or_else(|| Prep { cases: vec![], adp: Some(ob.prep.clone()), motion_cases: None });
            if let Some(j) = ob.join.as_ref().filter(|j| !j.is_empty()) { if let Some(je) = self.lookup(j, None) { x_words.push(self.make_word(&je, None, j)); } }
            let cases: Vec<String> = if ob.prep == "to" && c.verb.as_deref().map(|v| eng().s.motion.contains(v)).unwrap_or(false) { p.motion_cases.clone().unwrap_or_default() }
                else if ob.prep == "with" && ob.np.pron.is_some() { vec!["COM".into(), "INS".into()] } else { p.cases.clone() };
            let mut o = opts.clone(); o.cases = cases; o.adp = p.adp.clone();
            x_words.extend(self.render_np(Some(&ob.np), "oblique", &o));
        }
        if let Some(said) = &c.said { x_words.extend(self.render_clause(said, opts)); }
        for sc in &c.scores { x_words.push(proper_word(sc)); }
        if let Some(pc) = &c.purpose {
            let pw = self.render_clause(pc, opts);
            let fe = if c.purpose_kind.as_deref() == Some("purpose") { self.lookup("for", None) } else { None };
            let f = fe.map(|fe| self.make_word(&fe, None, "for"));
            match f {
                Some(f) => if l.order_of("adposition") == "postposition" { x_words.extend(pw); x_words.push(f); } else { x_words.push(f); x_words.extend(pw); },
                None => x_words.extend(pw),
            }
        }
        let adverbs: Vec<Word> = c.adverbs.iter().map(|w| self.say(w, opts)).collect();
        let order = l.syn("order");
        let order: &[char] = match order.as_str() { "SOV" => &['S', 'O', 'X', 'V'], "VSO" => &['V', 'S', 'O', 'X'], "VOS" => &['V', 'O', 'X', 'S'], "OVS" => &['O', 'X', 'V', 'S'], "OSV" => &['O', 'X', 'S', 'V'], _ => &['S', 'V', 'O', 'X'] };
        let mut ox: Vec<Word> = o_words.clone(); ox.extend(p_words.iter().cloned());
        let mut words: Vec<Word> = vec![];
        for k in order { match k { 'S' => words.extend(s_words.iter().cloned()), 'V' => words.extend(v.words.iter().cloned()), 'O' => words.extend(ox.iter().cloned()), _ => words.extend(x_words.iter().cloned()) } }
        let mut wh_front: Vec<Word> = vec![];
        let is_wh = |n: Option<&Np>| n.map(|n| n.is_wh).unwrap_or(false);
        if c.wh.is_some() && c.wh_np {
            let front: &Vec<Word> = if is_wh(c.object.as_ref()) { &o_words } else if is_wh(c.predicate.as_ref().and_then(|p| p.np.as_ref())) { &p_words } else if is_wh(c.subject.as_ref()) { &s_words } else { &Vec::new() };
            if l.syn("question") != "final" && !front.is_empty() {
                wh_front = front.clone();
                words.retain(|w| !front.iter().any(|f| f.uid == w.uid));
            }
        } else if let Some(wh) = &c.wh {
            let wh_w = self.say(wh, opts);
            let with_adj: Vec<Word> = if c.wh_adj.is_some() && c.predicate.as_ref().and_then(|p| p.adj.as_ref()) == c.wh_adj.as_ref() { p_words.clone() } else { vec![] };
            if l.syn("question") == "final" { words.push(wh_w); }
            else { wh_front = std::iter::once(wh_w).chain(with_adj.iter().cloned()).collect(); words.retain(|w| !with_adj.iter().any(|f| f.uid == w.uid)); }
        }
        let mut all: Vec<Word> = wh_front; all.extend(adverbs); all.extend(words);
        let mut words = all;
        if let Some((word, position)) = &v.evid_particle {
            if position == "initial" { words.insert(0, word.clone()); }
            else if position == "second" && words.len() > 1 { words.insert(1, word.clone()); }
            else { words.push(word.clone()); }
        }
        if c.question {
            let q = self.lookup("question particle", None).map(|qe| self.make_word(&qe, None, "Q"));
            let polar = l.syn("polar");
            if polar == "particle-final" && q.is_some() { words.push(q.unwrap()); }
            else if polar == "particle-initial" && q.is_some() { words.insert(0, q.unwrap()); }
            else if polar == "particle-second" && q.is_some() { let at = std::cmp::min(1, words.len()); words.insert(at, q.unwrap()); }
            else if polar == "inversion" {
                if let Some(vi) = words.iter().position(|w| w.verb) { if vi > 0 { let w = words.remove(vi); words.insert(0, w); } }
            }
        }
        let mut pre: Vec<Word> = vec![];
        for g in &c.interjections { pre.push(self.say(g, opts)); }
        let mut post: Vec<Word> = vec![];
        if c.comp && c.wh.is_none() {
            let how = self.complementiser_for();
            let e = how.word.as_ref().and_then(|w| self.lookup(w, None));
            if let Some(e) = e { let w = self.make_word(&e, None, "COMP"); if how.final_ { post.push(w); } else { pre.push(w); } }
        } else if let Some(link) = c.link.as_ref().filter(|_| !c.comp) {
            let lw = eng().link_words.get(link).cloned().unwrap_or_else(|| link.clone());
            if let Some(e) = self.lookup(&lw, None) { pre.push(self.make_word(&e, None, link)); }
        }
        if let Some(sp) = second_position { if words.is_empty() { words = vec![sp]; } else { words.insert(1, sp); } }
        if let Some(d) = &opts.discourse { if !c.imperative { *d.borrow_mut() = subject_key(c); } }
        let mut r = pre; r.extend(words); r.extend(post);
        r
    }
}

#[derive(Default)]
pub struct VerbOut { pub words: Vec<Word>, pub incorporated: bool, pub drop_subject: bool, pub evid_particle: Option<(Word, String)> }
pub struct Proh { pub cell: Option<String>, pub neg: String, pub strategy: Option<String> }

pub fn subject_key(c: &Clause) -> Option<String> {
    let s = c.subject.as_ref()?;
    if c.imperative { return None; }
    Some(match (&s.pron, &s.and) { (Some(p), None) => format!("pron:{}", p.gloss), _ => "np".into() })
}

pub struct Sent { pub english: String, pub spelling: String, pub ipa: String, pub gloss: String }

/// translate(): the sentences of an analysis in one language.
pub fn translate(l: &Lang, an: &Analysis) -> (Vec<Sent>, Vec<String>) {
    let r = Render::new(l);
    let missing = Rc::new(RefCell::new(an.missing.clone()));
    let discourse = Rc::new(RefCell::new(None));
    let mut out = vec![];
    for s in &an.sentences {
        let opts = Opts { missing: missing.clone(), discourse: Some(discourse.clone()), polite: false, we: "auto".into(), addressee: "auto".into(), evidence: "auto".into(), transitive: false, cases: vec![], adp: None };
        let mut clauses: Vec<Vec<Word>> = s.clauses.iter().map(|c| r.render_clause(c, &opts)).collect();
        let unsaid = s.clauses.iter().any(|c| c.evidence.is_some()) && !clauses.is_empty() && s.clauses.iter().all(|c| c.evidence.is_none() || r.unsaid_for(c));
        if unsaid {
            let kind = s.clauses.iter().find(|c| c.evidence.is_some()).and_then(|c| c.evidence.clone()).unwrap();
            let frame = if kind == "reported" { frame_clause("they", "3PL", "say") } else { frame_clause("it", "3SG", "seem") };
            clauses.insert(0, r.render_clause(&frame, &opts));
        }
        if let Some(voc) = &s.vocative {
            let mut o = opts.clone(); o.cases = vec!["VOC".into(), "NOM".into(), "ABS".into()]; o.adp = None;
            let v = r.render_np(Some(voc), "oblique", &o);
            if !v.is_empty() {
                match s.vocative_at.as_deref() { Some("end") => clauses.push(v), Some("second") if !clauses.is_empty() => clauses.insert(1, v), _ => clauses.insert(0, v) }
            }
        }
        let joined = clauses.iter().map(|ws| ws.iter().map(|w| w.spelling.as_str()).collect::<Vec<_>>().join(" ")).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ");
        let spelling = if joined.is_empty() { String::new() } else {
            let mut ch = joined.chars();
            let f = ch.next().unwrap();
            format!("{}{}{}", f.to_uppercase(), ch.as_str(), if s.question { "?" } else if s.english.ends_with('!') { "!" } else { "." })
        };
        out.push(Sent {
            english: s.english.clone(), spelling,
            ipa: clauses.iter().map(|ws| ws.iter().map(|w| w.ipa.as_str()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" | "),
            gloss: clauses.iter().map(|ws| ws.iter().map(|w| w.gloss.as_str()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" | "),
        });
    }
    let miss: Vec<String> = missing.borrow().iter().filter(|w| !test(r"^[A-Z]", w)).cloned().collect();
    (out, miss)
}

fn frame_clause(pron: &str, person: &str, verb: &str) -> Clause {
    let mut c = Clause::new();
    c.subject = Some(Np { pron: Some(Pron { gloss: pron.into(), person: person.into(), inclusive: false }), ..Default::default() });
    c.verb = Some(verb.into());
    c
}

impl<'a> Render<'a> {
    fn unsaid_for(&self, c: &Clause) -> bool {
        let term = c.evidence.as_ref().and_then(|e| self.choose_term(e));
        match term { None => true, Some(t) => if t.coding == "tense" { !(c.tense == "PST" || c.tense == "PRF") } else { false } }
    }
}

#[allow(dead_code)]
fn _unused(_: &Value) {}
#[allow(dead_code)]
fn _d() { let _ = derive; }
