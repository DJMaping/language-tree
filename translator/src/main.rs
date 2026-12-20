//! andah-translate: English into a language of Andah, from the command line. A thin wrapper over the engine's
//! translator (andah-engine `text::translate`, the port of js/engine/text/translate.js), reading the language's state
//! as scripts/translator-export.mjs writes it; scripts/translator-compare.mjs runs it against the JavaScript.
//!
//!   andah-translate --corpus sentences.json --lang data/sim/translator/<id>.json     -> spelling, IPA, gloss, missing words
//!   andah-translate --corpus sentences.json --dump-analysis out.json               -> the language-independent analysis
//!   andah-translate --check-rng data/sim/translator/<id>.json                       -> the generator against the exporter's draws
//! (`--english file` is accepted and ignored: the engine carries English's tables itself.)
use andah_engine::text::translate::{analyse_english, translate_text, v::Obj, TState};
use serde_json::{json, Value};

fn read(p: &str) -> Value { serde_json::from_str(&std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {}", p, e))).expect("JSON") }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let get = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    std::panic::set_hook(Box::new(|_| {}));
    // the generator itself: every stream the exporter drew, recomputed here
    if let Some(p) = get("--check-rng") {
        let v = read(&p);
        let mut bad = 0;
        let checks = v["rngCheck"].as_array().cloned().unwrap_or_default();
        for c in &checks {
            let parts: Vec<String> = c["parts"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
            let refs: Vec<&str> = parts.iter().map(|s| s.as_str()).collect();
            let mut r = andah_engine::rng::derive(&refs);
            for f in c["floats"].as_array().unwrap() { let got = r.float(0.0, 1.0); if got != f.as_f64().unwrap() { bad += 1; eprintln!("rng mismatch {:?}: {} vs {}", parts, got, f); } }
        }
        println!("{}", json!({ "checked": checks.len(), "bad": bad }));
        std::process::exit(if bad == 0 && !checks.is_empty() { 0 } else { 1 });
    }
    let corpus: Vec<String> = serde_json::from_value(read(&get("--corpus").expect("--corpus file.json"))).expect("a list of sentences");
    // the analysis alone (language independent), for comparing with the JavaScript one
    if let Some(out) = get("--dump-analysis") {
        let t0 = std::time::Instant::now();
        let res: Vec<Value> = corpus.iter().map(|text| match std::panic::catch_unwind(|| analyse_english(text).to_json()) {
            Ok(a) => a,
            Err(_) => json!({ "error": "panic" }),
        }).collect();
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        std::fs::write(out, json!({ "ms": ms, "out": res }).to_string()).unwrap();
        return;
    }
    if get("--analysis-json").is_some() { eprintln!("--analysis-json is gone: the engine reads its own analysis (translator-compare --analysis rust)"); std::process::exit(2); }
    let lang = read(&get("--lang").expect("--lang file.json"));
    let st = TState::from_plain(&lang["state"]);
    let t0 = std::time::Instant::now();
    let mut out = vec![];
    for text in &corpus {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| translate_text(&st, text, &Obj::new()).to_json()));
        match r {
            Ok(r) => {
                let field = |k: &str| r["sentences"].as_array().unwrap().iter().map(|s| s[k].clone()).collect::<Vec<_>>();
                let mut missing: Vec<String> = r["missing"].as_array().unwrap().iter().map(|m| m.as_str().unwrap_or("").to_string()).collect();
                andah_engine::js::sort_default(&mut missing);
                out.push(json!({ "spelling": field("spelling"), "ipa": field("ipa"), "gloss": field("gloss"), "missing": missing }));
            }
            Err(_) => out.push(json!({ "error": "panic" })),
        }
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!("{}", json!({ "lang": lang["langId"], "ms": ms, "perSentenceMs": ms / corpus.len().max(1) as f64, "out": out }));
}
