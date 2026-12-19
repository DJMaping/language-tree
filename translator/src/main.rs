mod an_a; mod an_clause; mod an_np; mod an_rel; mod an_tok; mod data; mod lang; mod lex; mod render; mod rng; mod types; mod util;
use serde_json::{json, Value};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let get = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    std::panic::set_hook(Box::new(|_| {}));
    data::load(&get("--english").unwrap_or_else(|| "../data/sim/translator/english.json".into()));
    if get("--check-rng").is_some() { /* handled below, before the corpus is needed */ }
    let corpus: Vec<String> = if get("--check-rng").is_some() { vec![] } else { serde_json::from_str(&std::fs::read_to_string(get("--corpus").expect("--corpus file.json")).unwrap()).unwrap() };
    // the analysis alone (language independent), for comparing with the JavaScript one
    if let Some(out) = get("--dump-analysis") {
        let t0 = std::time::Instant::now();
        let mut res = vec![];
        for text in &corpus {
            match std::panic::catch_unwind(|| an_clause::analyse_english(text)) {
                Ok(a) => res.push(serde_json::to_value(&a).unwrap()),
                Err(_) => res.push(json!({"error": "panic"})),
            }
        }
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        std::fs::write(out, json!({"ms": ms, "out": res}).to_string()).unwrap();
        return;
    }
    // the generator itself: every stream the exporter drew, recomputed here
    if let Some(p) = get("--check-rng") {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        let mut bad = 0; let checks = v["rngCheck"].as_array().cloned().unwrap_or_default();
        for c in &checks {
            let parts: Vec<String> = c["parts"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
            let refs: Vec<&str> = parts.iter().map(|s| s.as_str()).collect();
            let mut r = rng::derive(&refs);
            for f in c["floats"].as_array().unwrap() { let got = r.float(0.0, 1.0); if got != f.as_f64().unwrap() { bad += 1; eprintln!("rng mismatch {:?}: {} vs {}", parts, got, f); } }
        }
        println!("{}", json!({"checked": checks.len(), "bad": bad}));
        std::process::exit(if bad == 0 && !checks.is_empty() { 0 } else { 1 });
    }
    let lang = lang::Lang::load(&get("--lang").expect("--lang file.json"));
    let analyses: Option<Vec<Value>> = get("--analysis-json").map(|p| { let v: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap(); v["out"].as_array().unwrap().clone() });
    let t0 = std::time::Instant::now();
    let mut out = vec![];
    for (k, text) in corpus.iter().enumerate() {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let an: types::Analysis = match &analyses {
                Some(a) => serde_json::from_value(a[k].clone()).map_err(|e| e.to_string())?,
                None => an_clause::analyse_english(text),
            };
            Ok::<_, String>(render::translate(&lang, &an))
        }));
        match r {
            Ok(Ok((sents, missing))) => {
                let mut m = missing; m.sort();
                out.push(json!({
                    "spelling": sents.iter().map(|s| s.spelling.clone()).collect::<Vec<_>>(),
                    "ipa": sents.iter().map(|s| s.ipa.clone()).collect::<Vec<_>>(),
                    "gloss": sents.iter().map(|s| s.gloss.clone()).collect::<Vec<_>>(),
                    "missing": m,
                }));
            }
            Ok(Err(e)) => out.push(json!({"error": e})),
            Err(_) => out.push(json!({"error": "panic"})),
        }
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!("{}", json!({"lang": lang.lang_id, "ms": ms, "perSentenceMs": ms / corpus.len().max(1) as f64, "out": out}));
}
