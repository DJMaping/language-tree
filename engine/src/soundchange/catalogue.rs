//! js/engine/soundchange/catalogue.js: the catalogue of sound-change templates.
//!
//! Every entry is a change that really happens, with its conditioning environment and an attested analogue. A
//! template is not a rule: it inspects an inventory and either builds a rule spec for THAT language or declines.
//! `weight` is roughly how often the change turns up in the world's languages.
use crate::features::apply_delta;
use crate::jsmath;
use crate::rng::Rng;
use crate::types::{truthy, ConsF, Entry, Inventory, Ph, PhType, Phonotactics, VowF};
use serde_json::{json, Value};

/// The `ctx` templates read: the generator's word probe and what it knows of the lineage. `Default` is `ctx`
/// undefined (every `ctx?.x` undefined).
#[derive(Clone, Copy, Debug, Default)]
pub struct CatCtx<'a> {
    pub probe: Option<&'a [Entry]>,
    pub morphology: Option<&'a str>,
    /// `ctx.open` (truthy)
    pub open: bool,
    pub consonant_target: Option<f64>,
    pub consonant_count: Option<f64>,
}

pub type Pt<'a> = Option<&'a Phonotactics>;
pub type AppliesFn = fn(&Inventory, Pt, &CatCtx) -> bool;
pub type WeightFn = fn(&Inventory, Pt, &CatCtx) -> f64;
/// `build(inv, rng, pt, ctx)`: the rule spec, None when the template declines, Err when the JS would throw.
pub type BuildFn = fn(&Inventory, &mut Rng, Pt, &CatCtx) -> Result<Option<Value>, String>;

pub struct Template {
    pub id: &'static str,
    pub category: &'static str,
    pub weight: f64,
    pub dynamic_weight: Option<WeightFn>,
    pub applies: AppliesFn,
    pub build: BuildFn,
}

// ---------------------------------------------------------------------------------------------------------------
// Small helpers for interrogating an inventory
// ---------------------------------------------------------------------------------------------------------------

fn cf(p: &Ph) -> &ConsF { p.cons().expect("a consonant") }
fn vf(p: &Ph) -> &VowF { p.vow().expect("a vowel") }
fn tone_t(v: &VowF) -> bool { v.tone.map_or(false, |t| t != 0.0 && !t.is_nan()) }
fn is(s: &str, list: &[&str]) -> bool { list.contains(&s) }

pub fn has(inv: &Inventory, ipa: &str) -> bool { inv.consonants.iter().any(|p| p.ipa == ipa) || inv.vowels.iter().any(|p| p.ipa == ipa) }
fn consonants_where(inv: &Inventory, test: impl Fn(&ConsF) -> bool) -> Vec<Ph> { inv.consonants.iter().filter(|p| test(cf(p))).cloned().collect() }
fn vowels_where(inv: &Inventory, test: impl Fn(&VowF) -> bool) -> Vec<Ph> { inv.vowels.iter().filter(|p| test(vf(p))).cloned().collect() }
fn has_front_vowel(inv: &Inventory) -> bool { inv.vowels.iter().any(|v| vf(v).back == 1.0 && vf(v).height <= 2.0) }
fn has_voicing_contrast(inv: &Inventory) -> bool {
    inv.consonants.iter().any(|c| cf(c).voice && cf(c).manner == "stop") && inv.consonants.iter().any(|c| !cf(c).voice && cf(c).manner == "stop")
}
fn codas(inv: &Inventory, pt: Pt) -> Vec<String> { pt.map_or(Vec::new(), |pt| pt.coda.allowed.iter().filter(|x| has(inv, x)).cloned().collect()) }
fn probe<'a>(ctx: &CatCtx<'a>) -> &'a [Entry] { ctx.probe.unwrap_or(&[]) }
fn rest_t(e: &Entry, k: &str) -> bool { truthy(e.rest.get(k)) }

/// Geminates actually present in the lexicon (the probe's words), in order of first sight.
fn geminates_in(ctx: &CatCtx) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for e in probe(ctx) {
        for i in 1..e.form.len() {
            if e.form[i].kind == PhType::C && e.form[i].ipa == e.form[i - 1].ipa && !found.contains(&e.form[i].ipa) { found.push(e.form[i].ipa.clone()); }
        }
    }
    found
}

/// Vowel pairs ADJACENT in the vowel space (one step of height or backness): candidates for a merger.
fn adjacent_vowel_pairs(inv: &Inventory) -> Vec<(Ph, Ph)> {
    let plain: Vec<&Ph> = inv.vowels.iter().filter(|v| !vf(v).long && !vf(v).nasal && !tone_t(vf(v))).collect();
    let mut pairs = Vec::new();
    for a in &plain {
        for b in &plain {
            if a.ipa == b.ipa { continue; }
            let (x, y) = (vf(a), vf(b));
            if x.round != y.round { continue; }
            let dh = jsmath::abs(x.height - y.height);
            let db = jsmath::abs(x.back - y.back);
            if (dh == 1.0 && db == 0.0) || (dh == 0.0 && db == 1.0) { pairs.push(((*a).clone(), (*b).clone())); }
        }
    }
    pairs
}

const PLACES: [&str; 13] = ["bilabial", "labiodental", "dental", "alveolar", "postalveolar", "retroflex", "alveolopalatal", "palatal", "velar", "labiovelar", "uvular", "pharyngeal", "glottal"];
const MANNERS: [&str; 7] = ["stop", "affricate", "fricative", "nasal", "trill", "tap", "approximant"];
fn index_of(list: &[&str], x: &str) -> f64 { list.iter().position(|y| *y == x).map_or(-1.0, |i| i as f64) }

/// Consonant pairs ADJACENT in feature space (exactly one dimension apart): candidates for a merger.
fn adjacent_consonant_pairs(inv: &Inventory) -> Vec<(Ph, Ph)> {
    let plain: Vec<&Ph> = inv.consonants.iter().filter(|c| !cf(c).long).collect();
    let mut pairs = Vec::new();
    for a in &plain {
        for b in &plain {
            if a.ipa == b.ipa { continue; }
            let (x, y) = (cf(a), cf(b));
            if x.lateral != y.lateral { continue; }
            let dp = jsmath::abs(index_of(&PLACES, &x.place) - index_of(&PLACES, &y.place));
            let dm = jsmath::abs(index_of(&MANNERS, &x.manner) - index_of(&MANNERS, &y.manner));
            let dv = if x.voice == y.voice { 0.0 } else { 1.0 };
            let da = if x.aspirated == y.aspirated { 0.0 } else { 1.0 };
            if dp + dm + dv + da != 1.0 { continue; }
            pairs.push(((*a).clone(), (*b).clone()));
        }
    }
    pairs
}

/// How monosyllabic the language's roots are, from the probe (0.5 with no probe).
fn monosyllabicity(ctx: &CatCtx) -> f64 {
    let words: Vec<&Entry> = probe(ctx).iter().filter(|e| !rest_t(e, "paradigm") && !rest_t(e, "compoundOf") && e.derived_from.is_none() && !e.form.is_empty()).collect();
    if words.is_empty() { return 0.5; }
    words.iter().filter(|e| e.form.iter().filter(|p| p.kind == PhType::V).count() <= 1).count() as f64 / words.len() as f64
}
fn tone_weight(_: &Inventory, _: Pt, ctx: &CatCtx) -> f64 { 0.05 + 2.4 * jsmath::pow(monosyllabicity(ctx), 3.0) }

/// The share of the probe's words with a coda (0.5 with no probe).
fn coda_share(ctx: &CatCtx) -> f64 {
    let words: Vec<&Entry> = probe(ctx).iter().filter(|e| !rest_t(e, "paradigm") && !e.form.is_empty()).collect();
    if words.is_empty() { return 0.5; }
    let mut n = 0.0;
    for e in &words {
        let f = &e.form;
        let mut closed = f[f.len() - 1].kind == PhType::C;
        let mut i = 1;
        while !closed && i + 1 < f.len() {
            closed = f[i - 1].kind == PhType::V && f[i].kind == PhType::C && f[i + 1].kind == PhType::C;
            i += 1;
        }
        if closed { n += 1.0; }
    }
    n / words.len() as f64
}
fn openness(_: &Inventory, _: Pt, ctx: &CatCtx) -> f64 { 0.15 + 0.85 * jsmath::min(1.0, coda_share(ctx) / 0.3) }
fn closing_repair(_: &Inventory, _: Pt, ctx: &CatCtx) -> f64 { 1.0 + 2.0 * (1.0 - jsmath::min(1.0, coda_share(ctx) / 0.3)) }

const STACK_OUTSIDE_ISOLATING: f64 = 0.4;
fn may_stack(inv: &Inventory, rng: &mut Rng, ctx: &CatCtx) -> bool {
    !inv.vowels.iter().any(|v| tone_t(vf(v))) || ctx.morphology == Some("isolating") || rng.float(0.0, 1.0) < STACK_OUTSIDE_ISOLATING
}

