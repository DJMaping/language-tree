//! Place-name layers and ghost names (DJ's map ideas 19 and "place-name
//! layers", approved 21 Dec 2026). For every canon city: where its 1765 name
//! came from, and every people it passed through on the way.
//!
//! Earth: place names are the stickiest part of a language. A newcomer people
//! often takes over the old name in its own sounds rather than coin one, so a
//! country's map is layered: English has Celtic river and hill names (Thames,
//! Avon, Dover; Coates & Breeze 2000, Celtic Voices, English Places), Latin
//! town names (-chester from castra), Norse ones in the Danelaw (-by, -thorpe;
//! Fellows-Jensen 1972), and Old European river names older than any of them
//! (Krahe 1964). A name whose language died with no living descendant is a
//! ghost: the only trace of that language on the land (Mississippi and
//! Connecticut from Algonquian languages; Basque-like names in Aquitaine).
//!
//! Each city's name history is data/sim/city-names.json (made by
//! scripts/build-city-names.mjs from the steered run); its lost-language
//! donors are the `placeNames.left` lists of data/sim/lost/sim-*.json
//! (sim/src/lost.rs). The 1765 name's root is its last `coined` or `renamed`
//! entry; every entry after it is a layer (`worn` = sound change in the same
//! language, `borrowed` = a new people took it over). The root is:
//!
//! - `own`: coined in the language spoken there in 1765 or one of its
//!   ancestors on the chart (English "Oxford");
//! - `ghost`: coined in, or carried through, a lost language with no living
//!   descendant (data/sim/lost, `placeNames.left`);
//! - `older`: taken over from another chart language's people, a substrate
//!   name ("London", Celtic under English);
//! - `none`: no name history for the city.
//!
//!   andah-sim placelayers     writes data/sim/place-layers.json (seconds; reads JSON only)
//!
//! Changes no language and no name.

use crate::grid::{out_dir, root};
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

/// Every chart language with its ancestors, self included (primary parents only: a creole's
/// second parent gave words, not the line).
fn lineages(doc: &Value) -> HashMap<String, HashSet<String>> {
    let parent: HashMap<String, String> = doc["languages"].as_array().into_iter().flatten()
        .filter_map(|l| Some((l["id"].as_str()?.to_string(), l["parentId"].as_str()?.to_string()))).collect();
    let mut out = HashMap::new();
    for l in doc["languages"].as_array().into_iter().flatten() {
        let Some(id) = l["id"].as_str() else { continue };
        let mut set = HashSet::from([id.to_string()]);
        let mut cur = id.to_string();
        while let Some(p) = parent.get(&cur) {
            if !set.insert(p.clone()) { break; }
            cur = p.clone();
        }
        out.insert(id.to_string(), set);
    }
    out
}

/// Which class a name's root falls in, from the chain of entries since the root.
pub fn classify(chain: &[Value], lineage: Option<&HashSet<String>>, ghost_at: &dyn Fn(i64) -> Option<usize>) -> (&'static str, Option<usize>) {
    let Some(first) = chain.first() else { return ("none", None) };
    // a lost language among the layers: the oldest one is the ghost
    if let Some(g) = chain.iter().filter_map(|e| ghost_at(e["century"].as_i64()?)).next() { return ("ghost", Some(g)); }
    let origin = first["language"].as_str().unwrap_or("");
    if lineage.map(|l| l.contains(origin)).unwrap_or(false) { ("own", None) } else { ("older", None) }
}

