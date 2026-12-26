//! js/engine/lexicon/compounds.js: wider words built as compounds of the proto's own, and the tens built of its
//! numbers (by tens or by twenties).
use super::roots::class_of;
use crate::features::word_to_ipa;
use crate::phonology::phonotactics::{repair_hiatus, syllabify, PtView, Syll};
use crate::rng::Rng;
use crate::types::{Entry, Ph};
use crate::fx::{IndexMap, IndexSet};
use serde_json::{json, Value};

pub const WIDER_COMPOUNDS: &[(&str, [&str; 2])] = &[
    ("kitchen", ["fire", "house"]),
    ("granary", ["grain", "house"]),
    ("storehouse", ["thing", "house"]),
    ("stable", ["horse", "house"]),
    ("barn", ["hay", "house"]),
    ("inn", ["guest", "house"]),
    ("workshop", ["work", "house"]),
    ("waterskin", ["water", "skin"]),
    ("snowshoe", ["snow", "shoe"]),
    ("rainbow", ["rain", "bow"]),
    ("sunshine", ["sun", "light"]),
    ("eyebrow", ["eye", "hair"]),
    ("eyelash", ["eye", "hair"]),
    ("eyelid", ["eye", "skin"]),
    ("nostril", ["nose", "hole"]),
    ("armpit", ["arm", "hole"]),
    ("knuckle", ["finger", "bone"]),
    ("sole (of foot)", ["foot", "bottom"]),
    ("firewood", ["fire", "stick"]),
    ("seaweed", ["sea", "grass"]),
    ("driftwood", ["sea", "stick"]),
    ("flood season", ["flood", "time"]),
    ("dry season", ["dry", "time"]),
    ("rainy season", ["rain", "time"]),
    ("midnight sun", ["night", "sun"]),
    ("sea ice", ["sea", "ice"]),
    ("ice field", ["ice", "field"]),
    ("salt flat", ["salt", "field"]),
    ("sun shelter", ["sun", "house"]),
    ("high tide", ["high", "sea"]),
    ("low tide", ["low", "sea"]),
    ("crossroads", ["road", "road"]),
    ("grandchild", ["child", "child"]),
    ("stepmother", ["other", "mother"]),
    ("stepfather", ["other", "father"]),
    ("firstborn", ["first", "child"]),
    ("gunpowder", ["fire", "dust"]),
    ("horseman", ["horse", "man (male)"]),
    ("warehouse", ["goods", "house"]),
    ("shop", ["sell", "house"]),
    ("snowdrift", ["snow", "hill"]),
    ("meltwater", ["snow", "water"]),
    ("icicle", ["ice", "tooth"]),
    ("stilt house", ["stick", "house"]),
    ("leaf roof", ["leaf", "roof"]),
    ("fishing net", ["fish", "net"]),
    ("sea wind", ["sea", "wind"]),
    ("winter dark", ["winter", "night"]),
    ("first frost", ["first", "ice"]),
    ("thin ice", ["thin", "ice"]),
    ("frozen ground", ["ice", "earth"]),
    ("snow house", ["snow", "house"]),
    ("fur cloak", ["fur", "cloth"]),
    ("swamp forest", ["swamp", "forest"]),
    ("flash flood", ["fast", "water"]),
    ("dry riverbed", ["dry", "river"]),
    ("stony desert", ["stone", "sand"]),
    ("sandstorm", ["sand", "wind"]),
    ("mudslide", ["mud", "river"]),
    ("heirloom", ["old", "thing"]),
    ("dried meat", ["dry", "meat"]),
    ("breakfast", ["morning", "food"]),
    ("supper", ["night", "food"]),
    ("birthday", ["birth", "day"]),
    ("tide pool", ["sea", "pool"]),
    ("mother-in-law", ["wife", "mother"]),
    ("waterfall", ["water", "cliff"]),
    ("daybreak", ["day", "break"]),
    ("homeland", ["home", "land"]),
    ("lighthouse", ["light", "house"]),
    ("beehive", ["bee", "house"]),
    ("anthill", ["ant", "hill"]),
    ("weekday", ["week", "day"]),
    ("footprint", ["foot", "mark"]),
    ("eyeball", ["eye", "egg"]),
    ("palm (of hand)", ["hand", "belly"]),
    ("calf (leg)", ["leg", "belly"]),
    ("spine", ["back", "bone"]),
    ("work (v)", ["work", "do"]),
    ("sin (v)", ["sin", "do"]),
    ("sacrifice (v)", ["sacrifice", "give"]),
    ("rain (v)", ["rain", "fall"]),
    ("snow (v)", ["snow", "fall"]),
    ("hail (v)", ["hail", "fall"]),
    ("sweat (v)", ["sweat", "flow"]),
    ("smoke (v)", ["smoke", "go"]),
    ("hymn", ["god", "song"]),
    ("sermon", ["god", "word"]),
    ("angel", ["sky", "messenger"]),
    ("holy day", ["holy", "day"]),
    ("incense", ["god", "smoke"]),
    ("wood", ["tree", "flesh"]),
    ("light blue", ["sky", "blue"]),
];