fn crowding(inv: &Inventory, ctx: &CatCtx) -> f64 {
    let n = ctx.consonant_count.unwrap_or(inv.consonants.len() as f64);
    jsmath::max(0.2, jsmath::min(3.0, jsmath::exp((n - ctx.consonant_target.unwrap_or(21.0)) / 8.0)))
}

fn v() -> Value { json!({ "type": "V" }) }
fn c() -> Value { json!({ "type": "C" }) }
fn word_end() -> Value { json!([{ "boundary": "#" }]) }
fn word_start() -> Value { json!([{ "boundary": "#" }]) }
fn pick_ph(rng: &mut Rng, list: &[Ph]) -> Option<Ph> { rng.pick(list).cloned() }
fn yes(_: &Inventory, _: Pt, _: &CatCtx) -> bool { true }
/// `(ctx?.probe || []).filter((e) => e.form?.some((ph, i) => i > 0 && ph.ipa === g && e.form[i - 1].type === 'C')).length`
fn glide_clusters(ctx: &CatCtx, g: &str) -> f64 {
    probe(ctx).iter().filter(|e| e.form.iter().enumerate().any(|(i, ph)| i > 0 && ph.ipa == g && e.form[i - 1].kind == PhType::C)).count() as f64
}
/// `inv.vowels[0]` when a pick found nothing: Err when there is no vowel at all (the JS reads `.ipa` of undefined).
fn or_first_vowel(inv: &Inventory, p: Option<Ph>) -> Result<Ph, String> {
    p.or_else(|| inv.vowels.first().cloned()).ok_or_else(|| "Cannot read properties of undefined (reading 'ipa')".to_string())
}

// ---------------------------------------------------------------------------------------------------------------
// The catalogue
// ---------------------------------------------------------------------------------------------------------------

