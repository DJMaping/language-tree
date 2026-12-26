//! js/engine/lexicon/toponyms.js: the archaic name layer. Names coined across the strata of a lineage (rivers
//! oldest, people newest), carried down, and the reason each is opaque (worn, or its word died).
use crate::features::word_to_ipa;
use crate::js::{len16, JsStr};
use crate::jsmath;
use crate::lexicon::names::{capitalise, coining_state, flag, generate_name, path_change_sets, wear_name, NameStep, Node, Project};
use crate::phonology::phonotactics::{repair_clusters, repair_hiatus, PtView};
use crate::rng::Rng;
use crate::soundchange::apply::{evolve_word, pad_end16, WordCtx};
use serde_json::{json, Map, Value};
use crate::types::Ph;

/// How deep into the lineage each kind of name is coined (0 the root, 1 the modern stage), and how much it varies.
pub struct Stratum { pub kind: &'static str, pub depth: f64, pub spread: f64, pub note: &'static str }

pub const STRATA: &[Stratum] = &[
    Stratum { kind: "river", depth: 0.05, spread: 0.15, note: "River names are the oldest layer in any toponymy. The Thames and the Avon survived two complete language shifts in Britain because the people downstream kept using them." },
    Stratum { kind: "mountain", depth: 0.12, spread: 0.18, note: "Landscape names outlive the people who coined them, for the same reason river names do." },
    Stratum { kind: "region", depth: 0.25, spread: 0.25, note: "A region carries the name of whoever held it first, which is usually not whoever holds it now." },
    Stratum { kind: "settlement", depth: 0.55, spread: 0.35, note: "Settlements are founded, renamed and founded again, so town names spread across every stratum from the oldest to last century." },
    Stratum { kind: "person", depth: 0.95, spread: 0.08, note: "Personal names follow fashion and are re-coined constantly, so they sit in the current language." },
];

/// STRATA as the app reads it: `{kind: {depth, spread, note}}`, in order.
pub fn strata_value() -> Value {
    Value::Object(STRATA.iter().map(|s| (s.kind.to_string(), json!({ "depth": s.depth, "spread": s.spread, "note": s.note }))).collect())
}

pub fn stratum(kind: &str) -> &'static Stratum { STRATA.iter().find(|s| s.kind == kind).unwrap_or(&STRATA[3]) }

/// `lineageOf(project, langId)`: the ancestors from the family root down to the language.
pub fn lineage_of(project: &dyn Project, lang_id: &str) -> Vec<Node> {
    let mut chain = Vec::new();
    let mut node = project.node_of(lang_id);
    while let Some(n) = node {
        let next = n.parent_id.as_deref().and_then(|p| project.node_of(p));
        chain.insert(0, n);
        node = next;
    }
    chain
}

/// `carryForward`'s result: `{form, ipa, steps}`.
#[derive(Clone, Debug)]
pub struct Carried { pub form: Vec<Ph>, pub ipa: String, pub steps: Vec<NameStep>,
    /// No change set on the path: the JS hands back the very array it was given (placenames compares arrays by identity).
    pub same: bool }

/// `carryForward(project, form, ancestorId, targetId, {rootId, phonotactics, wear})`: one word down the real rulesets.
pub fn carry_forward(project: &dyn Project, form: &[Ph], ancestor_id: &str, target_id: &str, root_id: &str, pt: Option<&PtView>, wear: bool) -> Result<Carried, String> {
    let chain = path_change_sets(project, ancestor_id, target_id);
    let mut out: Vec<Ph> = form.to_vec();
    let mut steps = Vec::new();
    for cs in &chain {
        let ctx = WordCtx { root_id: Some(root_id), rank: 400.0, phonotactics: pt, stage_id: Some(&cs.child_id), ..Default::default() };
        let res = evolve_word(&out, &cs.rules, &ctx)?;
        let next = repair_hiatus(&res.segments, pt);
        let next = repair_clusters(&if wear { wear_name(&next) } else { next }, pt);
        if word_to_ipa(&next) != word_to_ipa(&out) { steps.push(NameStep { stage_id: cs.child_id.clone(), from: word_to_ipa(&out), to: word_to_ipa(&next) }); }
        out = next;
    }
    Ok(Carried { ipa: word_to_ipa(&out), form: out, steps, same: chain.is_empty() })
}

