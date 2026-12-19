//! js/engine/lexicon/people.js: people's names (given, family, a parent's name) by each family's customs, made
//! from the language's own words when asked for.
use super::calendar::{words_by, StateView};
use super::compounds::first_syllables;
use crate::features::word_to_ipa;
use crate::js::{self, JsStr};
use crate::phonology::phonotactics::{repair_clusters, repair_hiatus, syllabify, PtView};
use crate::rng::{derive_js, Rng};
use crate::types::{truthy, Entry, Ph};
use indexmap::IndexSet;
use serde_json::{json, Value};

pub const SURNAMES_FROM: f64 = 1150.0;
const QUALITY: &[&str] = &["bright", "strong", "brave", "good", "beautiful", "wise", "kind", "true", "holy", "young", "rich", "famous"];
const THING: &[&str] = &["peace", "joy", "war", "battle", "gold", "silver", "iron", "sun", "moon", "star", "flower", "light", "victory", "people", "home", "land", "dawn", "fire", "sea", "wind", "snow", "sky", "honour", "faith", "love", "hope", "truth", "wealth", "heaven"];
const HEAD: &[&str] = &["wolf", "bear", "eagle", "lion", "horse", "hawk", "deer", "spear", "shield", "sword", "guard", "friend", "king", "lord", "stone", "star", "light", "heart"];
const TRADE: &[&str] = &["smith", "farmer", "fisherman", "hunter", "priest", "shepherd", "weaver", "potter", "carpenter", "merchant", "soldier"];
const PLACE: &[&str] = &["hill", "river", "forest", "field", "stone", "lake", "meadow"];
const NICK: &[&str] = &["red", "white", "black", "young", "old", "strong", "wise"];

/// A people's naming customs.
#[derive(Clone, Debug, PartialEq)]
pub struct NamingCustoms { pub given: String, pub family: String, pub family_first: bool, pub possessor_first: bool }

impl NamingCustoms {
    pub fn to_value(&self) -> Value { json!({"given": self.given, "family": self.family, "familyFirst": self.family_first, "possessorFirst": self.possessor_first}) }
    pub fn from_value(v: &Value) -> NamingCustoms {
        let s = |k: &str| v.get(k).map(|x| x.js_str()).unwrap_or_else(|| "undefined".into());
        NamingCustoms { given: s("given"), family: s("family"), family_first: truthy(v.get("familyFirst")), possessor_first: truthy(v.get("possessorFirst")) }
    }
}

fn pick_share(rng: &mut Rng, shares: &[(&str, f64)]) -> String {
    let mut r = rng.float(0.0, 1.0);
    for (k, p) in shares { r -= p; if r < 0.0 { return k.to_string(); } }
    shares[shares.len() - 1].0.to_string()
}

/// `namingCustoms(familySeed, langKey, state)`: `genitive` is `state.syntax?.genitive`.
pub fn naming_customs(family_seed: &dyn JsStr, lang_key: &dyn JsStr, genitive: Option<&str>) -> NamingCustoms {
    let mut f = derive_js(&[family_seed, &"naming-customs"]);
    let given = pick_share(&mut f, &[("two", 0.35), ("one", 0.45), ("god", 0.2)]);
    let mut family = pick_share(&mut f, &[("inherited", 0.55), ("parent", 0.3), ("none", 0.15)]);
    let possessor_first = genitive == Some("GenN");
    let mut family_first = f.bool(if possessor_first { 0.55 } else { 0.08 });
    let mut own = derive_js(&[family_seed, lang_key, &"naming-own"]);
    if own.bool(0.2) {
        if own.bool(0.5) { family = if family == "inherited" { "parent".into() } else { "inherited".into() }; } else { family_first = !family_first; }
    }
    NamingCustoms { given, family, family_first, possessor_first }
}

/// `describeCustoms(c)`. An unknown key reads "undefined", as the JS lookups give.
pub fn describe_customs(c: &NamingCustoms) -> String {
    let given = match c.given.as_str() {
        "two" => "a given name of two parts, as Wulfstan \"wolf stone\"",
        "one" => "a given name of one word with a meaning, as Hebrew Tamar \"palm\"",
        "god" => "a given name with a god in it, as Daniel \"god judges\"",
        _ => "undefined",
    };
    let family = match c.family.as_str() {
        "inherited" => format!("an inherited family name from {} AFA (from a trade, a place, a father or a nickname), a byname before", js::num_to_string(SURNAMES_FROM)),
        "parent" => "no family name: the father's or mother's name instead, as Icelandic -son and -dóttir".into(),
        "none" => "one name only, with a byname where two must be told apart".into(),
        _ => "undefined".into(),
    };
    format!("{}; {}; {}", given, family, if c.family_first { "the family name first" } else { "the given name first" })
}

