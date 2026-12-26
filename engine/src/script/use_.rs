//! js/engine/script/use.js: which script a language wrote in a given year, and a passage written in it.
//! (`loadScripts` and the window event are the browser's; here the data is given.)
use super::adapt::{adapt_stage, ADAPT_SEED};
use super::adopt::SState;
use super::obj::js_string;
use super::write::{write_word, StageCtx, W};
use crate::types::{truthy, Ph};
use crate::fx::IndexMap;
use serde_json::Value;
use crate::fx::{HashMap, HashSet};

/// data/scripts.json with the script history beside it: the stages, indexed as `stageInForce` indexes them.
pub struct Scripts {
    pub stages: Vec<Value>,
    /// `data.history` (None where there is none)
    pub history: Option<Value>,
    by_id: HashMap<String, usize>,
    kids: HashMap<String, Vec<usize>>,
}
impl Scripts {
    pub fn new(stages: Vec<Value>, history: Option<Value>) -> Scripts {
        let mut by_id = HashMap::default();
        let mut kids: HashMap<String, Vec<usize>> = HashMap::default();
        for (i, s) in stages.iter().enumerate() {
            by_id.insert(js_string(s.get("id")), i);
            if let Some(p) = s.get("parent").and_then(|p| p.as_str()) { kids.entry(p.to_string()).or_default().push(i); }
        }
        Scripts { stages, history, by_id, kids }
    }
    fn get(&self, id: Option<&Value>) -> Option<usize> { id.filter(|v| v.is_string()).and_then(|v| self.by_id.get(v.as_str().unwrap()).copied()) }
}

fn ancestors_of(lang_id: &str, parent_of: &dyn Fn(&str) -> Option<String>) -> HashSet<String> {
    let mut out = HashSet::default();
    let mut id = Some(lang_id.to_string());
    let mut n = 0;
    while let Some(i) = id.filter(|i| !i.is_empty()) {
        if n >= 40 || out.contains(&i) { break; }
        out.insert(i.clone());
        id = parent_of(&i);
        n += 1;
    }
    out
}
fn num(v: Option<&Value>) -> f64 { v.and_then(|x| x.as_f64()).unwrap_or(f64::NAN) }

/// The stage of a script line in force in `year` for a language (an index into the stages).
pub fn stage_in_force(data: &Scripts, ev: &Value, year: f64, lang_id: &str, parent_of: &dyn Fn(&str) -> Option<String>) -> Option<usize> {
    let line = ev.get("line");
    let on_line = |i: usize| { let s = &data.stages[i]; !truthy(line) || s.get("line") == line };
    let mut s = data.get(ev.get("tip")).or_else(|| data.get(line))?;
    let mut toward_tip = HashSet::default();
    let mut t = data.get(ev.get("tip"));
    while let Some(i) = t { if !toward_tip.insert(i) { break; } t = data.get(data.stages[i].get("parent")); }
    let year_of = |i: usize| num(data.stages[i].get("year"));
    while year_of(s) > year {
        match data.get(data.stages[s].get("parent")) { Some(p) if on_line(p) => s = p, _ => break }
    }
    if year_of(s) > year { return None; }
    let mine = ancestors_of(lang_id, parent_of);
    loop {
        let kids: Vec<usize> = data.kids.get(&js_string(data.stages[s].get("id"))).map(|k| k.iter().copied().filter(|&k| year_of(k) <= year && on_line(k)).collect()).unwrap_or_default();
        if kids.is_empty() { return Some(s); }
        let users = |k: usize| data.stages[k].get("users").and_then(|u| u.as_array()).map_or(false, |u| u.iter().any(|u| u.get("lang").and_then(|l| l.as_str()).map_or(false, |l| mine.contains(l))));
        s = kids.iter().copied().find(|&k| users(k)).or_else(|| kids.iter().copied().find(|k| toward_tip.contains(k))).unwrap_or(kids[0]);
    }
}

/// `{stage, via, reason, since}`: the stage (an index; `adapted` the stage as the language writes it, where it is
/// adapted), whose script it is and why.
#[derive(Clone, Debug)]
pub struct ScriptOf { pub stage: usize, pub adapted: Option<Value>, pub via: Value, pub reason: Option<Value>, pub since: Option<Value>,
    /// `turn` (direction.js): set only where a state is given and the people that took the line up turned it
    pub turn: Option<Value> }

/// The stage a language wrote in `year`; given its state, the stage bent to its sounds.
pub fn script_of(data: &Scripts, lang_id: &str, year: f64, parent_of: &dyn Fn(&str) -> Option<String>, state: Option<&SState>) -> Result<Option<ScriptOf>, String> {
    let Some(mut r) = script_of_raw(data, lang_id, year, parent_of) else { return Ok(None) };
    if let Some(st) = state {
        let turn = turn_of(data, lang_id, &r);
        r.adapted = super::adapt::adapt_stage_turned(&data.stages[r.stage], st, ADAPT_SEED, turn.as_ref())?;
        r.turn = turn;
    }
    Ok(Some(r))
}