pub fn all() -> Result<()> {
    let r = root();
    let read = |p: std::path::PathBuf| -> Result<Value> {
        Ok(serde_json::from_str(&std::fs::read_to_string(&p).with_context(|| format!("reading {}", p.display()))?)?)
    };
    let doc = read(r.join("data/languages.json"))?;
    let names = read(r.join("data/sim/city-names.json"))?;
    let canon = read(r.join("data/canon/cities.json"))?;
    let lin = lineages(&doc);
    let lang_name: HashMap<&str, &str> = doc["languages"].as_array().into_iter().flatten()
        .filter_map(|l| Some((l["id"].as_str()?, l["name"].as_str()?))).collect();

    // lost languages' surviving names: (city, century) -> lost language
    let mut lost: Vec<Value> = vec![];
    let mut ghost: HashMap<(String, i64), usize> = HashMap::new();
    let dir = r.join("data/sim/lost");
    let mut files: Vec<_> = std::fs::read_dir(&dir).with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.file_name().and_then(|n| n.to_str()).map(|n| n.starts_with("sim-") && n.ends_with(".json")).unwrap_or(false)).collect();
    files.sort();
    for p in files {
        let l = read(p)?;
        let left = l["placeNames"]["left"].as_array().cloned().unwrap_or_default();
        if left.is_empty() { continue; }
        let k = lost.len();
        for e in &left {
            if let (Some(c), Some(y)) = (e["city"].as_str(), e["century"].as_i64()) { ghost.insert((c.to_string(), y), k); }
        }
        lost.push(json!({ "id": l["id"], "name": l["name"], "family": l["family"], "born": l["born"], "died": l["died"] }));
    }

    let cities = names["cities"].as_array().context("city-names.json has no cities")?;
    let canon_c = canon["cities"].as_array().context("cities.json has no cities")?;
    let mut out = vec![];
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for (i, c) in cities.iter().enumerate() {
        let cname = c["name"].as_str().unwrap_or("");
        let pos = canon_c.get(i).filter(|k| k["name"] == c["name"]).context("city-names.json and cities.json out of step")?;
        let hist = c["names"].as_array().cloned().unwrap_or_default();
        let start = hist.iter().rposition(|e| matches!(e["how"].as_str(), Some("coined" | "renamed"))).unwrap_or(0);
        let chain = &hist[start.min(hist.len())..];
        let now_lang = hist.last().and_then(|e| e["language"].as_str()).unwrap_or("");
        let g = |y: i64| ghost.get(&(cname.to_string(), y)).copied();
        let (class, ghost_k) = classify(chain, lin.get(now_lang), &g);
        *counts.entry(class).or_default() += 1;
        // the layers: one per language the name passed through since its root
        let mut layers: Vec<Value> = vec![];
        for e in chain {
            let lang = e["language"].as_str().unwrap_or("");
            let how = e["how"].as_str().unwrap_or("");
            if how == "worn" && layers.last().map(|l| l["language"] == lang).unwrap_or(false) { continue; }
            layers.push(json!({
                "century": e["century"], "language": lang, "languageName": lang_name.get(lang).copied().unwrap_or(lang),
                "how": how, "name": e["name"], "ipa": e["ipa"], "meaning": e["meaning"],
                "ghost": e["century"].as_i64().and_then(&g),
            }));
        }
        let earlier = hist[..start.min(hist.len())].iter().filter(|e| matches!(e["how"].as_str(), Some("coined" | "renamed"))).count();
        out.push(json!({
            "city": cname, "nation": c["nation"], "lat": pos["lat"], "lon": pos["lon"], "pop": c["pop"], "capital": c["capital"],
            "class": class, "ghost": ghost_k, "now": hist.last().map(|e| json!({ "name": e["name"], "ipa": e["ipa"], "language": now_lang })),
            "rootCentury": chain.first().map(|e| e["century"].clone()), "layers": layers, "earlierNames": earlier,
        }));
    }
    let path = out_dir().join("place-layers.json");
    std::fs::write(&path, serde_json::to_string(&json!({
        "_readme": "Place-name layers (sim/src/placelayers.rs): each canon city's 1765 name, where it came from (class: own = coined in the 1765 language or an ancestor; ghost = coined in or carried through a lost language with no living descendant, `ghost` indexes `lost`; older = taken over from another chart language's people; none = no history), and the layers it passed through since its root (one per language; how: coined, renamed, borrowed, worn). earlierNames: names the place had before its root and lost. From data/sim/city-names.json and data/sim/lost. Made by `andah-sim placelayers`; changes no language.",
        "counts": counts, "lost": lost, "cities": out,
    }))?)?;
    eprintln!("place layers: {} cities {:?}", out.len(), counts);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_lost_layer_makes_a_ghost_and_an_ancestor_makes_own() {
        let chain = vec![json!({ "century": -500, "language": "old-x", "how": "coined" }), json!({ "century": 100, "language": "x", "how": "worn" })];
        let lin: HashSet<String> = ["x".to_string(), "old-x".to_string()].into();
        assert_eq!(classify(&chain, Some(&lin), &|_| None).0, "own");
        assert_eq!(classify(&chain, Some(&lin), &|y| (y == -500).then_some(3)), ("ghost", Some(3)));
        let other: HashSet<String> = ["y".to_string()].into();
        assert_eq!(classify(&chain, Some(&other), &|_| None).0, "older");
        assert_eq!(classify(&[], None, &|_| None).0, "none");
    }
}
