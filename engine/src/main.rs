//! andah-engine: `parity <module> <file>` recomputes a JS export in Rust and diffs it (engine/README.md).
fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("parity") if args.len() >= 4 => {
            let ok = andah_engine::parity::run_file(&args[2], &args[3], args.iter().any(|a| a == "--all"));
            std::process::exit(if ok { 0 } else { 1 });
        }
        _ => {
            eprintln!("usage: andah-engine parity <module> <export.json> [--all]\n  modules: {}", andah_engine::parity::MODULES.join(", "));
            std::process::exit(2);
        }
    }
}