/// A name's element: `{id, gloss, form}`.
#[derive(Clone, Debug)]
pub struct Element { pub id: String, pub gloss: String, pub form: Vec<Ph> }

/// One element's findings.
#[derive(Clone, Debug)]
pub struct Finding {
    pub gloss: String,
    pub proto_form: String,
    pub modern_reflex: String,
    pub recoverable: bool,
    pub word_survives: bool,
    pub modern_word: Option<String>,
    /// `displaced?.replacedBy ?? null`
    pub displaced_by: Value,
    /// `displaced?.replaced?.year ?? displaced?.restrictedAt ?? null`
    pub displaced_at: Value,
}

/// `{reading, opaque, elements, note}`
#[derive(Clone, Debug)]
pub struct Opacity { pub reading: &'static str, pub opaque: bool, pub elements: Vec<Finding>, pub note: &'static str }

/// `OPACITY_NOTES[reading]`
pub fn opacity_note(reading: &str) -> &'static str {
    match reading {
        "transparent" => "Every element is still visible and still an ordinary word — a speaker can read this name.",
        "the word died" => "The name is phonologically intact; what is missing is the vocabulary. English \"Wednesbury\" is perfectly recoverable as Woden's fort, and means nothing to anyone, because English has neither Woden nor burh.",
        "worn past recognition" => "The words are still in the language; the sound changes have taken the name past the point where anyone would connect them. Bristol was Brycgstow, \"bridge place\", and English still has both bridge and stow.",
        _ => "Neither the shape nor the vocabulary survives. This is what London and the Thames are — names carried forward by people who never knew what they meant.",
    }
}

fn nn(v: Option<&Value>) -> Option<&Value> { v.filter(|x| !x.is_null()) }

/// `analyseOpacity(project, name, ancestorId, targetId)`: `name` as `{ipa, elements}`.
pub fn analyse_opacity(project: &dyn Project, ipa: &str, elements: &[Element], ancestor_id: &str, target_id: &str) -> Result<Option<Opacity>, String> {
    let ancestor = project.state_of(ancestor_id);
    let target = project.state_of(target_id);
    let (Some(ancestor), Some(target)) = (ancestor, target) else { return Ok(None) };
    if elements.is_empty() { return Ok(None); }
    let mut findings = Vec::new();
    for el in elements {
        let carried = carry_forward(project, &el.form, ancestor_id, target_id, &format!("el:{}", el.id), Some(&ancestor.phonotactics), false)?;
        let recoverable = len16(&carried.ipa) >= 2 && ipa.contains(&carried.ipa);
        let live = target.entries.iter().find(|e| e.gloss == el.gloss && !flag(e, "retired") && !flag(e, "restricted") && !flag(e, "paradigm"));
        let gl = Value::String(el.gloss.clone());
        let displaced = target.entries.iter().find(|e| (e.rest.get("retiredGloss") == Some(&gl) || e.rest.get("restrictedFrom") == Some(&gl)) && !flag(e, "paradigm"));
        findings.push(Finding {
            gloss: el.gloss.clone(),
            proto_form: word_to_ipa(&el.form),
            modern_reflex: carried.ipa,
            recoverable,
            word_survives: live.is_some(),
            modern_word: live.map(|e| e.ipa.clone()),
            displaced_by: displaced.and_then(|d| nn(d.rest.get("replacedBy"))).cloned().unwrap_or(Value::Null),
            displaced_at: displaced.and_then(|d| nn(d.rest.get("replaced").and_then(|r| r.get("year"))).or_else(|| nn(d.rest.get("restrictedAt")))).cloned().unwrap_or(Value::Null),
        });
    }
    let any = findings.iter().any(|f| f.recoverable);
    let all = findings.iter().all(|f| f.word_survives);
    let reading = if any && all { "transparent" } else if any { "the word died" } else if all { "worn past recognition" } else { "wholly opaque" };
    Ok(Some(Opacity { reading, opaque: reading != "transparent", elements: findings, note: opacity_note(reading) }))
}