/// One name: `{form, ipa, spelling, meaning}`.
#[derive(Clone, Debug)]
pub struct Name { pub form: Vec<Ph>, pub ipa: String, pub spelling: String, pub meaning: String }

impl Name {
    pub fn to_value(&self) -> Value { json!({"form": serde_json::to_value(&self.form).unwrap(), "ipa": self.ipa, "spelling": self.spelling, "meaning": self.meaning}) }
}

/// One person: `{given, family, full, ipa, sex, parts}`.
#[derive(Clone, Debug)]
pub struct Person { pub given: Name, pub family: Option<Name>, pub full: String, pub ipa: String, pub sex: String, pub parts: Vec<Name> }

impl Person {
    pub fn to_value(&self) -> Value {
        json!({"given": self.given.to_value(), "family": self.family.as_ref().map(|n| n.to_value()), "full": self.full, "ipa": self.ipa, "sex": self.sex,
            "parts": self.parts.iter().map(|p| p.to_value()).collect::<Vec<_>>()})
    }
}

/// makePeople's options; None takes the JS default (20, "mixed", 1765, "people").
#[derive(Clone, Debug, Default)]
pub struct PeopleOpts { pub count: Option<f64>, pub sex: Option<String>, pub year: Option<f64>, pub seed: Option<String> }

/// The first letter (`\p{L}`) upper-cased, as Node's `toUpperCase` does it. Over every `\p{L}` code point Rust's
/// `to_uppercase` differs from Node 24's on four, which Rust's newer Unicode gives capitals Node does not (ɷ ɼ ꭋ ꭌ:
/// two of them IPA): those stay as they are.
pub fn cap(s: &str) -> String {
    const NO_CAPITAL_IN_NODE: [char; 4] = ['\u{0277}', '\u{027C}', '\u{AB4B}', '\u{AB4C}'];
    match s.char_indices().find(|(_, c)| crate::unicode::is_letter(*c)) {
        Some((_, c)) if NO_CAPITAL_IN_NODE.contains(&c) => s.to_string(),
        Some((i, c)) => format!("{}{}{}", &s[..i], c.to_uppercase(), &s[i + c.len_utf8()..]),
        None => s.to_string(),
    }
}

struct Maker<'a, 'b> {
    st: &'b StateView<'a>,
    pt: &'b PtView,
    customs: &'b NamingCustoms,
    live: Vec<&'a Entry>,
    firsts: Vec<&'a Entry>,
    heads: Vec<&'a Entry>,
    trades: Vec<&'a Entry>,
    places: Vec<&'a Entry>,
    nicks: Vec<&'a Entry>,
    god: Option<&'a Entry>,
    son: Option<&'a Entry>,
    daughter: Option<&'a Entry>,
    mod_first: bool,
}

impl<'a, 'b> Maker<'a, 'b> {
    fn clip(&self, form: &[Ph], n: usize) -> Vec<Ph> {
        let syl = syllabify(form, self.pt);
        if syl.len() <= n { form.to_vec() } else { first_syllables(&syl, n) }
    }
    fn join(&self, a: &[Ph], b: &[Ph]) -> Vec<Ph> {
        let mut v = a.to_vec();
        v.extend(b.iter().cloned());
        repair_clusters(&repair_hiatus(&v, Some(self.pt)), Some(self.pt))
    }
    fn name(&self, form: Vec<Ph>, meaning: String) -> Name {
        Name { ipa: word_to_ipa(&form), spelling: cap(&self.st.romanisation.spell(&form)), form, meaning }
    }
    fn given_name(&self, rng: &mut Rng, female: bool) -> Result<Name, String> {
        if self.customs.given == "two" && !self.firsts.is_empty() && !self.heads.is_empty() {
            let a = *rng.pick(&self.firsts).unwrap();
            let pool: Vec<&Entry> = if female { self.heads.iter().chain(self.firsts.iter()).copied().collect() } else { self.heads.clone() };
            let b = *rng.pick(&pool).unwrap();
            let (x, y) = if self.mod_first { (a, b) } else { (b, a) };
            return Ok(self.name(self.join(&self.clip(&x.form, 2), &self.clip(&y.form, 1)), format!("{} {}", x.gloss, y.gloss)));
        }
        if self.customs.given == "god" && self.god.is_some() && !self.firsts.is_empty() && rng.bool(0.7) {
            let god = self.god.unwrap();
            let a = *rng.pick(&self.firsts).unwrap();
            let (x, y) = if rng.bool(0.5) { (god, a) } else { (a, god) };
            return Ok(self.name(self.join(&self.clip(&x.form, 2), &self.clip(&y.form, 1)), format!("{} {}", x.gloss, y.gloss)));
        }
        let pool: Vec<&Entry> = if !self.firsts.is_empty() { self.firsts.iter().chain(self.heads.iter()).copied().collect() } else { self.live.clone() };
        let e = *rng.pick(&pool).ok_or_else(|| "Cannot read properties of undefined (reading 'form')".to_string())?;
        Ok(self.name(self.clip(&e.form, 3), e.gloss.clone()))
    }
    fn parent_name(&self, rng: &mut Rng, female: bool) -> Result<Name, String> {
        let parent = self.given_name(rng, false)?;
        let w = if female { self.daughter } else { self.son };
        let Some(w) = w else { let meaning = format!("child of {}", parent.spelling); return Ok(Name { meaning, ..parent }); };
        let kin = self.clip(&w.form, 1);
        let form = if self.customs.possessor_first { self.join(&parent.form, &kin) } else { self.join(&kin, &parent.form) };
        Ok(self.name(form, format!("{} of {} (“{}”)", if female { "daughter" } else { "son" }, parent.spelling, parent.meaning)))
    }
    fn family_name(&self, rng: &mut Rng) -> Result<Name, String> {
        let kinds = ["parent", "trade", "trade", "place", "nick"];
        let kind = *rng.pick(&kinds).unwrap();
        if kind == "parent" { return self.parent_name(rng, false); }
        let list = match kind { "trade" => &self.trades, "place" => &self.places, _ => &self.nicks };
        match rng.pick(list) {
            Some(e) => Ok(self.name(self.clip(&e.form, 3), format!("{} {}", match kind { "trade" => "the", "place" => "of the", _ => "the" }, e.gloss))),
            None => self.parent_name(rng, false),
        }
    }
}

