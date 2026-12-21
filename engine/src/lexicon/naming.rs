//! js/engine/lexicon/naming.js: naming customs by culture (descent, the second name, order, bynames, marriage),
//! inherited down the tree, drifting, and spread by contact.
use crate::js::{self, JsStr};
use crate::jsmath;
use crate::rng::{derive_js, Rng};
use crate::types::truthy;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::collections::HashMap;

pub const DESCENT: &[(&str, f64)] = &[("patrilineal", 0.46), ("matrilineal", 0.13), ("bilateral", 0.36), ("double", 0.05)];
pub const SECOND: &[(&str, f64)] = &[("none", 0.35), ("parent", 0.35), ("clan", 0.30)];
pub const MARRIAGE: &[(&str, f64)] = &[("keep", 0.55), ("husband", 0.35), ("both", 0.07), ("wife", 0.03)];
const BYNAME: f64 = 0.5;
pub const DRIFT: f64 = 0.12;
const SURNAMES_EARLY: f64 = 0.08;
const SURNAMES_LATE: f64 = 0.3;
const SURNAMES_FROM: f64 = 1000.0;
fn contact_chance(kind: &str) -> f64 { match kind { "superstrate" => 0.35, "substrate" => 0.15, "areal" => 0.2, "loan" => 0.1, _ => 0.1 } }

fn pick(rng: &mut Rng, shares: &[(&str, f64)]) -> String {
    let mut r = rng.float(0.0, 1.0);
    for (k, p) in shares { r -= p; if r < 0.0 { return k.to_string(); } }
    shares[shares.len() - 1].0.to_string()
}
fn parent_of(descent: &str) -> &'static str { match descent { "matrilineal" => "mother", "double" => "both", _ => "father" } }

/// One step of a custom's history: `to` is a string or a bool (the custom's new value, or the proto's description).
#[derive(Clone, Debug)]
pub struct Change { pub year: f64, pub custom: String, pub to: Value, pub why: String }

/// `{descent, second, parent, familyFirst, byname, marriage, history}`.
#[derive(Clone, Debug)]
pub struct Customs { pub descent: String, pub second: String, pub parent: String, pub family_first: bool, pub byname: bool, pub marriage: String, pub history: Vec<Change> }

impl Customs {
    pub fn get(&self, custom: &str) -> Value {
        match custom {
            "descent" => json!(self.descent), "second" => json!(self.second), "parent" => json!(self.parent),
            "familyFirst" => json!(self.family_first), "byname" => json!(self.byname), "marriage" => json!(self.marriage),
            _ => Value::Null,
        }
    }
    fn set(&mut self, custom: &str, v: &Value) {
        let s = || v.js_str();
        match custom {
            "descent" => self.descent = s(), "second" => self.second = s(), "parent" => self.parent = s(),
            "familyFirst" => self.family_first = truthy(Some(v)), "byname" => self.byname = truthy(Some(v)), "marriage" => self.marriage = s(),
            _ => {}
        }
    }
    pub fn to_value(&self) -> Value {
        json!({"descent": self.descent, "second": self.second, "parent": self.parent, "familyFirst": self.family_first, "byname": self.byname,
            "marriage": self.marriage, "history": self.history.iter().map(|h| json!({"year": h.year, "custom": h.custom, "to": h.to, "why": h.why})).collect::<Vec<_>>()})
    }
}

/// A language on the chart, as customsOf reads it.
#[derive(Clone, Debug)]
pub struct Node { pub id: String, pub uid: Option<Value>, pub name: Option<String>, pub born: Option<f64>, pub died: Option<f64>, pub parent_id: Option<String> }

/// `model`: `byId` and `borrowings`, with the memo the JS keeps on it (`model.__naming`).
pub struct NamingModel { pub by_id: HashMap<String, Node>, pub borrowings: Vec<Value>, memo: RefCell<HashMap<String, Customs>> }

impl NamingModel {
    pub fn new(nodes: Vec<Node>, borrowings: Vec<Value>) -> NamingModel {
        NamingModel { by_id: nodes.into_iter().map(|n| (n.id.clone(), n)).collect(), borrowings, memo: RefCell::new(HashMap::new()) }
    }
    /// From `{id, uid?, name?, born?, died?, parentId?}` objects (a doc's languages).
    pub fn from_values(langs: &[Value], borrowings: Vec<Value>) -> NamingModel {
        let num = |v: Option<&Value>| v.filter(|x| !x.is_null()).and_then(|x| x.as_f64());
        let nodes = langs.iter().map(|l| Node {
            id: l["id"].js_str(), uid: l.get("uid").filter(|x| !x.is_null()).cloned(), name: l.get("name").filter(|x| !x.is_null()).map(|x| x.js_str()),
            born: num(l.get("born")), died: num(l.get("died")), parent_id: l.get("parentId").filter(|x| truthy(Some(x))).map(|x| x.js_str()),
        }).collect();
        NamingModel::new(nodes, borrowings)
    }
}