/// `WIDER_COMPOUNDS[gloss]` (own keys only).
pub fn wider_compound(gloss: &str) -> Option<[&'static str; 2]> { WIDER_COMPOUNDS.iter().find(|(g, _)| *g == gloss).map(|(_, r)| *r) }

fn share_of(kind: &str) -> f64 {
    match kind { "isolating" => 0.75, "polysynthetic" => 0.6, "agglutinative" => 0.55, "fusional" => 0.35, _ => 0.45 }
}

/// The first two syllables of a form, as `syl.slice(0, 2).flatMap(onset, nucleus, coda)` (no appendix).
pub(crate) fn first_syllables(sylls: &[Syll], n: usize) -> Vec<Ph> {
    sylls.iter().take(n).flat_map(|x| x.onset.iter().chain(x.nucleus.iter()).chain(x.coda.iter()).cloned()).collect()
}

/// A form's leading part in a compound: at most two syllables.
pub(crate) fn clip2(form: &[Ph], pt: &PtView) -> Vec<Ph> {
    let syl = syllabify(form, pt);
    if syl.len() > 2 { first_syllables(&syl, 2) } else { form.to_vec() }
}

/// Last-wins `new Map(roots.map((r) => [r.gloss, r]))`, as indices.
fn by_gloss(roots: &[Entry]) -> IndexMap<&str, usize> {
    let mut m = IndexMap::default();
    for (i, r) in roots.iter().enumerate() { m.insert(r.gloss.as_str(), i); }
    m
}

fn rebuilt(r: &Entry, form: Vec<Ph>, pt: &PtView, compound_of: Value) -> Entry {
    let mut e = r.clone();
    e.ipa = word_to_ipa(&form);
    e.class = Some(class_of(&form, &r.pos));
    e.syllables = Some(syllabify(&form, pt).len() as f64);
    e.form = form;
    e.rest.insert("compoundOf".into(), compound_of);
    e
}

/// `compoundWider(roots, type, pt, streamFor)`.
pub fn compound_wider(roots: &[Entry], kind: &str, pt: &PtView, stream_for: &dyn Fn(&str) -> Rng) -> Vec<Entry> {
    let by = by_gloss(roots);
    let share = share_of(kind);
    let mut built: IndexSet<String> = IndexSet::default();
    roots.iter().enumerate().map(|(i, r)| {
        let recipe = if crate::types::truthy(r.get("wider")) { wider_compound(&r.gloss) } else { None };
        let Some(recipe) = recipe else { return r.clone() };
        let (Some(&ai), Some(&bi)) = (by.get(recipe[0]), by.get(recipe[1])) else { return r.clone() };
        let (a, b) = (&roots[ai], &roots[bi]);
        if ai == i || bi == i || built.contains(&format!("{}+{}", a.gloss, b.gloss)) || !stream_for(&r.gloss).bool(share) { return r.clone(); }
        built.insert(format!("{}+{}", a.gloss, b.gloss));
        let mut joined = clip2(&a.form, pt);
        joined.extend(b.form.iter().cloned());
        let form = repair_hiatus(&joined, Some(pt));
        rebuilt(r, form, pt, json!({"head": b.id, "headGloss": b.gloss, "modifier": a.id, "modifierGloss": a.gloss, "year": null}))
    }).collect()
}

fn tens_of(gloss: &str) -> Option<usize> {
    match gloss { "twenty" => Some(2), "thirty" => Some(3), "forty" => Some(4), "fifty" => Some(5), "sixty" => Some(6), "seventy" => Some(7), "eighty" => Some(8), "ninety" => Some(9), _ => None }
}
const DIGIT: [&str; 10] = ["", "", "two", "three", "four", "five", "six", "seven", "eight", "nine"];

/// `composeTens(roots, pt, baseKey)`: `(vigesimal, roots)`. `base_key` is the family's key as `String(baseKey)`.
pub fn compose_tens(roots: &[Entry], pt: &PtView, base_key: &str) -> (bool, Vec<Entry>) {
    let by = by_gloss(roots);
    // (family_base draws exactly this, and honours a hand-set base: numbase.rs)
    let vigesimal = matches!(crate::lexicon::numbase::family_base(base_key), "hybrid" | "pure");
    let join = |parts: &[usize]| -> Vec<Ph> {
        let mut out: Vec<Ph> = vec![];
        for (i, &p) in parts.iter().enumerate() {
            if i == parts.len() - 1 { out.extend(roots[p].form.iter().cloned()); } else { out.extend(clip2(&roots[p].form, pt)); }
        }
        repair_hiatus(&out, Some(pt))
    };
    let get = |g: &str| by.get(g).copied();
    let out = roots.iter().enumerate().map(|(i, r)| {
        let n = if crate::types::truthy(r.get("wider")) { tens_of(&r.gloss) } else { None };
        let Some(n) = n else { return r.clone() };
        let ten = get("ten");
        let parts: Vec<Option<usize>>;
        if vigesimal {
            let twenty = get("twenty");
            if n == 2 { return r.clone(); }
            let (k, odd) = (n / 2, n % 2);
            parts = if k == 1 { vec![twenty, ten] } else if odd == 1 { vec![get(DIGIT[k]), twenty, ten] } else { vec![get(DIGIT[k]), twenty] };
        } else {
            parts = vec![get(DIGIT[n]), ten];
        }
        if parts.iter().any(|p| p.map_or(true, |p| p == i)) { return r.clone(); }
        let parts: Vec<usize> = parts.into_iter().map(|p| p.unwrap()).collect();
        let form = join(&parts);
        let label = parts.iter().map(|&p| roots[p].gloss.as_str()).collect::<Vec<_>>().join(" ");
        let last = &roots[*parts.last().unwrap()];
        let modifier_gloss = parts[..parts.len() - 1].iter().map(|&p| roots[p].gloss.as_str()).collect::<Vec<_>>().join(" ");
        rebuilt(r, form, pt, json!({"head": last.id, "headGloss": last.gloss, "modifier": roots[parts[0]].id, "modifierGloss": modifier_gloss, "year": null, "numeral": label}))
    }).collect();
    (vigesimal, out)
}
