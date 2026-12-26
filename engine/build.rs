//! ANDAH_RUST_STAMP: a hash of the engine's own sources, so a store made by one build of the Rust engine is not
//! read by another (the JS engine's fingerprint, scripts/fingerprint.js, cannot see a change made only here).
use std::path::Path;

fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() { walk(&p, out) } else if p.extension().is_some_and(|x| x == "rs" || x == "json") { out.push(p) }
    }
}

fn main() {
    println!("cargo:rerun-if-changed=src");
    let mut files = vec![];
    walk(Path::new("src"), &mut files);
    files.sort();
    let mut h: u64 = 0xcbf29ce484222325;
    for f in &files {
        for b in f.to_string_lossy().replace('\\', "/").bytes().chain(std::fs::read(f).unwrap_or_default()) {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    println!("cargo:rustc-env=ANDAH_RUST_STAMP={:016x}", h);
}