/// A name of the archaic layer.
#[derive(Clone, Debug)]
pub struct TopoName {
    pub kind: String,
    pub ancestor_id: String,
    pub ancestor_name: Option<String>,
    pub depth: f64,
    pub note: &'static str,
    pub coined_form: String,
    pub coined_spelling: String,
    pub coined_gloss: String,
    pub elements: Vec<Element>,
    pub form: Vec<Ph>,
    pub ipa: String,
    pub spelling: String,
    pub steps: Vec<NameStep>,
    pub opacity: Option<Opacity>,
}

pub const DEFAULT_KINDS: &[&str] = &["river", "mountain", "region", "settlement", "settlement", "settlement", "person"];

/// `coinArchaicLayer(project, targetLangId, rng, {kinds, count})`: a stratified set of names, oldest first.
pub fn coin_archaic_layer(project: &dyn Project, target_id: &str, rng: &mut Rng, kinds: Option<&[String]>, count: f64) -> Result<Vec<TopoName>, String> {
    let chain = lineage_of(project, target_id);
    if chain.len() < 2 { return Ok(Vec::new()); }
    let kinds: Vec<String> = kinds.map(|k| k.to_vec()).unwrap_or_else(|| DEFAULT_KINDS.iter().map(|s| s.to_string()).collect());
    let mut out: Vec<TopoName> = Vec::new();
    let mut seen = crate::fx::HashSet::default();
    let last = (chain.len() - 1) as f64;
    let mut i = 0.0;
    while i < count * 6.0 && (out.len() as f64) < count {
        i += 1.0;
        let kind = &kinds[out.len() % kinds.len()];
        let st = stratum(kind);
        let t = jsmath::max(0.0, jsmath::min(1.0, st.depth + rng.gaussian(0.0, st.spread)));
        let idx = jsmath::max(0.0, jsmath::min(last, jsmath::round(t * last)));
        let ancestor = &chain[idx as usize];
        let Some(astate) = coining_state(project, &ancestor.id, target_id) else { continue };
        let Some(coined) = generate_name(&astate, rng, Some(kind), None) else { continue };
        if seen.contains(&coined.ipa) { continue; }
        let elements: Vec<Element> = coined.parts.iter().filter_map(|gloss| {
            astate.entries.iter().find(|x| &x.gloss == gloss && !flag(x, "paradigm")).map(|e| Element { id: e.id.clone(), gloss: gloss.clone(), form: e.form.clone() })
        }).collect();
        if elements.is_empty() { continue; }
        let carried = carry_forward(project, &coined.form, &ancestor.id, target_id, &format!("name:{}", coined.ipa), Some(&astate.phonotactics), true)?;
        let target = project.state_of(target_id).expect("the target's state");
        let spelling = capitalise(&target.romanisation.spell(&carried.form));
        let opacity = analyse_opacity(project, &carried.ipa, &elements, &ancestor.id, target_id)?;
        seen.insert(coined.ipa.clone());
        out.push(TopoName {
            kind: kind.clone(), ancestor_id: ancestor.id.clone(), ancestor_name: ancestor.name.clone(), depth: idx / last, note: st.note,
            coined_form: coined.ipa, coined_spelling: coined.spelling, coined_gloss: coined.gloss, elements,
            form: carried.form, ipa: carried.ipa, spelling, steps: carried.steps, opacity,
        });
    }
    out.sort_by(|a, b| crate::js::ord(a.depth - b.depth));
    Ok(out)
}