/// Reasons a people takes up another's script, as against its own or its forebears'.
const ADOPTED: [&str; 4] = ["rule", "neighbour", "colony", "religion"];
pub const TURN_SEED: &str = "script-direction/0001";
/// `turnOf(data, langId, r)`: whether the language writes its script turned round (never where an event is the faith's `homeland`).
fn turn_of(data: &Scripts, lang_id: &str, r: &ScriptOf) -> Option<Value> {
    let h = data.history.as_ref().and_then(|h| h.get("languages")).filter(|h| truthy(Some(h)))?;
    if !truthy(r.since.as_ref()) { return None; }
    let since = num(r.since.as_ref());
    let evs = |l: &str| -> Vec<&Value> { h.get(l).and_then(|e| e.as_array()).map(|a| a.iter().collect()).unwrap_or_default() };
    let mut lang = lang_id.to_string();
    let mut ev: Option<&Value> = evs(lang_id).into_iter().filter(|e| num(e.get("year")) <= since).last();
    let mut n = 0;
    while let Some(e) = ev {
        if truthy(e.get("homeland")) || !(e.get("reason").and_then(|x| x.as_str()) == Some("family") && truthy(e.get("via")) && n < 30) { break; }
        let via = super::obj::js_string(e.get("via"));
        let up = evs(&via).into_iter().filter(|x| x.get("line") == e.get("line") && num(x.get("year")) <= num(e.get("year"))).last();
        let Some(up) = up else { break };
        lang = via;
        ev = Some(up);
        n += 1;
    }
    let ev = ev?;
    if truthy(ev.get("homeland")) { return None; }
    if !ev.get("reason").and_then(|x| x.as_str()).map_or(false, |x| ADOPTED.contains(&x)) { return None; }
    let taken = stage_in_force(data, ev, num(ev.get("year")), &lang, &|_: &str| -> Option<String> { None }).or_else(|| data.get(ev.get("tip")));
    super::direction::turn_on_adoption(taken.map(|i| &data.stages[i]), &format!("{}|{}", super::obj::js_string(ev.get("line")), lang), TURN_SEED)
}
fn script_of_raw(data: &Scripts, lang_id: &str, year: f64, parent_of: &dyn Fn(&str) -> Option<String>) -> Option<ScriptOf> {
    if let Some(h) = data.history.as_ref().and_then(|h| h.get("languages")).filter(|h| truthy(Some(h))) {
        let events: Vec<&Value> = h.get(lang_id).and_then(|e| e.as_array()).map(|a| a.iter().filter(|e| num(e.get("year")) <= year).collect()).unwrap_or_default();
        let ev = *events.last()?;
        let stage = stage_in_force(data, ev, year, lang_id, parent_of)?;
        let reason = ev.get("reason").cloned();
        let via = if reason.as_ref().and_then(|r| r.as_str()) == Some("own") { Value::String(lang_id.into()) } else { ev.get("via").filter(|v| !v.is_null()).cloned().unwrap_or(Value::String(lang_id.into())) };
        return Some(ScriptOf { stage, adapted: None, via, reason, since: ev.get("year").cloned(), turn: None });
    }
    let mut seen = HashSet::default();
    let mut id = Some(lang_id.to_string());
    while let Some(i) = id.filter(|i| !i.is_empty() && !seen.contains(i)) {
        seen.insert(i.clone());
        let mut own: Vec<usize> = (0..data.stages.len()).filter(|&k| {
            let s = &data.stages[k];
            num(s.get("year")) <= year && s.get("users").and_then(|u| u.as_array()).map_or(false, |u| u.iter().any(|u| u.get("lang").and_then(|l| l.as_str()) == Some(i.as_str()) && num(u.get("from")) <= year && !u.get("until").map_or(false, |t| num(Some(t)) <= year)))
        }).collect();
        if !own.is_empty() {
            own.sort_by(|&a, &b| crate::js::ord(num(data.stages[b].get("year")) - num(data.stages[a].get("year"))));
            return Some(ScriptOf { stage: own[0], adapted: None, via: Value::String(i.clone()), reason: Some(Value::String(if i == lang_id { "own".into() } else { "family".into() })), since: None, turn: None });
        }
        id = parent_of(&i);
    }
    None
}

/// A translated word: its form and the entry it came from.
pub struct PassageWord { pub form: Vec<Ph>, pub entry_id: Option<String> }

/// Translated words written in a stage (adapted to the language first): one written word per word with sounds.
/// Returns the stage written in (None: `stage` itself) and the words.
pub fn write_passage(stage: &Value, state: &SState, words: &[PassageWord]) -> Result<(Option<Value>, Vec<Vec<W>>), String> {
    let adapted = adapt_stage(stage, state, ADAPT_SEED)?;
    let st = adapted.as_ref().unwrap_or(stage);
    let cx = StageCtx::new(st);
    let mut by_id: IndexMap<&str, usize> = IndexMap::default();
    for (i, e) in state.entries.iter().enumerate() { by_id.insert(e.id.as_str(), i); }
    let bicameral = truthy(st.get("bicameral"));
    let out = words.iter().filter(|w| !w.form.is_empty()).enumerate().map(|(i, w)| {
        let e = w.entry_id.as_deref().and_then(|id| by_id.get(id)).map(|&k| &state.entries[k]);
        write_word(&cx, &w.form, e.and_then(|e| e.gloss.as_deref()), state.pt.as_ref(), i == 0 && bicameral, e.and_then(|e| e.domain.as_deref()))
    }).filter(|x| !x.is_empty()).collect();
    Ok((adapted, out))
}
