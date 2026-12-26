//! js/engine/lexicon/calendar.js: numbers, months, weekdays and dates in a language's own words, as it now stands.
use super::compounds::first_syllables;
use crate::features::word_to_ipa;
use crate::js::JsStr;
use crate::phonology::phonotactics::{repair_hiatus, syllabify, PtView};
use crate::phonology::romanise::Romanisation;
use crate::rng::derive_js;
use crate::types::{truthy, Entry, LangState, Ph};
use crate::fx::IndexMap;
use serde_json::{json, Value};

pub const MONTH_MEANINGS: [&str; 12] = ["snow", "frost", "wind", "rain", "flower", "grass", "hot", "harvest", "fruit", "leaf", "fog", "dark"];
pub const ENGLISH_MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const ELEMENT_DAYS: [&str; 7] = ["sun", "moon", "fire", "water", "tree", "gold", "earth"];
pub(crate) const UNITS: [&str; 10] = ["", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
const TENS: [&str; 10] = ["", "ten", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];

/// What calendar.js and people.js read of a language state: its entries, phonotactics, romanisation (its spell)
/// and two of its syntax parameters (`state.syntax?.adjective`, `state.syntax?.genitive`).
pub struct StateView<'a> {
    pub entries: &'a [Entry],
    pub pt: PtView,
    pub romanisation: Romanisation,
    pub adjective: Option<String>,
    pub genitive: Option<String>,
}

impl<'a> StateView<'a> {
    pub fn of(state: &'a LangState) -> StateView<'a> {
        StateView {
            entries: &state.entries,
            pt: PtView::from(&state.phonotactics),
            romanisation: Romanisation::from_value(&state.romanisation).expect("romanisation"),
            adjective: state.syntax.as_ref().map(|s| s.adjective.clone()),
            genitive: state.syntax.as_ref().map(|s| s.genitive.clone()),
        }
    }
    /// `state.syntax?.adjective !== 'NAdj'`: the modifier first.
    pub fn mod_first(&self) -> bool { self.adjective.as_deref() != Some("NAdj") }
}

/// A family's calendar customs.
#[derive(Clone, Debug, PartialEq)]
pub struct CalendarCustoms { pub weekdays: String, pub date_order: String }

impl CalendarCustoms {
    pub fn to_value(&self) -> Value { json!({"weekdays": self.weekdays, "dateOrder": self.date_order}) }
}

/// `calendarCustoms(familySeed)`.
pub fn calendar_customs(family_seed: &dyn JsStr) -> CalendarCustoms {
    let mut r = derive_js(&[family_seed, &"calendar-customs"]);
    let x = r.float(0.0, 1.0);
    let weekdays = if r.bool(0.55) { "elements" } else { "numbered" };
    CalendarCustoms { weekdays: weekdays.into(), date_order: (if x < 0.6 { "dmy" } else if x < 0.85 { "ymd" } else { "mdy" }).into() }
}

/// The live entries by gloss, a core entry winning over another (wordsOf's `by`).
pub(crate) fn words_by<'a>(entries: &'a [Entry]) -> IndexMap<&'a str, &'a Entry> {
    let mut by: IndexMap<&str, &Entry> = IndexMap::default();
    for e in entries.iter().filter(|e| !e.retired() && !truthy(e.get("paradigm")) && !e.form.is_empty()) {
        let replace = match by.get(e.gloss.as_str()) { None => true, Some(o) => e.core && !o.core };
        if replace { by.insert(e.gloss.as_str(), e); }
    }
    by
}

/// Words said one after another: `{forms, ipa, spelling}`.
#[derive(Clone, Debug)]
pub struct Said { pub forms: Vec<Vec<Ph>>, pub ipa: String, pub spelling: String }