/// customsOf's options: `seedOf(langId)` (any JS value, formatted by `String()`), `possessorFirst(langId)`, `contact`.
pub struct CustomsOpts<'a> { pub seed_of: &'a dyn Fn(&str) -> Value, pub possessor_first: &'a dyn Fn(&str) -> bool, pub contact: bool }

enum Draw { Pick(Rng, &'static [(&'static str, f64)]), Bool(Rng, f64), Inherited, Contact(String, f64, String) }
struct Pending { year: f64, custom: String, draw: Draw, why: String }

/// `customsOf(model, langId, year, {seedOf, possessorFirst, contact})`: the customs of one language as they stood in
/// `year`; None where the language is not on the chart.
pub fn customs_of(model: &NamingModel, lang_id: &str, year: f64, o: &CustomsOpts) -> Option<Customs> {
    let key = format!("{}|{}|{}", lang_id, js::num_to_string(year), if o.contact { 1 } else { 0 });
    if let Some(c) = model.memo.borrow().get(&key) { return Some(c.clone()); }
    let node = model.by_id.get(lang_id)?;
    let seed = (o.seed_of)(lang_id);
    let k: Value = node.uid.clone().unwrap_or_else(|| json!(node.id));
    let born = node.born.unwrap_or(0.0);
    let at = jsmath::min(year, node.died.unwrap_or(year));
    let mut c = match node.parent_id.as_deref().filter(|p| model.by_id.contains_key(*p)) {
        Some(p) => customs_of(model, p, born, o).expect("parent on the chart"),
        None => {
            let r = |what: &str| derive_js(&[&seed, &"naming", &"proto", &what]);
            let descent = pick(&mut r("descent"), DESCENT);
            let second = pick(&mut r("second"), SECOND);
            let parent = parent_of(&descent).to_string();
            let family_first = r("order").bool(if (o.possessor_first)(lang_id) { 0.55 } else { 0.08 });
            let byname = r("byname").bool(BYNAME);
            let marriage = pick(&mut r("marriage"), MARRIAGE);
            let mut c = Customs { descent, second, parent, family_first, byname, marriage, history: vec![] };
            let d = describe_customs(&c);
            c.history.push(Change { year: born, custom: "all".into(), to: json!(d), why: "the proto-language's customs".into() });
            c
        }
    };
    let span = jsmath::max(0.0, at - born);
    let mut changes: Vec<Pending> = vec![];
    let pf = (o.possessor_first)(lang_id);
    for what in ["descent", "second", "familyFirst", "byname", "marriage"] {
        let mut r = derive_js(&[&seed, &"naming", &k, &"drift", &what]);
        if span != 0.0 && !span.is_nan() && r.bool(1.0 - jsmath::exp(-DRIFT * span / 1000.0)) {
            let y = jsmath::round(born + span * r.float(0.0, 1.0));
            let draw = match what {
                "descent" => Draw::Pick(r, DESCENT), "second" => Draw::Pick(r, SECOND), "marriage" => Draw::Pick(r, MARRIAGE),
                "familyFirst" => Draw::Bool(r, if pf { 0.55 } else { 0.08 }), _ => Draw::Bool(r, BYNAME),
            };
            changes.push(Pending { year: y, custom: what.into(), draw, why: "drift".into() });
        }
    }
    {
        let mut r = derive_js(&[&seed, &"naming", &k, &"surnames"]);
        let early = jsmath::max(0.0, jsmath::min(at, SURNAMES_FROM) - born);
        let late = jsmath::max(0.0, at - jsmath::max(born, SURNAMES_FROM));
        let p = 1.0 - jsmath::exp(-(SURNAMES_EARLY * early + SURNAMES_LATE * late) / 1000.0);
        if r.bool(p) {
            let total = early + late;
            let t = r.float(0.0, total);
            let y = if t < early { born + t } else { jsmath::max(born, SURNAMES_FROM) + (t - early) };
            changes.push(Pending { year: jsmath::round(y), custom: "second".into(), draw: Draw::Inherited, why: "family names came in".into() });
        }
    }
    if o.contact {
        for b in model.borrowings.iter().filter(|x| x.get("toId").and_then(|t| t.as_str()) == Some(lang_id) && truthy(x.get("fromId")) && model.by_id.contains_key(&x["fromId"].js_str())) {
            let y = b.get("year").filter(|v| !v.is_null()).and_then(|v| v.as_f64()).unwrap_or(born);
            if y < born || y > at { continue; }
            let bid: Value = b.get("id").filter(|v| !v.is_null()).cloned().unwrap_or_else(|| b["fromId"].clone());
            let mut r = derive_js(&[&seed, &"naming", &k, &"contact", &bid]);
            let kind = b.get("kind").filter(|v| truthy(Some(v))).map(|v| v.js_str()).unwrap_or_else(|| "loan".into());
            if !r.bool(contact_chance(&kind)) { continue; }
            let customs = ["descent", "second", "familyFirst", "marriage", "byname"];
            let custom = *r.pick(&customs).unwrap();
            let from_id = b["fromId"].js_str();
            let from = &model.by_id[&from_id];
            changes.push(Pending { year: y, custom: custom.into(), draw: Draw::Contact(from_id.clone(), y, custom.into()), why: format!("from {}", from.name.clone().unwrap_or(from_id)) });
        }
    }
    // a.year - b.year || (a.custom < b.custom ? -1 : 1): a total order on (year, custom) with ties left in place
    changes.sort_by(|a, b| js::ord(js::or_cmp(a.year - b.year, || match js::cmp16(&a.custom, &b.custom) { std::cmp::Ordering::Less => -1.0, std::cmp::Ordering::Equal => 0.0, _ => 1.0 })));
    for ch in changes {
        let v: Value = match ch.draw {
            Draw::Pick(mut r, shares) => json!(pick(&mut r, shares)),
            Draw::Bool(mut r, p) => json!(r.bool(p)),
            Draw::Inherited => json!("inherited"),
            Draw::Contact(from, y, custom) => customs_of(model, &from, y, &CustomsOpts { seed_of: o.seed_of, possessor_first: o.possessor_first, contact: false }).map_or(Value::Null, |d| d.get(&custom)),
        };
        if v.is_null() || v == c.get(&ch.custom) { continue; }
        if ch.why == "drift" && ch.custom == "second" && c.second == "inherited" { continue; }
        c.set(&ch.custom, &v);
        if ch.custom == "descent" { c.parent = parent_of(&v.js_str()).to_string(); }
        c.history.push(Change { year: ch.year, custom: ch.custom, to: v, why: ch.why });
    }
    model.memo.borrow_mut().insert(key, c.clone());
    Some(c)
}