/// `makePeople(state, customs, {count, sex, year, seed})`. Err is the message the JS throws (a language with no
/// words to name anyone by).
pub fn make_people(st: &StateView, customs: &NamingCustoms, opts: &PeopleOpts) -> Result<Vec<Person>, String> {
    let count = opts.count.unwrap_or(20.0);
    let sex = opts.sex.clone().unwrap_or_else(|| "mixed".into());
    let year = opts.year.unwrap_or(1765.0);
    let seed = opts.seed.clone().unwrap_or_else(|| "people".into());
    let by = words_by(st.entries);
    let live: Vec<&Entry> = st.entries.iter().filter(|e| !e.retired() && !truthy(e.get("paradigm")) && !e.form.is_empty()).collect();
    let pool = |gs: &[&[&str]]| -> Vec<&Entry> { gs.iter().flat_map(|g| g.iter()).filter_map(|g| by.get(g).copied()).collect() };
    let m = Maker {
        st, pt: &st.pt, customs,
        firsts: pool(&[QUALITY, THING]), heads: pool(&[HEAD]), trades: pool(&[TRADE]), places: pool(&[PLACE]), nicks: pool(&[NICK]),
        god: by.get("god").copied(), son: by.get("son").copied(), daughter: by.get("daughter").or_else(|| by.get("child")).copied(),
        live, mod_first: st.mod_first(),
    };
    let mut out: Vec<Person> = vec![];
    let mut seen: IndexSet<String> = IndexSet::new();
    let mut i = 0.0;
    while (out.len() as f64) < count && i < count * 8.0 {
        let mut rng = derive_js(&[&seed, &"person", &i]);
        let female = sex == "women" || (sex == "mixed" && rng.bool(0.5));
        let given = m.given_name(&mut rng, female)?;
        let second: Option<Name> = if customs.family == "inherited" && year >= SURNAMES_FROM { Some(m.family_name(&mut rng)?) }
            else if customs.family == "parent" || customs.family == "inherited" { Some(m.parent_name(&mut rng, female)?) }
            else if rng.bool(0.3) && !m.trades.is_empty() { let e = *rng.pick(&m.trades).unwrap(); Some(m.name(m.clip(&e.form, 3), format!("the {} (a byname)", e.gloss))) }
            else { None };
        let parts: Vec<Name> = match &second {
            Some(s) => if customs.family_first && customs.family == "inherited" { vec![s.clone(), given.clone()] } else { vec![given.clone(), s.clone()] },
            None => vec![given.clone()],
        };
        let full = parts.iter().map(|p| p.spelling.as_str()).collect::<Vec<_>>().join(" ");
        let gkey = format!("given:{}", given.spelling);
        if seen.contains(&full) || (i < count * 4.0 && seen.contains(&gkey)) { i += 1.0; continue; }
        seen.insert(full.clone());
        seen.insert(gkey);
        out.push(Person { ipa: parts.iter().map(|p| p.ipa.as_str()).collect::<Vec<_>>().join(" "), given, family: second, full, sex: (if female { "f" } else { "m" }).into(), parts });
        i += 1.0;
    }
    Ok(out)
}
