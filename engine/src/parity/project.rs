//! Parity for project.js (scripts/engine-parity/export-project.mjs): every language of each family derived as the
//! export derived it, in the same order and in one world, and compared by hash and length (key by key); `--full`
//! (or a dump file from `--dump`) shows the first differing path.
use crate::js::stringify;
use crate::project::state::{hash16, PState};
use crate::project::world::World;
use crate::project::{Project, EDGE_LOG, RECORD_EDGES};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

fn summary(st: &PState) -> Value {
    let (whole, parts) = st.texts();
    let (h, n) = hash16(&whole);
    let mut keys = serde_json::Map::new();
    for (k, t) in parts { let (h, n) = hash16(&t); keys.insert(k, json!(format!("{}.{}", h, n))); }
    json!({"h": h, "n": n, "keys": keys})
}

/// Run an export; true when every case matches. `full`: on a differing state, compare whole values (from the dump
/// file when the export wrote one) and print the first differing path.
pub fn run_file(file: &str, all: bool, full: bool) -> bool {
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{}: {}", file, e));
    let doc: Value = serde_json::from_str(&text).expect("export is JSON");
    let mode = doc["mode"].as_str().unwrap_or("full").to_string();
    let cases = doc["cases"].as_array().expect("cases").clone();
    let root = std::env::current_dir().unwrap();
    let dump_dir = Path::new(file).parent().unwrap_or(Path::new(".")).join("project-dump");
    let world = World::load(&root);
    RECORD_EDGES.with(|r| r.set(true));
    let mut donor_projects: HashMap<String, Rc<Project>> = HashMap::new();
    let project_for = |fam: &str, donor_projects: &mut HashMap<String, Rc<Project>>| -> Rc<Project> {
        let rid = world.root_of_key(fam).expect("family");
        if mode == "donor" {
            donor_projects.entry(fam.to_string()).or_insert_with(|| Rc::new(world.make_project(fam, &rid, None))).clone()
        } else { world.project_in_world(&rid).expect("project") }
    };
    let mut stats: indexmap::IndexMap<String, (usize, usize)> = Default::default();
    let mut fam_stats: indexmap::IndexMap<String, (usize, usize)> = Default::default();
    let (mut bad, mut shown) = (0usize, 0usize);
    let mut pending_edges: Vec<(usize, Value)> = vec![];
    let t0 = std::time::Instant::now();
    let mut last_fam = String::new();
    for (i, c) in cases.iter().enumerate() {
        let f = c["fn"].as_str().unwrap_or("");
        let args = c["args"].as_array().cloned().unwrap_or_default();
        if f == "edge" { pending_edges.push((i, c.clone())); continue; }
        let fam = args[0].as_str().unwrap_or("").to_string();
        if fam != last_fam {
            if !last_fam.is_empty() { println!("  ({}: {:.0} s)", last_fam, t0.elapsed().as_secs_f64()); }
            last_fam = fam.clone();
        }
        let id = args[1].as_str().unwrap_or("").to_string();
        let project = project_for(&fam, &mut donor_projects);
        let mut st_val: Option<Rc<PState>> = None;
        let got: Value = match f {
            "state" => {
                let r = match args.get(2).and_then(|y| y.as_f64()) {
                    None => project.state_of(&id),
                    Some(y) => project.lineage_at_year(&id, y),
                };
                match r { Ok(Some(s)) => { st_val = Some(s.clone()); summary(&s) } Ok(None) => Value::Null, Err(e) => json!({"$throw": e}) }
            }
            "cs" => project.change_set_of(&id).map(|c| (*c).clone()).unwrap_or(Value::Null),
            "targets" => match project.targets(&id) { Ok(Some(t)) => Value::Object((*t).clone()), Ok(None) => Value::Null, Err(e) => json!({"$throw": e}) },
            _ => json!({"$unknown": f}),
        };
        // the edges this case generated, against the ones the export recorded before it
        let log: Vec<Value> = EDGE_LOG.with(|l| l.borrow_mut().drain(..).collect());
        let n = pending_edges.len().max(log.len());
        for k in 0..n {
            let want = pending_edges.get(k).map(|(_, c)| c["out"].clone()).unwrap_or(Value::Null);
            let have = log.get(k).cloned().unwrap_or(Value::Null);
            let e = stats.entry("edge".into()).or_default();
            e.0 += 1;
            let fe = fam_stats.entry(fam.clone()).or_default();
            fe.0 += 1;
            if stringify(&want) != stringify(&have) {
                bad += 1; e.1 += 1; fe.1 += 1;
                if all || shown < 8 {
                    shown += 1;
                    let (p, js, rs) = super::first_diff(&want, &have, "edge").unwrap_or_default();
                    println!("DIFF edge {} {}\n  at {}\n  js:   {}\n  rust: {}", fam, pending_edges.get(k).map(|x| x.1["args"][1].to_string()).unwrap_or_default(), p, js, rs);
                }
            }
        }
        pending_edges.clear();
        let want = &c["out"];
        let e = stats.entry(f.to_string()).or_default();
        e.0 += 1;
        let fe = fam_stats.entry(fam.clone()).or_default();
        fe.0 += 1;
        if stringify(want) != stringify(&got) {
            bad += 1; e.1 += 1; fe.1 += 1;
            if all || shown < 8 {
                shown += 1;
                println!("DIFF {} {}", f, stringify(&Value::Array(args.clone())));
                if f == "state" && want.get("keys").is_some() && got.get("keys").is_some() {
                    let wk = want["keys"].as_object().unwrap();
                    let gk = got["keys"].as_object().unwrap();
                    let wl: Vec<&String> = wk.keys().collect();
                    let gl: Vec<&String> = gk.keys().collect();
                    if wl != gl { println!("  key order\n  js:   {:?}\n  rust: {:?}", wl, gl); }
                    for (k, v) in wk { if gk.get(k) != Some(v) { println!("  key {}: js {} rust {}", k, v, gk.get(k).map(|x| x.to_string()).unwrap_or("(missing)".into())); } }
                    let tag = format!("{}@{}", id, args.get(2).filter(|y| !y.is_null()).map(|y| y.to_string()).unwrap_or("end".into()));
                    let dump = dump_dir.join(format!("{}.json", tag));
                    if full || dump.exists() {
                        if let (Ok(t), Some(s)) = (std::fs::read_to_string(&dump), &st_val) {
                            let js_v: Value = serde_json::from_str(&t).expect("dump");
                            let rs_v = s.to_value();
                            if full { let _ = std::fs::write(dump_dir.join(format!("{}.rust.json", tag)), stringify(&rs_v)); }
                            if let Some((p, a, b)) = super::first_diff(&js_v, &rs_v, "state") { println!("  at {}\n  js:   {}\n  rust: {}", p, a, b); }
                        }
                    }
                } else {
                    let (p, js, rs) = super::first_diff(want, &got, "out").unwrap_or_else(|| ("(text)".into(), stringify(want), stringify(&got)));
                    println!("  at {}\n  js:   {}\n  rust: {}", p, js.chars().take(400).collect::<String>(), rs.chars().take(400).collect::<String>());
                }
            }
        }
    }
    if !last_fam.is_empty() { println!("  ({}: {:.0} s)", last_fam, t0.elapsed().as_secs_f64()); }
    for (f, (n, b)) in &stats { println!("  {:<28} {:>7} cases {:>6} differ", f, n, b); }
    println!("  by family:");
    for (f, (n, b)) in &fam_stats { println!("  {:<28} {:>7} cases {:>6} differ", f, n, b); }
    println!("project ({}): {} cases, {} differ", mode, cases.len(), bad);
    // (the world, every family's states and caches, takes longer to free than to build: leave it to the OS)
    use std::io::Write as _;
    let _ = std::io::stdout().flush();
    std::process::exit(if bad == 0 { 0 } else { 1 });
    bad == 0
}