pub static CATALOGUE: &[Template] = &[
    // ── LENITION ──
    Template {
        id: "intervocalic-voicing", category: "lenition", weight: 10.0, dynamic_weight: None,
        applies: |inv, _, _| !consonants_where(inv, |c| !c.voice && c.manner == "stop").is_empty(),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "intervocalic voicing",
            "a": { "type": "C", "manner": "stop", "voice": false },
            "b": { "delta": { "voice": true } },
            "env": { "before": [v()], "after": [v()] },
            "analogue": "Latin VITA > Spanish \"vida\"; the first step of the Western Romance lenition chain",
        }))),
    },
    Template {
        id: "intervocalic-spirantisation", category: "lenition", weight: 8.0, dynamic_weight: None,
        applies: |inv, _, _| !consonants_where(inv, |c| c.voice && c.manner == "stop").is_empty(),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "intervocalic spirantisation",
            "a": { "type": "C", "manner": "stop", "voice": true },
            "b": { "delta": { "manner": "fricative" } },
            "env": { "before": [v()], "after": [v()] },
            "analogue": "Spanish /b d ɡ/ → [β ð ɣ] between vowels; the second step of the same chain",
        }))),
    },
    Template {
        id: "intervocalic-elision", category: "lenition", weight: 5.0, dynamic_weight: None,
        applies: |inv, _, _| !consonants_where(inv, |c| c.voice && c.manner == "fricative").is_empty(),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "loss of intervocalic voiced fricatives",
            "a": { "type": "C", "manner": "fricative", "voice": true },
            "b": { "empty": true },
            "env": { "before": [v()], "after": [v()] },
            "analogue": "Latin CREDERE > French \"croire\"; the end of the lenition cline — the consonant disappears",
        }))),
    },
    Template {
        id: "debuccalisation", category: "lenition", weight: 4.0, dynamic_weight: None,
        applies: |inv, _, _| !consonants_where(inv, |c| c.manner == "fricative" && !c.voice && c.place != "glottal").is_empty(),
        build: |inv, rng, _, _| {
            let Some(cand) = pick_ph(rng, &consonants_where(inv, |c| c.manner == "fricative" && !c.voice && c.place != "glottal")) else { return Ok(None) };
            Ok(Some(json!({
                "label": format!("{} > h", cand.ipa),
                "a": { "is": cand.ipa }, "b": { "set": "h" },
                "env": {},
                "analogue": "Latin /f/ > Spanish /h/ (FILIUM > \"hijo\"); Proto-Polynesian *s > Hawaiian /h/. The place of articulation is lost and only the glottal gesture survives",
            })))
        },
    },
    Template {
        id: "final-lenition", category: "lenition", weight: 5.0, dynamic_weight: None,
        applies: |inv, pt, _| !codas(inv, pt).is_empty(),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "weakening of final stops",
            "a": { "type": "C", "manner": "stop" },
            "b": { "delta": { "manner": "fricative" } },
            "env": { "before": [v()], "after": word_end() },
            "analogue": "German auslaut weakening; word-final position is prosodically weak in almost every language",
        }))),
    },
    Template {
        id: "flapping", category: "lenition", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| has(inv, "t") && !has(inv, "ɾ"),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "intervocalic flapping",
            "a": { "is": ["t", "d"] }, "b": { "set": "ɾ" },
            "env": { "before": [{ "type": "V", "stress": "stressed" }], "after": [{ "type": "V", "stress": "unstressed" }] },
            "analogue": "American English \"butter\" [ˈbʌɾɚ]; conditioned by the stress fall, which is why \"atom\" flaps and \"atomic\" does not",
        }))),
    },
    // ── FORTITION ──
    Template {
        id: "initial-fortition", category: "fortition", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| !consonants_where(inv, |c| c.manner == "fricative" && c.voice).is_empty(),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "word-initial hardening",
            "a": { "type": "C", "manner": "fricative", "voice": true },
            "b": { "delta": { "manner": "stop" } },
            "env": { "before": word_start() },
            "analogue": "Germanic *j > Danish /dʒ/; word-initial position is the strongest in the word and resists weakening",
        }))),
    },
    Template {
        id: "postnasal-hardening", category: "fortition", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| inv.consonants.iter().any(|c| cf(c).manner == "nasal") && !consonants_where(inv, |c| c.manner == "fricative").is_empty(),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "post-nasal hardening",
            "a": { "type": "C", "manner": "fricative" },
            "b": { "delta": { "manner": "stop" } },
            "env": { "before": [{ "type": "C", "manner": "nasal" }] },
            "analogue": "Greek and Bantu post-nasal stops; the velum closing early gives the following segment a full closure",
        }))),
    },
    Template {
        id: "glide-strengthening", category: "fortition", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| has(inv, "j"),
        build: |inv, rng, _, _| {
            const OUTCOMES: [(&str, &str); 4] = [
                ("d͡ʒ", "Latin IAM > Italian \"già\" /d͡ʒa/"),
                ("ʝ", "Latin IAM > Spanish \"ya\" [ʝa]"),
                ("ʒ", "Latin IAM > French \"déjà\", Portuguese \"já\" /ʒa/"),
                ("d͡ʑ", "Middle Chinese initial *j- > the alveolo-palatal series of the southern dialects"),
            ];
            let present: Vec<(&str, &str)> = OUTCOMES.iter().filter(|(o, _)| has(inv, o)).cloned().collect();
            let (out, analogue) = *if !present.is_empty() { rng.pick(&present) } else { rng.pick(&OUTCOMES) }.unwrap();
            Ok(Some(json!({
                "label": format!("j > {} word-initially", out),
                "a": { "is": "j" }, "b": { "set": out },
                "env": { "before": word_start() },
                "analogue": analogue,
            })))
        },
    },
    // ── ASSIMILATION ──
    Template {
        id: "nasal-place-assimilation", category: "assimilation", weight: 9.0, dynamic_weight: None,
        applies: |inv, _, _| inv.consonants.iter().any(|c| cf(c).manner == "nasal"),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "nasal place assimilation",
            "a": { "type": "C", "manner": "nasal" },
            "b": { "assimilate": { "from": "after", "features": ["place"] } },
            "env": { "after": [{ "type": "C", "manner": ["stop", "affricate"] }] },
            "analogue": "English \"in-possible\" → \"impossible\"; near-universal, and one of the first things children acquire",
        }))),
    },
    Template {
        id: "labialisation", category: "assimilation", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).round && vf(v).back == 3.0)
            && !consonants_where(inv, |c| is(&c.place, &["velar", "uvular"]) && is(&c.manner, &["stop", "fricative"]) && !c.labialised).is_empty(),
        build: |inv, rng, _, _| {
            let mut places: Vec<String> = Vec::new();
            for c in consonants_where(inv, |c| is(&c.place, &["velar", "uvular"]) && is(&c.manner, &["stop", "fricative"]) && !c.labialised) {
                if !places.contains(&cf(&c).place) { places.push(cf(&c).place.clone()); }
            }
            if places.is_empty() { return Ok(None); }
            let place = rng.pick(&places).unwrap().clone();
            Ok(Some(json!({
                "label": format!("{} consonants round before a rounded back vowel", place),
                "a": { "type": "C", "place": place, "manner": ["stop", "fricative"], "labialised": false },
                "b": { "delta": { "labialised": true } },
                "env": { "after": [{ "type": "V", "round": true, "back": 3 }] },
                "analogue": "Proto-Indo-European had a whole labiovelar row (*kʷ *gʷ, Latin \"quis\"); Abkhaz and Ubykh built theirs the same way and have dozens of rounded consonants",
            })))
        },
    },
    Template {
        id: "secondary-palatalisation", category: "assimilation", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| has_front_vowel(inv)
            && consonants_where(inv, |c| is(&c.place, &["bilabial", "alveolar", "dental"]) && !c.palatalised
                && is(&c.manner, &["stop", "nasal", "fricative", "trill", "tap", "approximant"])).len() >= 3,
        build: |_, rng, _, _| {
            let labial = rng.bool(0.4);
            Ok(Some(json!({
                "label": format!("{} turn soft before front vowels", if labial { "labials" } else { "coronals" }),
                "a": { "type": "C", "place": if labial { json!("bilabial") } else { json!(["alveolar", "dental"]) }, "palatalised": false, "manner": ["stop", "nasal", "fricative", "trill", "tap", "approximant"] },
                "b": { "delta": { "palatalised": true } },
                "env": { "after": [{ "type": "V", "back": 1 }] },
                "analogue": "Russian and Irish: nearly every consonant has a \"soft\" partner, made before front vowels and phonemic once the vowels moved (Russian \"мат\" /mat/ \"checkmate\" against \"мать\" /matʲ/ \"mother\")",
            })))
        },
    },
    Template {
        id: "glottalisation", category: "fortition", weight: 1.0, dynamic_weight: None,
        applies: |inv, _, _| has(inv, "ʔ")
            && !consonants_where(inv, |c| !c.voice && is(&c.manner, &["stop", "affricate"]) && c.place != "glottal" && !c.glottalised).is_empty(),
        build: |_, rng, _, _| {
            let stop = json!({ "type": "C", "voice": false, "manner": ["stop", "affricate"], "place": { "not": "glottal" }, "glottalised": false });
            let before = rng.bool(0.5);
            Ok(Some(json!({
                "label": format!("a stop and the glottal stop {} it fuse into an ejective", if before { "before" } else { "after" }),
                "a": { "seq": if before { json!([{ "is": "ʔ" }, stop]) } else { json!([stop, { "is": "ʔ" }]) } },
                "b": { "keep": if before { 1 } else { 0 }, "delta": { "glottalised": true } },
                "env": {},
                "analogue": "Ejectives often begin as a stop beside a glottal stop: the Mayan and Salishan rows are reconstructed from such clusters, and Georgian and its neighbours keep a whole ejective series",
            })))
        },
    },
    Template {
        id: "labial-velarisation", category: "fortition", weight: 0.07, dynamic_weight: None,
        applies: |inv, _, _| !consonants_where(inv, |c| c.place == "velar" && c.manner == "stop" && c.labialised).is_empty(),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "the labialised velars close into labial-velar stops (kʷ > k͡p)",
            "a": { "type": "C", "place": "velar", "manner": "stop", "labialised": true },
            "b": { "delta": { "place": "labiovelar", "labialised": false } },
            "env": {},
            "analogue": "Proto-Indo-European *kʷ became p in Greek and the P-Celtic languages (Welsh pump against Irish cóig, \"five\"), plausibly by way of k͡p; Yoruba, Ewe and Igbo have the labial-velar stops themselves",
        }))),
    },
    Template {
        id: "pharyngealisation", category: "lenition", weight: 0.5, dynamic_weight: None,
        applies: |inv, _, _| !consonants_where(inv, |c| c.place == "uvular" && c.manner == "fricative").is_empty(),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "the uvular fricatives move back to the pharynx (χ > ħ, ʁ > ʕ)",
            "a": { "type": "C", "place": "uvular", "manner": "fricative" },
            "b": { "delta": { "place": "pharyngeal" } },
            "env": {},
            "analogue": "Hebrew merged Proto-Semitic *ḫ [χ] into its ħ and *ġ [ʁ] into its ʕ: its letters ח and ע each stand for two old sounds",
        }))),
    },
    Template {
        id: "implosivisation", category: "fortition", weight: 0.3, dynamic_weight: None,
        applies: |inv, _, _| !consonants_where(inv, |c| c.voice && c.manner == "stop" && is(&c.place, &["bilabial", "alveolar"]) && !c.glottalised && !c.aspirated).is_empty(),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "the voiced stops become implosive",
            "a": { "type": "C", "manner": "stop", "voice": true, "place": ["bilabial", "alveolar"], "glottalised": false, "aspirated": false },
            "b": { "delta": { "glottalised": true } },
            "env": {},
            "analogue": "Proto-Vietic *b *d became the implosives of Vietnamese (written b and đ); Sindhi, Hausa and many languages of West and Central Africa have an implosive row",
        }))),
    },
    Template {
        id: "lateral-fricativisation", category: "assimilation", weight: 1.0, dynamic_weight: None,
        applies: |inv, _, _| has(inv, "l") && (has(inv, "h") || has(inv, "s")),
        build: |inv, rng, _, _| {
            let lead = if has(inv, "h") && (!has(inv, "s") || rng.bool(0.5)) { "h" } else { "s" };
            Ok(Some(json!({
                "label": format!("{} and l fuse into a voiceless lateral fricative, ɬ", lead),
                "a": { "seq": [{ "is": lead }, { "is": "l" }] },
                "b": { "keep": 1, "delta": { "manner": "fricative", "voice": false } },
                "env": {},
                "analogue": "Old English and Icelandic hl- (hlāf \"loaf\", Icelandic hlaupa \"run\") made one voiceless lateral of h and l; Welsh ll (Llanelli), Zulu hl and Navajo ł are the same sound",
            })))
        },
    },
    Template {
        id: "retroflexion", category: "assimilation", weight: 2.0, dynamic_weight: None,
        applies: |inv, _, _| inv.consonants.iter().any(|c| is(&cf(c).manner, &["trill", "tap", "approximant"]) && cf(c).place == "alveolar" && !cf(c).lateral)
            && !consonants_where(inv, |c| is(&c.place, &["alveolar", "dental"]) && is(&c.manner, &["stop", "nasal", "fricative"]) && !c.lateral).is_empty(),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "r fuses with the coronal after it into a retroflex",
            "a": { "seq": [{ "type": "C", "manner": ["trill", "tap", "approximant"], "place": "alveolar", "lateral": false }, { "type": "C", "place": ["alveolar", "dental"], "manner": ["stop", "nasal", "fricative"], "lateral": false }] },
            "b": { "keep": 1, "delta": { "place": "retroflex" } },
            "env": {},
            "analogue": "Swedish and Norwegian rt, rd, rn, rs became ʈ ɖ ɳ ʂ (\"kort\" [kɔʈ]); the same fusion fed the retroflex row of the Indo-Aryan languages",
        }))),
    },
    Template {
        id: "uvularisation", category: "assimilation", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).back == 3.0 && vf(v).height >= 4.0) && !consonants_where(inv, uvularisable).is_empty(),
        build: |inv, rng, _, _| {
            let targets = consonants_where(inv, uvularisable);
            if targets.is_empty() { return Ok(None); }
            let t = pick_ph(rng, &targets).unwrap();
            let voiced_stop = cf(&t).voice && cf(&t).manner == "stop";
            Ok(Some(json!({
                "label": format!("{} backs to a uvular{} before a low back vowel", t.ipa, if voiced_stop { " fricative" } else { "" }),
                "a": { "is": t.ipa }, "b": { "delta": if voiced_stop { json!({ "place": "uvular", "manner": "fricative" }) } else { json!({ "place": "uvular" }) } },
                "env": { "after": [{ "type": "V", "back": 3, "height": { "min": 4 } }] },
                "analogue": "Kazakh and Kyrgyz say [q] before back vowels and [k] before front ones; in Arabic, Quechua and the Inuit languages /q/ is a phoneme of its own",
            })))
        },
    },
    Template {
        id: "uvular-spirantisation", category: "lenition", weight: 2.0, dynamic_weight: None,
        applies: |inv, _, _| !consonants_where(inv, |c| c.place == "uvular" && c.manner == "stop").is_empty()
            && consonants_where(inv, |c| c.place == "uvular" && c.manner == "fricative").is_empty(),
        build: |inv, rng, _, _| {
            let stops = consonants_where(inv, |c| c.place == "uvular" && c.manner == "stop");
            if stops.is_empty() || !consonants_where(inv, |c| c.place == "uvular" && c.manner == "fricative").is_empty() { return Ok(None); }
            let t = pick_ph(rng, &stops).unwrap();
            Ok(Some(json!({
                "label": format!("{} becomes a fricative between vowels", t.ipa),
                "a": { "is": t.ipa }, "b": { "delta": { "manner": "fricative" } },
                "env": { "before": [v()], "after": [v()] },
                "analogue": "Kazakh and Uzbek q is [χ] between vowels; the Inuit languages have q beside ʁ",
            })))
        },
    },
    Template {
        id: "palatalisation", category: "assimilation", weight: 10.0, dynamic_weight: None,
        applies: |inv, _, _| has_front_vowel(inv) && (has(inv, "k") || has(inv, "t") || has(inv, "ɡ")),
        build: |inv, rng, _, _| {
            let targets = consonants_where(inv, |c| is(&c.place, &["velar", "alveolar"]) && c.manner == "stop");
            if targets.is_empty() { return Ok(None); }
            let t = pick_ph(rng, &targets).unwrap();
            let has_voiced_obstruents = inv.consonants.iter().any(|c| cf(c).voice && is(&cf(c).manner, &["stop", "affricate", "fricative"]));
            let voiced = cf(&t).voice && has_voiced_obstruents;
            let velar = cf(&t).place == "velar";
            let out = if velar { if voiced { "d͡ʒ" } else { "t͡ʃ" } } else if voiced { "d͡ʑ" } else { "t͡ɕ" };
            Ok(Some(json!({
                "label": format!("{} > {} before a front vowel", t.ipa, out),
                "a": { "is": t.ipa }, "b": { "set": out },
                "env": { "after": [{ "any": [{ "type": "V", "back": 1 }, { "is": "j" }] }] },
                "analogue": if velar {
                    "Latin CENTUM /k/ → Italian \"cento\" /tʃ/ — the most frequent conditioned change on earth, and the reason English spelling has soft ⟨c⟩ and ⟨g⟩"
                } else { "Japanese /ti/ > /t͡ɕi/ (チ); Polish and Russian palatalised dentals" },
            })))
        },
    },
    Template {
        id: "umlaut", category: "assimilation", weight: 6.0, dynamic_weight: None,
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).back == 3.0) && (has(inv, "i") || has(inv, "j")),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "i-umlaut (fronting before /i/ or /j/)",
            "a": { "type": "V", "back": 3 },
            "b": { "delta": { "back": 1 } },
            "env": { "after": [{ "any": [c(), v()] }, { "any": [{ "is": "i" }, { "is": "j" }] }] },
            "analogue": "Proto-Germanic *mūsiz > Old English \"mȳs\" > \"mice\"; the trigger is then usually lost, stranding the umlaut as the sole plural marker",
            "note": "A classic counterbleeding setup: when the conditioning /i/ later drops, the fronting becomes opaque and turns into morphology.",
        }))),
    },
    Template {
        id: "vowel-harmony-spread", category: "assimilation", weight: 4.0, dynamic_weight: None,
        applies: |inv, _, _| inv.vowels.iter().filter(|v| vf(v).back == 1.0).count() >= 2 && inv.vowels.iter().filter(|v| vf(v).back == 3.0).count() >= 2,
        build: |_, _, _, _| Ok(Some(json!({
            "label": "backness harmony spreads rightwards",
            "a": { "type": "V", "stress": "unstressed" },
            "b": { "assimilate": { "from": "before", "features": ["back"], "nearest": "V" } },
            "env": { "before": [{ "type": "V", "stress": "stressed" }, c()] },
            "analogue": "Turkish and Finnish vowel harmony; the stressed vowel dictates the backness of everything after it",
        }))),
    },
    Template {
        id: "final-devoicing", category: "assimilation", weight: 7.0, dynamic_weight: None,
        applies: |inv, pt, _| has_voicing_contrast(inv) && pt.map_or(0.0, |p| p.coda.max) > 0.0,
        build: |_, _, _, _| Ok(Some(json!({
            "label": "final devoicing",
            "a": { "type": "C", "voice": true, "manner": ["stop", "fricative", "affricate"] },
            "b": { "delta": { "voice": false } },
            "env": { "after": word_end() },
            "analogue": "German \"Rad\" and \"Rat\" both /raːt/; Russian, Dutch, Polish, Turkish all do the same. Voicing is hard to maintain with no following vowel to carry it",
        }))),
    },
    Template {
        id: "vowel-nasalisation", category: "assimilation", weight: 0.8, dynamic_weight: None,
        applies: |inv, pt, _| inv.consonants.iter().any(|c| cf(c).manner == "nasal") && pt.map_or(false, |p| p.coda.allowed.iter().any(|x| is(x, &["n", "m", "ŋ"]))),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "vowel nasalisation before a nasal coda",
            "a": { "type": "V" },
            "b": { "delta": { "nasal": true } },
            "env": { "after": [{ "type": "C", "manner": "nasal" }, { "any": [{ "type": "C" }, { "boundary": "#" }] }] },
            "analogue": "French VINUM > \"vin\" /vɛ̃/; the nasal is then lost and the nasalisation becomes contrastive — a split, created properly",
        }))),
    },
    Template {
        id: "nasal-coda-loss", category: "deletion", weight: 0.0, dynamic_weight: None,
        applies: |inv, _, _| inv.consonants.iter().any(|c| cf(c).manner == "nasal"),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "the final nasal is lost, leaving the vowel nasal",
            "a": { "type": "C", "manner": "nasal" }, "b": { "empty": true },
            "env": { "before": [{ "type": "V", "nasal": true }], "after": word_end() },
            "analogue": "French bon /bɔ̃/, Portuguese bom /bõ/: the vowel keeps the nasal the word lost",
        }))),
    },
    // ── DISSIMILATION ──
    Template {
        id: "liquid-dissimilation", category: "dissimilation", weight: 2.0, dynamic_weight: None,
        applies: |inv, _, _| has(inv, "r") && has(inv, "l"),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "r … r > l … r",
            "a": { "is": "r" }, "b": { "set": "l" },
            "env": { "after": [{ "any": [c(), v()] }, { "any": [c(), v()] }, { "is": "r" }] },
            "probability": 0.6,
            "analogue": "Latin PEREGRINUS > \"pilgrim\"; ARBOREM > Spanish \"árbol\". Sporadic rather than regular, which is why it is modelled probabilistically",
        }))),
    },
    Template {
        id: "grassmann", category: "dissimilation", weight: 2.0, dynamic_weight: None,
        applies: |inv, _, _| inv.consonants.iter().any(|c| cf(c).aspirated),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "Grassmann's Law (deaspiration of the first of two aspirates)",
            "a": { "type": "C", "aspirated": true },
            "b": { "delta": { "aspirated": false } },
            "env": { "after": [{ "any": [c(), v()] }, { "any": [c(), v()] }, { "type": "C", "aspirated": true }] },
            "analogue": "Sanskrit *bʰabʰūva > \"babhūva\"; Greek *tʰritʰos > \"tritos\". Discovered by the same Grassmann as the algebra",
        }))),
    },
    // ── DELETION ──
    Template {
        id: "apocope", category: "deletion", weight: 8.0, dynamic_weight: Some(openness),
        applies: yes,
        build: |_, _, _, _| Ok(Some(json!({
            "label": "apocope (loss of the final unstressed vowel)",
            "a": { "type": "V", "stress": "unstressed" },
            "b": { "empty": true },
            "env": { "before": [c()], "after": word_end() },
            "analogue": "Latin PANEM > French \"pain\"; Old English \"nama\" > \"name\" > /neɪm/. The main engine of case-system collapse",
            "note": "This is the rule that kills inflection. Every case ending sitting in a final unstressed syllable dies here at once.",
        }))),
    },
    Template {
        id: "syncope", category: "deletion", weight: 6.0, dynamic_weight: Some(openness),
        applies: yes,
        build: |_, _, _, _| Ok(Some(json!({
            "label": "syncope (loss of a medial unstressed vowel)",
            "a": { "type": "V", "stress": "unstressed" },
            "b": { "empty": true },
            "env": { "before": [{ "type": "V", "stress": "stressed" }, c()], "after": [c(), v()] },
            "analogue": "Latin CALIDUM > Spanish \"caldo\"; English \"chocolate\" /ˈtʃɒklət/. Creates clusters the language must then repair",
        }))),
    },
    Template {
        id: "pretonic-syncope", category: "deletion", weight: 1.5, dynamic_weight: Some(openness),
        applies: yes,
        build: |_, _, _, _| Ok(Some(json!({
            "label": "the unstressed vowel of a first syllable is lost (CVCV́ > CCV́)",
            "a": { "type": "V", "stress": "unstressed" },
            "b": { "empty": true },
            "env": { "before": [{ "boundary": "#" }, c()], "after": [c(), { "type": "V", "stress": "stressed" }] },
            "analogue": "Common Slavic lost its weak vowels: *mъnogo, *dъva and *kъto became Russian mnogo, dva and kto",
        }))),
    },
    Template {
        id: "final-consonant-loss", category: "deletion", weight: 6.0, dynamic_weight: Some(closing_repair),
        applies: |inv, pt, _| !codas(inv, pt).is_empty(),
        build: |inv, rng, pt, ctx| {
            if rng.bool(if ctx.open { 0.6 } else { 0.2 }) {
                return Ok(Some(json!({
                    "label": "every final consonant is lost",
                    "a": { "type": "C" }, "b": { "empty": true },
                    "env": { "after": word_end() },
                    "analogue": "Proto-Oceanic to Proto-Polynesian lost every final consonant, which is why Polynesian words all end in a vowel",
                })));
            }
            let pool = codas(inv, pt);
            let Some(target) = rng.pick(&pool).cloned() else { return Ok(None) };
            Ok(Some(json!({
                "label": format!("loss of final {}", target),
                "a": { "is": target }, "b": { "empty": true },
                "env": { "after": word_end() },
                "analogue": "Latin final -M and -S lost across Romance; Middle Chinese final stops lost in Mandarin — where their loss is exactly what produced the tone categories",
            })))
        },
    },
    Template {
        id: "cluster-simplification", category: "deletion", weight: 6.0, dynamic_weight: Some(closing_repair),
        applies: yes,
        build: |_, _, _, _| Ok(Some(json!({
            "label": "cluster simplification",
            "a": { "type": "C", "manner": "stop" },
            "b": { "empty": true },
            "env": { "after": [{ "type": "C", "manner": ["stop", "fricative", "affricate", "nasal", "trill", "tap", "approximant"] }] },
            "analogue": "Latin SEPTEM > Spanish \"siete\"; English \"knight\" losing its /k/",
        }))),
    },
    Template {
        id: "glide-loss", category: "deletion", weight: 0.5,
        dynamic_weight: Some(|inv, pt, ctx| if ctx.open { closing_repair(inv, pt, ctx) } else { 0.3 }),
        applies: |inv, _, _| has(inv, "j") || has(inv, "w"),
        build: |inv, _, _, ctx| {
            let cj = if has(inv, "j") { glide_clusters(ctx, "j") } else { -1.0 };
            let cw = if has(inv, "w") { glide_clusters(ctx, "w") } else { -1.0 };
            let glide = if cj >= cw { "j" } else { "w" };
            Ok(Some(json!({
                "label": format!("{} is lost after a consonant (C{} > C)", glide, glide),
                "a": { "is": glide }, "b": { "empty": true },
                "env": { "before": [{ "type": "C" }] },
                "analogue": if glide == "j" { "American English tune and news, said without the y of British [tjuːn]" } else { "French qui and quand, said with a plain [k] for the Latin qu" },
            })))
        },
    },
    Template {
        id: "cluster-assimilation", category: "assimilation", weight: 1.0,
        dynamic_weight: Some(|inv, pt, ctx| if ctx.open { closing_repair(inv, pt, ctx) } else { 0.3 }),
        applies: yes,
        build: |_, _, _, _| Ok(Some(json!({
            "label": "a consonant before another takes on its sound (C1C2 > C2C2)",
            "a": { "type": "C" },
            "b": { "assimilate": { "from": "after", "features": ["place", "manner", "voice", "lateral", "aspirated", "glottalised", "palatalised", "labialised"] } },
            "env": { "before": [v()], "after": [{ "type": "C", "lateral": false, "manner": { "not": ["approximant", "trill", "tap"] } }] },
            "analogue": "Sanskrit karma, dharma and sapta became Pali kamma, dhamma and satta: Middle Indo-Aryan assimilated nearly every cluster, and the doubled consonants later shortened (Hindi kām, sāt)",
        }))),
    },
    Template {
        id: "glide-coalescence", category: "assimilation", weight: 2.0, dynamic_weight: Some(closing_repair),
        applies: |inv, _, _| has(inv, "j") || has(inv, "w"),
        build: |inv, rng, _, ctx| {
            let cj = if has(inv, "j") { glide_clusters(ctx, "j") } else { -1.0 };
            let cw = if has(inv, "w") { glide_clusters(ctx, "w") } else { -1.0 };
            let j = cj > cw || (cj == cw && has(inv, "j") && rng.bool(0.7));
            let glide = if j { "j" } else { "w" };
            Ok(Some(json!({
                "label": format!("a consonant and the {} after it fall together (C{} > C{})", glide, glide, if j { "ʲ" } else { "ʷ" }),
                "a": { "seq": [{ "any": [
                    { "type": "C", "manner": { "not": ["approximant"] }, "palatalised": false, "labialised": false, "place": { "not": ["glottal", "pharyngeal"] } },
                    { "type": "C", "lateral": true, "palatalised": false, "labialised": false },
                ] }, { "is": glide }] },
                "b": { "keep": 0, "delta": if j { json!({ "palatalised": true }) } else { json!({ "labialised": true }) } },
                "env": {},
                "analogue": if j {
                    "Latin -nj- and -lj- became Spanish ñ and Italian gli (vinea > viña, filia > figlia); Common Slavic *Cj became palatals (*světja > Russian sveča)"
                } else { "Latin qu and gu were single labialised stops, kʷ and ɡʷ, as the Proto-Indo-European *kʷ was" },
            })))
        },
    },
    Template {
        id: "paragoge", category: "insertion", weight: 1.0,
        dynamic_weight: Some(|inv, pt, ctx| if ctx.open { 1.0 } else { 0.1 + (closing_repair(inv, pt, ctx) - 1.0) }),
        applies: yes,
        build: |inv, rng, _, _| {
            let picked = pick_ph(rng, &vowels_where(inv, |x| !x.nasal && !x.long && !tone_t(x) && x.height >= 1.0));
            let v = or_first_vowel(inv, picked)?;
            Ok(Some(json!({
                "label": format!("a vowel is added after a final consonant (∅ > {} / C_#)", v.ipa),
                "a": { "empty": true }, "b": { "set": v.ipa },
                "env": { "before": [{ "type": "C" }], "after": word_end() },
                "analogue": "Japanese and Hawaiian end every loan in a vowel (Christmas: kurisumasu, Kalikimaka); Sardinian added echo vowels to Latin final consonants (tempus > tempusu)",
            })))
        },
    },
    Template {
        id: "degemination", category: "deletion", weight: 4.0, dynamic_weight: None,
        applies: |_, _, ctx| !geminates_in(ctx).is_empty(),
        build: |_, rng, _, ctx| {
            let Some(g) = rng.pick(&geminates_in(ctx)).cloned() else { return Ok(None) };
            Ok(Some(json!({
                "label": format!("{}{} > {} (degemination)", g, g, g),
                "a": { "seq": [{ "is": g }, { "is": g }] },
                "b": { "keep": 0 },
                "env": {},
                "analogue": "Western Romance lost its obstruent geminates: Latin GUTTAM > Spanish \"gota\", CUPPAM > \"copa\"",
            })))
        },
    },
    // ── INSERTION ──
    Template {
        id: "prothesis", category: "insertion", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| has(inv, "s"),
        build: |inv, rng, _, _| {
            let picked = pick_ph(rng, &vowels_where(inv, |x| x.height <= 3.0));
            let v = or_first_vowel(inv, picked)?;
            Ok(Some(json!({
                "label": format!("∅ > {} / #_ sC", v.ipa),
                "a": { "empty": true }, "b": { "set": v.ipa },
                "env": { "before": word_start(), "after": [{ "is": "s" }, { "type": "C", "manner": { "not": "approximant" } }] },
                "analogue": "Latin SCHOLA > Spanish \"escuela\"; still productive today in \"estrés\", \"esnob\"",
            })))
        },
    },
    Template {
        id: "anaptyxis", category: "insertion", weight: 3.0, dynamic_weight: Some(closing_repair),
        applies: yes,
        build: |inv, rng, _, ctx| {
            let picked = pick_ph(rng, &vowels_where(inv, |x| x.height == 3.0 || x.back == 2.0));
            let v = or_first_vowel(inv, picked)?;
            Ok(Some(json!({
                "label": "epenthesis in a liquid cluster",
                "a": { "empty": true }, "b": { "set": v.ipa },
                "env": {
                    "before": [{ "type": "C", "manner": if ctx.open { json!(["stop", "fricative", "affricate", "nasal"]) } else { json!(["stop", "fricative"]) } }],
                    "after": [if ctx.open { json!({ "any": [{ "class": "liquid" }, { "is": "w" }] }) } else { json!({ "class": "liquid" }) }],
                },
                "analogue": "Old English \"æcern\" > \"acorn\"; Dutch \"melk\" [mɛlək]. The cluster is broken up rather than simplified",
            })))
        },
    },
    Template {
        id: "excrescent-stop", category: "insertion", weight: 2.0, dynamic_weight: None,
        applies: |inv, _, _| inv.consonants.iter().any(|c| cf(c).manner == "nasal") && has(inv, "s"),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "excrescent stop between a nasal and a fricative",
            "a": { "empty": true }, "b": { "set": "t" },
            "env": { "before": [{ "is": "n" }], "after": [{ "is": "s" }] },
            "analogue": "Latin *emere > English \"empty\"; \"Thomson\" → \"Thompson\". The velum closes before the oral gesture releases, and a stop falls out",
        }))),
    },
    // ── REARRANGEMENT ──
    Template {
        id: "liquid-metathesis", category: "rearrangement", weight: 2.0, dynamic_weight: None,
        applies: |inv, _, _| has(inv, "r") || has(inv, "l"),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "metathesis of a coda liquid",
            "a": { "seq": [v(), { "class": "liquid" }] }, "b": { "swap": true },
            "env": { "before": [{ "boundary": "#" }, c()], "after": [{ "not": { "type": "V" } }] },
            "analogue": "Proto-Slavic *gordъ > Old Church Slavonic \"gradъ\", *melko > \"mlěko\" — the liquid closing a syllable moves in front of its vowel, opening it",
        }))),
    },
    // ── VOWEL CHANGES ──
    Template {
        id: "reduction-to-schwa", category: "vowel", weight: 2.5, dynamic_weight: None,
        applies: yes,
        build: |_, _, _, _| Ok(Some(json!({
            "label": "unstressed vowels reduce to schwa",
            "a": { "type": "V", "stress": "unstressed" },
            "b": { "set": "ə" },
            "env": {},
            "analogue": "English \"atom\"/\"atomic\"; the reason English spelling and pronunciation diverge so badly in unstressed syllables",
            "note": "Reduction is the step before deletion. A language that reduces has already started dismantling its unstressed morphology.",
        }))),
    },
    Template {
        id: "schwa-syncope", category: "deletion", weight: 5.0, dynamic_weight: None,
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).height == 3.0 && vf(v).back == 2.0 && !vf(v).round && !tone_t(vf(v))),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "loss of the reduced vowel between consonants",
            "a": { "type": "V", "stress": "unstressed", "height": 3, "back": 2, "round": false, "tone": null, "long": false },
            "b": { "empty": true },
            "env": { "before": [{ "type": "C" }], "after": [{ "type": "C" }] },
            "conditions": { "maxRank": 900 },
            "analogue": "French \"samedi\" [samdi] vs \"vendredi\" [vɑ̃dʁədi]; English \"chocolate\", \"camera\", \"family\"",
        }))),
    },
    Template {
        id: "quantity-collapse", category: "vowel", weight: 4.0, dynamic_weight: None,
        applies: |inv, pt, _| !pt.map_or(false, |p| p.nucleus.long_vowels) && inv.vowels.iter().any(|v| vf(v).long),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "loss of contrastive vowel length",
            "a": { "type": "V", "long": true }, "b": { "delta": { "long": false } },
            "env": {},
            "analogue": "Ancient → Modern Greek lost quantity outright; Russian and most Slavic likewise",
        }))),
    },
    Template {
        id: "consonant-merger", category: "other", weight: 5.0,
        dynamic_weight: Some(|inv, _, ctx| crowding(inv, ctx)),
        applies: |inv, _, _| !adjacent_consonant_pairs(inv).is_empty(),
        build: |inv, rng, _, _| {
            let Some((from, to)) = rng.pick(&adjacent_consonant_pairs(inv)).cloned() else { return Ok(None) };
            Ok(Some(json!({
                "label": format!("{} merges into {}", from.ipa, to.ipa),
                "a": { "is": from.ipa }, "b": { "set": to.ipa },
                "env": {},
                "analogue": "Spanish merged /b/ and /v/; most of English merged /ʍ/ into /w/; Old English lost the /x/ of \"niht\"",
            })))
        },
    },
    Template {
        id: "voicing-merger", category: "other", weight: 0.32,
        dynamic_weight: Some(|_, _, ctx| 0.1 + 1.5 * jsmath::pow(1.0 - monosyllabicity(ctx), 2.0)),
        applies: |inv, _, _| inv.consonants.iter().any(|c| cf(c).voice && is(&cf(c).manner, &["stop", "affricate"]))
            && inv.consonants.iter().any(|c| !cf(c).voice && is(&cf(c).manner, &["stop", "affricate"])),
        build: |_, rng, _, _| {
            let fricatives = rng.bool(0.8);
            Ok(Some(json!({
                "label": format!("the voiced {} merge with the voiceless", if fricatives { "obstruents" } else { "stops" }),
                "a": { "type": "C", "voice": true, "manner": if fricatives { json!(["stop", "affricate", "fricative"]) } else { json!(["stop", "affricate"]) }, "place": { "not": "glottal" }, "lateral": false },
                "b": { "delta": { "voice": false } },
                "env": {},
                "analogue": "Tocharian merged all three Proto-Indo-European stop rows into one voiceless row; the Polynesian languages, Finnish and most Australian languages have no voicing contrast in their stops",
            })))
        },
    },
    Template {
        id: "fricative-devoicing", category: "other", weight: 1.2, dynamic_weight: None,
        applies: |inv, _, _| inv.consonants.iter().any(|c| cf(c).voice && cf(c).manner == "fricative" && cf(c).place != "glottal" && !cf(c).lateral),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "the voiced fricatives merge with the voiceless",
            "a": { "type": "C", "voice": true, "manner": "fricative", "place": { "not": "glottal" }, "lateral": false },
            "b": { "delta": { "voice": false } },
            "env": {},
            "analogue": "Spanish devoiced its sibilants in the sixteenth century (/z ʒ dz/ > /s ʃ ts/) and kept /b d ɡ/; Dutch in the Netherlands is merging /v z/ into /f s/",
        }))),
    },
    Template {
        id: "liquid-merger", category: "other", weight: 0.5, dynamic_weight: None,
        applies: |inv, _, _| has(inv, "l") && inv.consonants.iter().any(|c| cf(c).place == "alveolar" && !cf(c).lateral && is(&cf(c).manner, &["trill", "tap", "approximant"])),
        build: |inv, rng, _, _| {
            let Some(rhotic) = inv.consonants.iter().find(|c| cf(c).place == "alveolar" && !cf(c).lateral && is(&cf(c).manner, &["tap", "trill", "approximant"])).cloned() else { return Ok(None) };
            let to_rhotic = rng.bool(0.5);
            Ok(Some(if to_rhotic { json!({
                "label": format!("l merges into {}: one liquid, and no lateral", rhotic.ipa),
                "a": { "type": "C", "place": "alveolar", "lateral": true, "manner": "approximant" },
                "b": { "delta": { "lateral": false, "manner": cf(&rhotic).manner } },
                "env": {},
                "analogue": "Japanese and Korean have a single liquid; Japanese /r/ is a flap that never contrasts with an l",
            }) } else { json!({
                "label": format!("{} merges into l: one liquid, and no r", rhotic.ipa),
                "a": { "type": "C", "place": "alveolar", "lateral": false, "manner": ["trill", "tap", "approximant"] },
                "b": { "delta": { "lateral": true, "manner": "approximant" } },
                "env": {},
                "analogue": "Hawaiian merged Proto-Polynesian *l and *r into its one l; Mandarin has l and no trill or flap",
            }) }))
        },
    },
    Template {
        id: "velar-nasal-merger", category: "other", weight: 0.5, dynamic_weight: None,
        applies: |inv, _, _| has(inv, "ŋ") && has(inv, "n"),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "ŋ merges into n",
            "a": { "type": "C", "place": "velar", "manner": "nasal" },
            "b": { "delta": { "place": "alveolar" } },
            "env": {},
            "analogue": "Hawaiian n is Proto-Polynesian *ŋ (Proto-Polynesian *taŋata \"person\" > Hawaiian kanaka), where Samoan keeps it; Mandarin lost Middle Chinese initial ŋ- altogether",
        }))),
    },
    Template {
        id: "place-merger", category: "other", weight: 2.0, dynamic_weight: None,
        applies: |inv, _, _| (has(inv, "t") && has(inv, "k")) || (has(inv, "k") && has(inv, "ʔ")),
        build: |inv, rng, _, _| {
            let mut options: Vec<(&str, &str, &str)> = Vec::new();
            if has(inv, "t") && has(inv, "k") { options.push(("t", "k", "Hawaiian *t became /k/ (\"tapu\" > \"kapu\"), and colloquial Samoan does the same today")); }
            if has(inv, "k") && has(inv, "ʔ") { options.push(("k", "ʔ", "Hawaiian and Tahitian *k became the glottal stop; Hawaiian now has eight consonants")); }
            if options.is_empty() { return Ok(None); }
            let (from, to, analogue) = *rng.pick(&options).unwrap();
            Ok(Some(json!({
                "label": format!("{} merges into {}", from, to),
                "a": { "is": from }, "b": { "set": to },
                "env": {},
                "analogue": analogue,
            })))
        },
    },
    Template {
        id: "vowel-merger", category: "vowel", weight: 6.0,
        dynamic_weight: Some(|inv, _, _| jsmath::max(0.3, jsmath::min(3.0, jsmath::exp((inv.vowels.len() as f64 - 7.0) / 3.0)))),
        applies: |inv, _, _| !adjacent_vowel_pairs(inv).is_empty(),
        build: |inv, rng, _, _| {
            let Some((from, to)) = rng.pick(&adjacent_vowel_pairs(inv)).cloned() else { return Ok(None) };
            Ok(Some(json!({
                "label": format!("{} merges into {}", from.ipa, to.ipa),
                "a": { "is": from.ipa }, "b": { "set": to.ipa },
                "env": {},
                "analogue": "Vulgar Latin ĭ and ē merge as /e/, ŭ and ō as /o/ — the change that rebuilt the Romance vowel system on quality; English \"meet\"/\"meat\"",
            })))
        },
    },
    Template {
        id: "denasalisation", category: "vowel", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).nasal),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "denasalisation of vowels",
            "a": { "type": "V", "nasal": true }, "b": { "delta": { "nasal": false } },
            "env": {},
            "analogue": "French \"bon\" /bɔ̃/ ~ \"bonne\" /bɔn/ — the nasal vowel denasalises before an intervocalic nasal",
        }))),
    },
    Template {
        id: "raising", category: "vowel", weight: 6.0, dynamic_weight: None,
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).height >= 2.0 && vf(v).height <= 4.0),
        build: |inv, rng, _, _| {
            let pool = vowels_where(inv, |v| v.height >= 2.0 && v.height <= 4.0);
            let Some(t) = pick_ph(rng, &pool) else { return Ok(None) };
            Ok(Some(json!({
                "label": format!("{} raises", t.ipa),
                "a": { "is": t.ipa }, "b": { "delta": { "height": "-1" } },
                "env": {},
                "analogue": "The Great Vowel Shift raised every English long vowel one step; Middle English /eː/ > /iː/ is why \"meet\" is spelled the way it is",
            })))
        },
    },
    Template {
        id: "lowering", category: "vowel", weight: 4.0, dynamic_weight: None,
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).height <= 3.0),
        build: |inv, rng, _, _| {
            let Some(t) = pick_ph(rng, &vowels_where(inv, |v| v.height <= 3.0)) else { return Ok(None) };
            Ok(Some(json!({
                "label": format!("{} lowers", t.ipa),
                "a": { "is": t.ipa }, "b": { "delta": { "height": "+1" } },
                "env": {},
                "analogue": "Vulgar Latin ĭ > e, ŭ > o — the change that rebuilt the Romance vowel system on quality instead of length",
            })))
        },
    },
    Template {
        id: "monophthongisation", category: "vowel", weight: 6.0, dynamic_weight: None,
        applies: |_, pt, _| pt.map_or(false, |p| !p.nucleus.diphthongs.is_empty()),
        build: |_, rng, pt, _| {
            let Some(pt) = pt else { return Err("Cannot read properties of null (reading 'nucleus')".into()) };
            let Some(d) = rng.pick(&pt.nucleus.diphthongs).cloned() else { return Ok(None) };
            // between the two members: /ai/ > /e/, /au/ > /o/; else the first UTF-16 unit
            let target = if d.starts_with('a') && d.ends_with('i') { "e".to_string() }
                else if d.starts_with('a') && d.ends_with('u') { "o".to_string() }
                else { crate::js::char_at16(&d, 0) };
            Ok(Some(json!({
                "label": format!("{} > {}", d, target),
                "a": { "seq": d.chars().map(|ch| json!({ "is": ch.to_string() })).collect::<Vec<_>>() },
                "b": { "set": target },
                "env": {},
                "analogue": "Latin AURUM > Spanish \"oro\"; Greek /ai/ > /e/. The two targets collapse into a single articulation between them",
            })))
        },
    },
    Template {
        id: "diphthongisation", category: "vowel", weight: 5.0, dynamic_weight: None,
        // (`v.f.stress !== undefined`: every vowel carries a stress feature)
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).height >= 3.0 && vf(v).height <= 4.0),
        build: |inv, rng, _, _| {
            let Some(t) = pick_ph(rng, &vowels_where(inv, |v| v.height >= 3.0 && v.height <= 4.0)) else { return Ok(None) };
            let glide = if vf(&t).back == 3.0 { "w" } else { "j" };
            Ok(Some(json!({
                "label": format!("stressed {} > {}{}", t.ipa, glide, t.ipa),
                "a": { "is": t.ipa, "stress": "stressed" },
                "b": { "set": format!("{}{}", glide, t.ipa) },
                "env": { "before": [{ "not": { "any": [{ "is": "j" }, { "is": "w" }, if glide == "j" { json!({ "palatalised": true }) } else { json!({ "labialised": true }) }] } }] },
                "analogue": "Latin FOCUM > Spanish \"fuego\", PETRAM > \"piedra\"; stressed syllables lengthen and then break",
            })))
        },
    },
    Template {
        id: "breaking", category: "vowel", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).back == 1.0) && (has(inv, "r") || has(inv, "l")),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "breaking before a liquid",
            "a": { "type": "V", "back": 1, "height": { "min": 2, "max": 4 } },
            "b": { "set": "ea" },
            "env": { "before": [{ "not": { "type": "V" } }], "after": [{ "class": "liquid" }] },
            "analogue": "Old English breaking: *ærm > \"earm\" (arm). The back resonance of the liquid pulls a glide out of the vowel",
        }))),
    },
    // ── PROSODIC ──
    Template {
        id: "compensatory-lengthening", category: "prosodic", weight: 5.0, dynamic_weight: None,
        applies: |inv, pt, _| !codas(inv, pt).is_empty(),
        build: |inv, rng, pt, _| {
            let pool: Vec<String> = codas(inv, pt).into_iter().filter(|x| is(x, &["s", "h", "n", "r"])).collect();
            let Some(target) = rng.pick(&pool).cloned() else { return Ok(None) };
            Ok(Some(json!({
                "label": format!("loss of coda {} with compensatory lengthening", target),
                "a": { "seq": [v(), { "is": target }] },
                "b": { "keep": 0, "delta": { "long": true } },
                "env": { "after": [{ "any": [c(), { "boundary": "#" }] }] },
                "analogue": "Latin *kasnus > \"cānus\"; Ionic Greek *odwos > \"oudos\". The syllable keeps its weight even though the consonant is gone — which is why the vowel lengthens rather than the syllable simply shrinking",
            })))
        },
    },
    Template {
        id: "tonogenesis-coda", category: "prosodic", weight: 1.0, dynamic_weight: Some(tone_weight),
        applies: |inv, pt, _| codas(inv, pt).iter().any(|x| is(x, &["h", "s", "ʔ"])),
        build: |inv, rng, pt, ctx| {
            let sources: Vec<String> = codas(inv, pt).into_iter().filter(|x| is(x, &["h", "s", "ʔ"])).collect();
            if sources.is_empty() || !may_stack(inv, rng, ctx) { return Ok(None); }
            let source = rng.pick(&sources).unwrap().clone();
            let high = source == "ʔ";
            Ok(Some(json!({
                "label": format!("tonogenesis: coda {} > {} tone", source, if high { "high" } else { "low" }),
                "a": { "seq": [v(), { "is": source }] },
                "b": { "keep": 0, "delta": { "tone": if high { 5 } else { 1 } } },
                "env": { "after": [{ "boundary": "#" }] },
                "analogue": "Vietnamese: final *-s and *-h produced the sắc and nặng tones, then vanished. Middle Chinese *-ʔ gave the rising tone the same way",
                "note": "A SPLIT done properly: the coda transfers its cue to pitch, then disappears, leaving a contrast nothing on the surface explains.",
            })))
        },
    },
    Template {
        id: "tonogenesis-voicing", category: "prosodic", weight: 1.0, dynamic_weight: Some(tone_weight),
        applies: |inv, _, _| has_voicing_contrast(inv),
        build: |inv, rng, _, ctx| Ok(if !may_stack(inv, rng, ctx) { None } else { Some(json!({
            "label": "tonogenesis: voiced onsets lower the following vowel’s pitch",
            "a": { "type": "V" },
            "b": { "delta": { "tone": 2 } },
            "env": { "before": [{ "type": "C", "voice": true, "manner": ["stop", "affricate", "fricative"] }] },
            "analogue": "Middle Chinese: the voicing contrast split every tone into a higher yin and a lower yang register, and the voiced series then devoiced — leaving the tone split as its only trace. Exactly the change this family’s proto-language was reconstructed to make possible",
            "note": "Must be followed by devoicing for the tone to become contrastive. generate.js pairs them.",
        })) }),
    },
    Template {
        id: "tonogenesis-accent", category: "prosodic", weight: 0.15,
        dynamic_weight: Some(|_, _, ctx| 0.1 + jsmath::pow(1.0 - monosyllabicity(ctx), 2.0)),
        applies: |inv, _, _| !inv.vowels.iter().any(|v| tone_t(vf(v))),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "a stressed vowel before a final syllable keeps a distinct pitch as that syllable goes (accent 2)",
            "a": { "type": "V", "stress": "stressed", "tone": null },
            "b": { "delta": { "tone": 5 } },
            "env": { "after": [c(), { "type": "V", "stress": "unstressed" }, { "boundary": "#" }] },
            "analogue": "Swedish and Norwegian accent 2 on the old disyllables (anden \"the duck\" against anden \"the spirit\"); the Franconian tone accents; the Serbo-Croatian neo-acute after the weak yers fell",
            "note": "Contrastive only once the final vowel goes: generate.js pairs it with apocope.",
        }))),
    },
    Template {
        id: "tonogenesis-voiceless-high", category: "prosodic", weight: 0.0, dynamic_weight: None,
        applies: |inv, _, _| has_voicing_contrast(inv),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "voiceless onsets raise the following vowel’s pitch",
            "a": { "type": "V", "tone": null },
            "b": { "delta": { "tone": 4 } },
            "env": { "before": [{ "type": "C", "voice": false, "manner": ["stop", "affricate", "fricative"] }] },
            "analogue": "Middle Chinese: the yin (upper) register, after voiceless initials, against the yang (lower) register after voiced ones",
        }))),
    },
    Template {
        id: "devoicing-after-tonogenesis", category: "prosodic", weight: 0.0, dynamic_weight: None,
        applies: |inv, _, _| has_voicing_contrast(inv),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "the voiced series devoices, leaving the tone split behind",
            "a": { "type": "C", "voice": true, "manner": ["stop", "affricate", "fricative"], "place": { "not": "glottal" }, "lateral": false },
            "b": { "delta": { "voice": false, "aspirated": false } },
            "env": {},
            "analogue": "Middle Chinese > Mandarin: *b *d *ɡ *dz *z *ʑ merge into p t k ts s ɕ, and the tone categories are all that distinguishes the old contrast",
        }))),
    },
    Template {
        id: "aspiration-split", category: "prosodic", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| !consonants_where(inv, |c| !c.voice && c.manner == "stop" && !c.aspirated && c.place != "glottal").is_empty(),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "voiceless stops aspirate word-initially",
            "a": { "type": "C", "manner": "stop", "voice": false, "aspirated": false, "place": { "not": "glottal" } },
            "b": { "delta": { "aspirated": true } },
            "env": { "before": word_start() },
            "analogue": "English /p t k/ are aspirated initially but not after /s/ — which is why \"spin\" sounds closer to \"bin\" than to \"pin\"",
        }))),
    },
    // ── REMOVERS ──
    Template {
        id: "tone-loss", category: "prosodic", weight: 2.0,
        dynamic_weight: Some(|_, _, ctx| 0.15 + 1.0 * jsmath::pow(1.0 - monosyllabicity(ctx), 2.0)),
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).tone.map_or(false, |t| t != 0.0)),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "tone is lost",
            "a": { "type": "V" }, "b": { "delta": { "tone": null } },
            "env": {},
            "analogue": "Swahili lost the two tones of Proto-Bantu; Seoul Korean lost the pitch accent of Middle Korean, which Gyeongsang dialects keep",
        }))),
    },
    Template {
        id: "deaspiration", category: "fortition", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| inv.consonants.iter().any(|c| cf(c).aspirated),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "aspirated stops lose their aspiration",
            "a": { "type": "C", "aspirated": true }, "b": { "delta": { "aspirated": false } },
            "env": {},
            "analogue": "Proto-Indo-European *bʰ *dʰ *ɡʰ merged with *b *d *ɡ in Balto-Slavic, Iranian and Celtic; Sinhala lost the Indo-Aryan aspirates",
        }))),
    },
    Template {
        id: "deglottalisation", category: "lenition", weight: 2.5, dynamic_weight: None,
        applies: |inv, _, _| inv.consonants.iter().any(|c| cf(c).glottalised),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "the ejectives and implosives become plain stops",
            "a": { "type": "C", "glottalised": true }, "b": { "delta": { "glottalised": false } },
            "env": {},
            "analogue": "Proto-Tai *ʔb *ʔd became plain b d in Thai and Lao; the Proto-Semitic emphatics, ejective in Amharic, merged with t and k in Modern Hebrew",
        }))),
    },
    Template {
        id: "deaffrication", category: "lenition", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| inv.consonants.iter().any(|c| cf(c).manner == "affricate"),
        build: |inv, rng, _, _| {
            let Some(t) = pick_ph(rng, &consonants_where(inv, |c| c.manner == "affricate")) else { return Ok(None) };
            let out = apply_delta(&t, Some(&json!({ "manner": "fricative" })));
            if out.ipa == t.ipa { return Ok(None); }
            Ok(Some(json!({
                "label": format!("{} > {}", t.ipa, out.ipa),
                "a": { "is": t.ipa }, "b": { "delta": { "manner": "fricative" } },
                "env": {},
                "analogue": "Old French /t͡ʃ/ and /t͡s/ became /ʃ/ and /s/: English borrowed \"chief\" before the change and \"chef\" after it",
            })))
        },
    },
    Template {
        id: "h-loss", category: "deletion", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| has(inv, "h"),
        build: |_, _, _, _| Ok(Some(json!({
            "label": "h is lost",
            "a": { "is": "h" }, "b": { "empty": true },
            "env": {},
            "analogue": "Latin H was silent by Vulgar Latin and left no trace in any Romance language; Ionic Greek lost its /h/ (psilosis)",
        }))),
    },
    Template {
        id: "schwa-colouring", category: "vowel", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).height == 3.0 && vf(v).back == 2.0 && !vf(v).round),
        build: |inv, rng, _, _| {
            let targets: Vec<&str> = ["a", "e", "i"].into_iter().filter(|x| has(inv, x)).collect();
            if targets.is_empty() { return Ok(None); }
            let out = *rng.pick(&targets).unwrap();
            Ok(Some(json!({
                "label": format!("ə > {}", out),
                "a": { "type": "V", "height": 3, "back": 2, "round": false }, "b": { "set": out },
                "env": {},
                "analogue": "The Proto-Indo-European \"schwa\" of the laryngeals became /a/ in Greek and Latin and /i/ in Indo-Iranian: *ph₂tḗr > Latin \"pater\", Sanskrit \"pitā́\"",
            })))
        },
    },
    Template {
        id: "unrounding", category: "vowel", weight: 3.0, dynamic_weight: None,
        applies: |inv, _, _| inv.vowels.iter().any(|v| vf(v).round && vf(v).back == 1.0),
        build: |inv, rng, _, _| {
            let Some(t) = pick_ph(rng, &vowels_where(inv, |v| v.round && v.back == 1.0)) else { return Ok(None) };
            Ok(Some(json!({
                "label": format!("{} unrounds", t.ipa),
                "a": { "is": t.ipa }, "b": { "delta": { "round": false } },
                "env": {},
                "analogue": "Greek upsilon /y/ unrounded to /i/ by the tenth century; Old English \"fȳr\" /yː/ became Middle English \"fire\" /iː/",
            })))
        },
    },
];

