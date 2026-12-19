//! Recomputes scripts/jsmath-fuzz.mjs's cases (V8's own answers) with engine/src/jsmath.rs and js.rs, and prints the
//! mismatch table. Run `node scripts/jsmath-fuzz.mjs` first; without its files this test says so and passes.
use andah_engine::{js, jsmath};
use std::path::Path;

fn same(a: f64, b: f64) -> bool { (a.is_nan() && b.is_nan()) || a.to_bits() == b.to_bits() }

#[test]
fn jsmath_matches_v8() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/jsmath-fuzz");
    if !dir.join("exp.bin").exists() { eprintln!("no fuzz cases: run node scripts/jsmath-fuzz.mjs"); return; }
    let fns: Vec<(&str, usize, Box<dyn Fn(&[f64]) -> f64>)> = vec![
        ("exp", 1, Box::new(|a| jsmath::exp(a[0]))),
        ("log", 1, Box::new(|a| jsmath::log(a[0]))),
        ("log2", 1, Box::new(|a| jsmath::log2(a[0]))),
        ("pow", 2, Box::new(|a| jsmath::pow(a[0], a[1]))),
        ("sin", 1, Box::new(|a| jsmath::sin(a[0]))),
        ("cos", 1, Box::new(|a| jsmath::cos(a[0]))),
        ("atan2", 2, Box::new(|a| jsmath::atan2(a[0], a[1]))),
        ("hypot", 2, Box::new(|a| jsmath::hypot2(a[0], a[1]))),
        ("hypot3", 3, Box::new(|a| jsmath::hypot(a))),
        ("hypot5", 5, Box::new(|a| jsmath::hypot(a))),
        ("acos", 1, Box::new(|a| jsmath::acos(a[0]))),
        ("sqrt", 1, Box::new(|a| jsmath::sqrt(a[0]))),
        ("round", 1, Box::new(|a| jsmath::round(a[0]))),
    ];
    let mut failed = false;
    println!("{:<8} {:>9} {:>9}", "fn", "cases", "mismatch");
    for (name, arity, f) in &fns {
        let bytes = std::fs::read(dir.join(format!("{}.bin", name))).unwrap();
        let v: Vec<f64> = bytes.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
        let (mut n, mut bad) = (0, 0);
        for rec in v.chunks_exact(arity + 1) {
            n += 1;
            let got = f(&rec[..*arity]);
            if !same(got, rec[*arity]) {
                if bad < 3 { println!("  {}{:?} = {:e} (bits {:016x}), rust {:e} (bits {:016x})", name, &rec[..*arity], rec[*arity], rec[*arity].to_bits(), got, got.to_bits()); }
                bad += 1;
            }
        }
        println!("{:<8} {:>9} {:>9}", name, n, bad);
        failed |= bad > 0;
    }
    // String(x) and toFixed
    let text = std::fs::read_to_string(dir.join("numstr.txt")).unwrap();
    let (mut n, mut bs, mut bf) = (0, 0, 0);
    for line in text.lines() {
        let p: Vec<&str> = line.split('\t').collect();
        let (h, l) = p[0].split_once(':').unwrap();
        let x = f64::from_bits((u64::from_str_radix(h, 16).unwrap() << 32) | u64::from_str_radix(l, 16).unwrap());
        n += 1;
        if js::num_to_string(x) != p[1] { if bs < 3 { println!("  String({:e}) js {} rust {}", x, p[1], js::num_to_string(x)); } bs += 1; }
        let d: usize = p[2].parse().unwrap();
        if js::to_fixed(x, d) != p[3] { if bf < 3 { println!("  ({:e}).toFixed({}) js {} rust {}", x, d, p[3], js::to_fixed(x, d)); } bf += 1; }
    }
    println!("{:<8} {:>9} {:>9}\n{:<8} {:>9} {:>9}", "String", n, bs, "toFixed", n, bf);
    failed |= bs + bf > 0;
    let text = std::fs::read_to_string(dir.join("locale.txt")).unwrap();
    let (mut n, mut bad, mut slow) = (0, 0, 0);
    for line in text.lines() {
        let (a, b, r): (String, String, f64) = serde_json::from_str(line).unwrap();
        n += 1;
        match js::locale_compare_ascii(&a, &b) {
            None => slow += 1,
            Some(o) => if js::ord(r) != o { if bad < 3 { println!("  {:?}.localeCompare({:?}) js {} rust {:?}", a, b, r, o); } bad += 1; },
        }
    }
    println!("{:<8} {:>9} {:>9}   ({} outside the ASCII fast path, not compared)", "locale", n, bad, slow);
    failed |= bad > 0;
    // beyond ASCII: IPA through ICU
    if let Ok(text) = std::fs::read_to_string(dir.join("locale-ipa.txt")) {
        let (mut n, mut bad) = (0, 0);
        for line in text.lines() {
            let (a, b, r): (String, String, f64) = serde_json::from_str(line).unwrap();
            n += 1;
            if js::ord(r) != js::locale_cmp(&a, &b) { if bad < 3 { println!("  {:?}.localeCompare({:?}) js {}", a, b, r); } bad += 1; }
        }
        println!("{:<8} {:>9} {:>9}", "locale-ipa", n, bad);
        failed |= bad > 0;
    }
    assert!(!failed, "jsmath differs from V8");
}