/// `describeCustoms(c)`.
pub fn describe_customs(c: &Customs) -> String { describe_value(&c.to_value()) }

/// `describeCustoms` on any object (a missing key reads "undefined", as the JS template gives it).
pub fn describe_value(c: &Value) -> String {
    let s = |k: &str| -> Option<String> { c.get(k).map(|v| v.js_str()) };
    let parent = s("parent");
    let who = match parent.as_deref() { Some("father") => "the father's", Some("mother") => "the mother's", Some("both") => "the father's and the mother's", _ => "undefined" };
    let second = s("second");
    let second_s = match second.as_deref() {
        Some("none") => format!("one name{}", if truthy(c.get("byname")) { ", and a byname (\"the smith\") where two must be told apart" } else { "" }),
        Some("parent") => format!("the given name and {} name, as Icelandic -son and -dóttir and Arabic ibn", who),
        Some("clan") => format!("the given name and {} clan, held from birth", who),
        Some("inherited") => format!("the given name and a family name passed down{}", match parent.as_deref() { Some("both") => " from both parents, as Spanish two surnames", Some("mother") => " the mother's line", _ => "" }),
        _ => "undefined".into(),
    };
    let named = matches!(second.as_deref(), Some("clan") | Some("inherited"));
    let marriage = if named {
        match s("marriage").as_deref() { Some("keep") => "; a wife keeps her own name", Some("husband") => "; a wife takes her husband's name", Some("both") => "; a wife joins her husband's name to her own", Some("wife") => "; a husband takes his wife's name", _ => "undefined" }
    } else { "" };
    let order = if named { if truthy(c.get("familyFirst")) { "; the family name first" } else { "; the given name first" } } else { "" };
    let descent = s("descent").unwrap_or_else(|| "undefined".into());
    format!("{} descent: {}{}{}", descent, second_s, order, marriage)
}

/// The shares and rates, for the parity export.
pub fn tables_value() -> Value {
    let sh = |t: &[(&str, f64)]| Value::Array(t.iter().map(|(k, p)| json!([k, p])).collect());
    let mut m = Map::new();
    m.insert("DESCENT".into(), sh(DESCENT));
    m.insert("SECOND".into(), sh(SECOND));
    m.insert("MARRIAGE".into(), sh(MARRIAGE));
    m.insert("DRIFT".into(), json!(DRIFT));
    Value::Object(m)
}