fn ancestor_name(n: &TopoName) -> String { n.ancestor_name.clone().unwrap_or_else(|| "undefined".into()) }

pub fn steps(s: &[NameStep]) -> Value { Value::Array(s.iter().map(|s| json!({ "stageId": s.stage_id, "from": s.from, "to": s.to })).collect()) }

pub fn opacity_out(o: &Opacity) -> Value {
    json!({ "reading": o.reading, "opaque": o.opaque, "elements": o.elements.iter().map(|f| json!({
        "gloss": f.gloss, "protoForm": f.proto_form, "modernReflex": f.modern_reflex, "recoverable": f.recoverable, "wordSurvives": f.word_survives,
        "modernWord": f.modern_word, "displacedBy": f.displaced_by, "displacedAt": f.displaced_at })).collect::<Vec<_>>(), "note": o.note })
}

impl TopoName {
    /// The JS's object, key by key; `form` says how a word's sounds are written.
    pub fn to_value_with(&self, form: &dyn Fn(&[Ph]) -> Value) -> Value {
    let n = self;
    let mut st = Map::new();
    st.insert("ancestorId".into(), json!(n.ancestor_id));
    if let Some(a) = &n.ancestor_name { st.insert("ancestorName".into(), json!(a)); }
    st.insert("depth".into(), json!(n.depth));
    st.insert("note".into(), json!(n.note));
    let mut o = Map::new();
    o.insert("kind".into(), json!(n.kind));
    o.insert("stratum".into(), Value::Object(st));
    o.insert("coinedForm".into(), json!(n.coined_form));
    o.insert("coinedSpelling".into(), json!(n.coined_spelling));
    o.insert("coinedGloss".into(), json!(n.coined_gloss));
    o.insert("elements".into(), Value::Array(n.elements.iter().map(|e| json!({ "id": e.id, "gloss": e.gloss, "form": form(&e.form) })).collect()));
    o.insert("form".into(), form(&n.form));
    o.insert("ipa".into(), json!(n.ipa));
    o.insert("spelling".into(), json!(n.spelling));
    o.insert("steps".into(), steps(&n.steps));
    o.insert("opacity".into(), n.opacity.as_ref().map_or(Value::Null, opacity_out));
    Value::Object(o)
}
}

/// `describeName(name)`: the sentence the panel prints under a name.
pub fn describe_name(n: &TopoName) -> String {
    let mut parts = vec![format!("{} /{}/", n.spelling, n.ipa)];
    parts.push(format!("{}, coined in {} as *{} \"{}\"", n.kind, ancestor_name(n), n.coined_form, n.coined_gloss));
    if let Some(o) = &n.opacity {
        parts.push(o.reading.to_string());
        if let Some(d) = o.elements.iter().find(|e| !e.word_survives) {
            let at = if !d.displaced_at.is_null() { format!(", replaced c.{}", d.displaced_at.js_str()) } else { String::new() };
            parts.push(format!("the ordinary word for \"{}\" is gone{} — it survives only here", d.gloss, at));
        }
    }
    parts.join("; ") + "."
}

/// `formatNameLayer(names)`: the CLI block.
pub fn format_name_layer(names: &[TopoName]) -> String {
    if names.is_empty() { return "(no names)".into(); }
    let mut l = Vec::new();
    for n in names {
        l.push(format!("  {} /{}/", pad_end16(&n.spelling, 16), n.ipa));
        l.push(format!("      {}, coined in {} as *{} \"{}\"", n.kind, ancestor_name(n), n.coined_form, n.coined_gloss));
        if let Some(o) = &n.opacity {
            let tail = if o.reading != "transparent" { format!(" — {}.", o.note.split('.').next().unwrap_or("")) } else { String::new() };
            l.push(format!("      {}{}", o.reading, tail));
        }
    }
    l.join("\n")
}