pub(crate) fn say(st: &StateView, forms: Vec<Vec<Ph>>) -> Said {
    let ipa = forms.iter().map(|f| word_to_ipa(f)).collect::<Vec<_>>().join(" ");
    let spelling = forms.iter().map(|f| st.romanisation.spell(f)).collect::<Vec<_>>().join(" ");
    Said { forms, ipa, spelling }
}

fn said_value(o: &mut serde_json::Map<String, Value>, s: &Said) {
    o.insert("forms".into(), serde_json::to_value(&s.forms).unwrap());
    o.insert("ipa".into(), json!(s.ipa));
    o.insert("spelling".into(), json!(s.spelling));
}

/// A word-sign's meaning: `{form, concept}`.
#[derive(Clone, Debug)]
pub struct Sign { pub form: Vec<Ph>, pub concept: String }

fn signs_value(signs: &[Sign]) -> Value {
    Value::Array(signs.iter().map(|s| json!({"form": serde_json::to_value(&s.form).unwrap(), "concept": s.concept})).collect())
}

fn compound(pt: &PtView, a: &[Ph], b: &[Ph]) -> Vec<Ph> {
    let syl = syllabify(a, pt);
    let mut first = if syl.len() > 2 { first_syllables(&syl, 2) } else { a.to_vec() };
    first.extend(b.iter().cloned());
    repair_hiatus(&first, Some(pt))
}

/// A number as said: `{forms, ipa, spelling, glosses, signs}`.
#[derive(Clone, Debug)]
pub struct NumberWords { pub said: Said, pub glosses: Vec<String>, pub signs: Vec<Sign> }

impl NumberWords {
    pub fn to_value(&self) -> Value {
        let mut o = serde_json::Map::new();
        said_value(&mut o, &self.said);
        o.insert("glosses".into(), json!(self.glosses));
        o.insert("signs".into(), signs_value(&self.signs));
        Value::Object(o)
    }
}