fn uvularisable(c: &ConsF) -> bool {
    c.place == "velar" && !c.labialised && ((is(&c.manner, &["stop", "fricative"]) && !c.voice) || (c.manner == "stop" && c.voice))
}

/// Templates that can legally apply to this language right now (weight above 0).
pub fn applicable(inv: &Inventory, pt: Pt, ctx: &CatCtx) -> Vec<&'static Template> {
    CATALOGUE.iter().filter(|t| t.weight > 0.0 && (t.applies)(inv, pt, ctx)).collect()
}

/// `byId(id)`.
pub fn by_id(id: &str) -> Option<&'static Template> { CATALOGUE.iter().find(|t| t.id == id) }

/// Pairs of templates that must run together and in order.
pub static PAIRED: &[(&str, &[&str])] = &[
    ("tonogenesis-voicing", &["tonogenesis-voiceless-high", "devoicing-after-tonogenesis"]),
    ("tonogenesis-accent", &["apocope"]),
    ("vowel-nasalisation", &["nasal-coda-loss"]),
    ("umlaut", &["apocope"]),
    ("uvularisation", &["uvular-spirantisation"]),
];
/// `PAIRED[id]`.
pub fn paired(id: &str) -> Option<&'static [&'static str]> { PAIRED.iter().find(|(k, _)| *k == id).map(|(_, v)| *v) }

