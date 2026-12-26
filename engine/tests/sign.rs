//! The sign engine's own checks: the inventories, Battison's conditions and Frishberg's erosion. The checks on the
//! built languages (data/sim/signs) stay in scripts/test-signs.js.
use andah_engine::rng::derive;
use andah_engine::sign::{change, concepts, data, lexicon, params};
use serde_json::{json, Value};

#[test]
fn inventories() {
    let mut unmarked = params::unmarked();
    unmarked.sort();
    assert_eq!(unmarked, ["1", "5", "A", "B", "C", "O", "S"]);
    let shapes = data()["HANDSHAPES"].as_object().unwrap();
    for (id, h) in shapes {
        assert_eq!(h["fingers"].as_str().map(str::len).or(h["fingers"].as_array().map(Vec::len)), Some(4), "{id}");
        assert!("oasc".contains(h["thumb"].as_str().unwrap()), "{id}");
        assert!(unmarked.contains(&params::nearest_unmarked(id).as_str()), "{id} simplifies to the unmarked");
    }
    let all = concepts::concepts();
    assert_eq!(all.len(), 40);
    for c in all {
        let images = c["images"].as_array().unwrap();
        assert!(images.len() >= 3);
        for image in images {
            let p = params::parse_spec(image[2].as_str().unwrap());
            for form in [Some(&p.form), p.then.as_ref()].into_iter().flatten() {
                for (key, table) in [("hs", "HANDSHAPES"), ("loc", "LOCATIONS"), ("mov", "MOVEMENTS")] {
                    let named = p.alt.get(key).cloned().unwrap_or_else(|| vec![form[key].as_str().unwrap().to_string()]);
                    for n in named { assert!(data()[table].get(&n).is_some(), "{} names {key} {n}", c["key"]); }
                }
            }
        }
    }
}

#[test]
fn battison_and_notation() {
    let mut form = json!({"hs": "B", "two": "base", "ndhs": "Y", "mov": "hold"});
    assert!(!params::battison_faults(&form).is_empty());
    params::repair_battison(&mut form);
    assert!(params::battison_faults(&form).is_empty());
    let f = params::parse_spec("hs=C pr=i fg=u loc=Mo mov=bend").form;
    assert!(params::ham(&f).contains("hs:C"));
    let f = params::parse_spec("hs=C loc=Mo mov=bend").form;
    assert_eq!(params::stokoe(&f), "MoCn");
    assert!(params::describe(&f).starts_with("C hand"));
}

/// Frishberg 1975: handshapes unmark, places move to the face, movements shrink, pictures fade, compounds fuse.
#[test]
fn erosion() {
    let coin = |key: &str, label: &str, image: f64| lexicon::coin_sign(key, &mut derive(&["t", label]), 1500.0, "x", Some(image), None, None);
    let mut hot = change::default_dials().clone();
    hot.insert("erosion".into(), json!(1));
    let hot = Value::Object(hot);
    let mut worn = coin("see", "a", 0.0);
    let before = lexicon::iconicity(&worn);
    for (k, v) in [("hs", json!("Vb")), ("loc", json!("UA")), ("size", json!("l")), ("two", json!("sym")), ("mov", json!("out")), ("rep", json!(3)), ("con", json!("tap"))] {
        worn["form"][k] = v;
    }
    for g in 0..12 {
        change::erode_sign(&mut worn, 1500.0 + g as f64 * 25.0, &mut derive(&["t", "g", &g.to_string()]), &hot, 1.0, 1.0);
    }
    let form = &worn["form"];
    assert!(params::unmarked().contains(&form["hs"].as_str().unwrap()));
    assert!(["N", "Sh", "Nk", "Ch"].contains(&form["loc"].as_str().unwrap()));
    assert!(form["size"] != "l" && form["rep"].as_f64().unwrap() < 3.0);
    assert!(lexicon::iconicity(&worn) < before);

    let mut compound = coin("mother", "m", 2.0);
    assert!(!compound["form"]["then"].is_null());
    for g in 0..20 {
        if compound["form"]["then"].is_null() { break; }
        change::erode_sign(&mut compound, 1500.0 + g as f64 * 25.0, &mut derive(&["t", "c", &g.to_string()]), &hot, 1.0, 1.0);
    }
    assert!(compound["form"]["then"].is_null());
}
