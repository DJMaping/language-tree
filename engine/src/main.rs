//! andah-engine: `parity <module> <file>` recomputes a JS export in Rust and diffs it (engine/README.md).
fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        // --- project: its own runner (parity/project.rs), and `derive` (a language's state from the world) ---
        Some("parity") if args.len() >= 4 && args[2] == "project" => {
            let a = args.clone();
            let ok = std::thread::Builder::new().stack_size(1 << 30).spawn(move || {
                andah_engine::parity::project::run_file(&a[3], a.iter().any(|x| x == "--all"), a.iter().any(|x| x == "--full"))
            }).unwrap().join().unwrap();
            std::process::exit(if ok { 0 } else { 1 });
        }
        Some("derive") if args.len() >= 3 => {
            let a = args.clone();
            let ok = std::thread::Builder::new().stack_size(1 << 30).spawn(move || andah_engine::project::cli::derive(&a[2..])).unwrap().join().unwrap();
            std::process::exit(if ok { 0 } else { 1 });
        }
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