/// Which way a change usually moves the number of consonants.
pub static CONSONANT_EFFECT: &[(&str, f64)] = &[
    ("final-devoicing", 1.0), ("aspiration-split", 1.0), ("postnasal-hardening", 1.0), ("final-lenition", 1.0),
    ("intervocalic-voicing", 1.0), ("flapping", 1.0), ("palatalisation", 1.0), ("initial-fortition", 1.0),
    ("nasal-place-assimilation", 1.0), ("intervocalic-spirantisation", 1.0),
    ("labialisation", 1.0), ("secondary-palatalisation", 1.0), ("glottalisation", 1.0), ("retroflexion", 1.0), ("uvularisation", 1.0),
    ("deaffrication", -1.0), ("debuccalisation", -1.0), ("consonant-merger", -1.0), ("h-loss", -1.0), ("deaspiration", -1.0), ("deglottalisation", -1.0),
    ("voicing-merger", -1.0), ("place-merger", -1.0),
    ("fricative-devoicing", -1.0), ("liquid-merger", -1.0), ("velar-nasal-merger", -1.0), ("lateral-fricativisation", 1.0),
    ("glide-coalescence", 1.0), ("uvular-spirantisation", 1.0),
    ("tonogenesis-voicing", -1.0),
];
/// `CONSONANT_EFFECT[id]`.
pub fn consonant_effect(id: &str) -> Option<f64> { CONSONANT_EFFECT.iter().find(|(k, _)| *k == id).map(|(_, v)| *v) }

/// A `PAIR_CHANCE` entry: a number, or a function of the language.
#[derive(Clone, Copy)]
pub enum PairChance { Num(f64), Fn(WeightFn) }

pub static PAIR_CHANCE: &[(&str, PairChance)] = &[
    ("uvular-spirantisation", PairChance::Num(0.7)),
    ("tonogenesis-voiceless-high", PairChance::Fn(|_, _, ctx| if ctx.morphology == Some("isolating") { 0.35 } else { 0.15 })),
];
/// `PAIR_CHANCE[id]`.
pub fn pair_chance(id: &str) -> Option<PairChance> { PAIR_CHANCE.iter().find(|(k, _)| *k == id).map(|(_, v)| *v) }