/// `UNITS[i]` / `TENS[i]` for a JS number index (undefined beyond the table).
fn at(table: &[&'static str; 10], i: f64) -> Option<&'static str> {
    if i >= 0.0 && i < 10.0 && i.fract() == 0.0 { Some(table[i as usize]) } else { None }
}

fn part_of(mut m: f64) -> Vec<Option<&'static str>> {
    let mut out = vec![];
    if m >= 100.0 { out.push(at(&UNITS, (m / 100.0).floor())); out.push(Some("hundred")); m %= 100.0; }
    if m >= 10.0 { out.push(at(&TENS, (m / 10.0).floor())); m %= 10.0; }
    if m != 0.0 && !m.is_nan() { out.push(at(&UNITS, m)); }
    out
}

/// `numberWords(state, n)`: None where a word is missing (or n is 0).
pub fn number_words(st: &StateView, n: f64) -> Option<NumberWords> {
    let by = words_by(st.entries);
    let mut glosses: Vec<Option<&'static str>> = vec![];
    let mut rest = n.abs().floor();
    if rest == 0.0 { return None; }
    let th = (rest / 1000.0).floor(); rest %= 1000.0;
    let hu = (rest / 100.0).floor(); rest %= 100.0;
    let truthy_num = |x: f64| x != 0.0 && !x.is_nan();
    if truthy_num(th) { if th == 1.0 { glosses.push(Some("thousand")); } else { glosses.extend(part_of(th)); glosses.push(Some("thousand")); } }
    if truthy_num(hu) { if hu == 1.0 { glosses.push(Some("hundred")); } else { glosses.push(at(&UNITS, hu)); glosses.push(Some("hundred")); } }
    glosses.extend(part_of(rest));
    let glosses: Vec<&str> = glosses.into_iter().flatten().filter(|g| !g.is_empty()).collect();
    let mut entries = vec![];
    for g in &glosses { entries.push(*by.get(g)?); }
    Some(NumberWords {
        said: say(st, entries.iter().map(|e| e.form.clone()).collect()),
        glosses: glosses.iter().map(|g| g.to_string()).collect(),
        signs: entries.iter().map(|e| Sign { form: e.form.clone(), concept: e.gloss.clone() }).collect(),
    })
}

/// A month, or a weekday: its name, or `missing`.
#[derive(Clone, Debug)]
pub struct Named { pub english: Option<String>, pub meaning: String, pub form: Option<Vec<Ph>>, pub said: Option<Said>, pub signs: Vec<Sign> }

impl Named {
    pub fn missing(&self) -> bool { self.form.is_none() }
    pub fn to_value(&self) -> Value {
        let mut o = serde_json::Map::new();
        if let Some(e) = &self.english { o.insert("english".into(), json!(e)); }
        o.insert("meaning".into(), json!(self.meaning));
        match (&self.form, &self.said) {
            (Some(f), Some(s)) => {
                o.insert("form".into(), serde_json::to_value(f).unwrap());
                said_value(&mut o, s);
                o.insert("signs".into(), signs_value(&self.signs));
            }
            _ => { o.insert("missing".into(), Value::Bool(true)); }
        }
        Value::Object(o)
    }
}

/// `monthNames(state)`.
pub fn month_names(st: &StateView) -> Vec<Named> {
    let by = words_by(st.entries);
    let moon = by.get("moon").or_else(|| by.get("month")).copied();
    let mod_first = st.mod_first();
    MONTH_MEANINGS.iter().enumerate().map(|(i, g)| {
        let e = by.get(g).copied();
        let (Some(e), Some(moon)) = (e, moon) else { return Named { english: Some(ENGLISH_MONTHS[i].into()), meaning: g.to_string(), form: None, said: None, signs: vec![] } };
        let form = if mod_first { compound(&st.pt, &e.form, &moon.form) } else { compound(&st.pt, &moon.form, &e.form) };
        let pair = if mod_first { [e, moon] } else { [moon, e] };
        Named { english: Some(ENGLISH_MONTHS[i].into()), meaning: format!("{} moon", g), said: Some(say(st, vec![form.clone()])), form: Some(form),
            signs: pair.iter().map(|x| Sign { form: x.form.clone(), concept: x.gloss.clone() }).collect() }
    }).collect()
}

/// `weekdayNames(state, customs)`.
pub fn weekday_names(st: &StateView, customs: &CalendarCustoms) -> Vec<Named> {
    let by = words_by(st.entries);
    let day = by.get("day").copied();
    let mod_first = st.mod_first();
    let elements = customs.weekdays == "elements";
    ELEMENT_DAYS.iter().enumerate().map(|(i, g)| {
        let e = if elements { by.get(g).copied() } else { by.get(UNITS[i + 1]).copied() };
        let (Some(e), Some(day)) = (e, day) else { return Named { english: None, meaning: g.to_string(), form: None, said: None, signs: vec![] } };
        let form = if mod_first { compound(&st.pt, &e.form, &day.form) } else { compound(&st.pt, &day.form, &e.form) };
        let pair = if mod_first { [e, day] } else { [day, e] };
        Named { english: None, meaning: if elements { format!("{} day", g) } else { format!("day {}", UNITS[i + 1]) },
            said: Some(say(st, vec![form.clone()])), form: Some(form), signs: pair.iter().map(|x| Sign { form: x.form.clone(), concept: x.gloss.clone() }).collect() }
    }).collect()
}

/// A date written out.
#[derive(Clone, Debug)]
pub struct DateWords { pub spelling: String, pub ipa: String, pub order: String, pub d: NumberWords, pub m: Named, pub y: NumberWords, pub signs: Vec<Sign> }

impl DateWords {
    pub fn to_value(&self) -> Value {
        json!({"spelling": self.spelling, "ipa": self.ipa, "order": self.order,
            "parts": {"d": self.d.to_value(), "m": self.m.to_value(), "y": self.y.to_value()}, "signs": signs_value(&self.signs)})
    }
}

/// `dateWords(state, customs, {day, month, year})`.
pub fn date_words(st: &StateView, customs: &CalendarCustoms, day: f64, month: f64, year: f64) -> Option<DateWords> {
    let d = number_words(st, day);
    let y = number_words(st, year);
    let months = month_names(st);
    let mi = month - 1.0;
    let m = if mi >= 0.0 && mi.fract() == 0.0 && (mi as usize) < months.len() { Some(months[mi as usize].clone()) } else { None };
    let (Some(d), Some(y), Some(m)) = (d, y, m) else { return None };
    if m.missing() { return None; }
    let (mut spelling, mut ipa, mut signs) = (vec![], vec![], vec![]);
    for k in customs.date_order.chars() {
        let (sp, ip, sg): (&str, &str, &[Sign]) = match k {
            'd' => (&d.said.spelling, &d.said.ipa, &d.signs),
            'y' => (&y.said.spelling, &y.said.ipa, &y.signs),
            _ => (&m.said.as_ref().unwrap().spelling, &m.said.as_ref().unwrap().ipa, &m.signs),
        };
        spelling.push(sp.to_string()); ipa.push(ip.to_string()); signs.extend(sg.iter().cloned());
    }
    Some(DateWords { spelling: spelling.join(" "), ipa: ipa.join(" "), order: customs.date_order.clone(), d, m, y, signs })
}

/// `oldMonths(state, familySeed, {tropical})`: the family's other calendar, `{kind, months}`.
pub fn old_months(st: &StateView, family_seed: &dyn JsStr, tropical: bool) -> Value {
    let by = words_by(st.entries);
    let moon = by.get("moon").or_else(|| by.get("month")).copied();
    let kinds = crate::text::living::data()["OLD_CALENDARS"].as_array().unwrap();
    let mut x = derive_js(&[family_seed, &"old-calendar"]).float(0.0, 1.0);
    let kind = kinds.iter().find(|c| { x -= c["share"].as_f64().unwrap(); x < 0.0 }).unwrap_or(&kinds[kinds.len() - 1]);
    let id = kind["id"].as_str().unwrap();
    let mod_first = st.mod_first();
    let list = &crate::text::living::data()["OLD_MONTHS"][if id == "farm" && tropical { "farmWet" } else { id }];
    let months: Vec<Value> = ENGLISH_MONTHS.iter().enumerate().map(|(i, english)| {
        let mut o = serde_json::Map::new();
        o.insert("english".into(), json!(english));
        let mut put = |meaning: String, said: Option<(Said, Vec<Sign>)>| {
            o.insert("meaning".into(), json!(meaning));
            match said {
                Some((s, signs)) => { said_value(&mut o, &s); o.insert("signs".into(), signs_value(&signs)); }
                None => { o.insert("missing".into(), Value::Bool(true)); }
            }
        };
        let sign = |e: &Entry| Sign { form: e.form.clone(), concept: e.gloss.clone() };
        if id == "numbered" {
            // eleven and twelve are said as two words, so a numbered month is a phrase, not a compound
            let said = number_words(st, (i + 1) as f64).zip(moon).map(|(n, moon)| {
                let (mut forms, mut signs) = (n.said.forms, n.signs);
                let at = if mod_first { forms.len() } else { 0 };
                forms.insert(at, moon.form.clone());
                signs.insert(if mod_first { signs.len() } else { 0 }, sign(moon));
                (say(st, forms), signs)
            });
            put(format!("moon {}", i + 1), said);
        } else {
            let g = list[i].as_str().unwrap();
            let said = by.get(g).copied().zip(moon).map(|(e, moon)| {
                let (a, b) = if mod_first { (e, moon) } else { (moon, e) };
                (say(st, vec![compound(&st.pt, &a.form, &b.form)]), vec![sign(a), sign(b)])
            });
            put(format!("{g} moon"), said);
        }
        Value::Object(o)
    }).collect();
    json!({"kind": kind, "months": months})
}
