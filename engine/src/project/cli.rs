//! `andah-engine derive <id> [--year Y] [--keys a,b] [--root DIR]`: a language's state from the world, as
//! scripts/world.js gives it (`projectInWorld(id).stateOf(id)`, or `stateInWorld(id, Y)`; Lastnu as built),
//! printed as JSON on stdout (only the keys asked for, with `--keys`). `--first a,b`: derive these in the same world
//! before it (each timed under ANDAH_PROFILE), to see what a world already holding them still has to do.
use super::world::World;
use crate::js::stringify;
use serde_json::Value;
use std::path::PathBuf;

pub fn derive(args: &[String]) -> bool {
    let id = args[0].clone();
    let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let root = opt("--root").map(PathBuf::from).unwrap_or_else(|| std::env::current_dir().unwrap());
    let mut lap = super::evolve::Lap::new();
    let world = World::load(&root);
    lap.at("world: load");
    for other in opt("--first").unwrap_or_default().split(',').filter(|x| !x.is_empty()) {
        let _ = match opt("--year").map(|y| y.parse::<f64>().unwrap_or(f64::NAN)) { Some(y) => world.state_in_world(other, y), None => world.end_state(other) };
        lap.at(Box::leak(format!("first: {}", other).into_boxed_str()));
    }
    let res = match opt("--year").map(|y| y.parse::<f64>().unwrap_or(f64::NAN)) {
        Some(y) => world.state_in_world(&id, y),
        None => world.end_state(&id),
    };
    lap.at("derive (all)");
    world.save_stores();
    let res = res.map(|o| o.map(|st| { let v = st.to_value(); lap.at("state to JSON"); v }));
    if std::env::var("ANDAH_PROFILE").is_ok_and(|v| !v.is_empty()) { super::evolve::print_profile(); }
    match res {
        Ok(Some(v)) => {
            let v = match opt("--keys") {
                Some(keys) => {
                    let want: Vec<&str> = keys.split(',').collect();
                    Value::Object(v.as_object().unwrap().iter().filter(|(k, _)| want.contains(&k.as_str())).map(|(k, x)| (k.clone(), x.clone())).collect())
                }
                None => v,
            };
            println!("{}", stringify(&v));
            true
        }
        Ok(None) => { eprintln!("no language {:?} in any family of {}", id, root.display()); false }
        Err(e) => { eprintln!("{} threw: {}", id, e); false }
    }
}
