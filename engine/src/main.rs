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
        Some("measures") => {
            let root = args.iter().position(|a| a == "--root").and_then(|i| args.get(i + 1)).map(std::path::PathBuf::from).unwrap_or_else(|| std::env::current_dir().unwrap());
            let after = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned();
            let done = match (after("--job"), after("--out")) {
                (Some(ids), Some(out)) => std::thread::Builder::new().stack_size(1 << 30).spawn(move || {
                    andah_engine::measures::run_job(&root, &ids.split(',').map(String::from).collect::<Vec<_>>(), std::path::Path::new(&out))
                }).unwrap().join().unwrap(),
                _ => andah_engine::measures::run(&root),
            };
            if let Err(e) = done { eprintln!("{e}"); std::process::exit(1); }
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

/// Small blocks kept on per-thread free lists (at most 32 MB a size class) in front of the system heap. The engine allocates tens of millions
/// of short strings and vectors on one thread; the Windows heap's lock and bookkeeping were a large share of a
/// derivation. Blocks of up to 256 bytes (alignment up to 16) come in 16-byte classes and are always taken from and
/// given back to the system heap at their class's size, so a block freed on another thread, or after the thread's
/// lists are gone, is still returned correctly. Nothing the engine computes depends on addresses.
#[cfg(not(target_arch = "wasm32"))]
mod small_alloc {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;
    use std::ptr::null_mut;

    const CLASSES: usize = 16;
    const GRAIN: usize = 16;
    const MAX: usize = CLASSES * GRAIN;
    /// bytes each class keeps on its list at most; the rest go back to the system, so a long run (the parity
    /// harness) cannot strand freed memory in one size class while another grows
    const KEEP: usize = 32 << 20;

    pub struct SmallAlloc;

    thread_local! {
        static FREE: [Cell<*mut u8>; CLASSES] = const { [const { Cell::new(null_mut()) }; CLASSES] };
        static COUNT: [Cell<usize>; CLASSES] = const { [const { Cell::new(0) }; CLASSES] };
    }

    #[inline]
    fn class_of(l: &Layout) -> Option<usize> {
        if l.size() == 0 || l.size() > MAX || l.align() > GRAIN { None } else { Some((l.size() - 1) / GRAIN) }
    }
    #[inline]
    fn class_layout(c: usize) -> Layout { unsafe { Layout::from_size_align_unchecked((c + 1) * GRAIN, GRAIN) } }

    unsafe impl GlobalAlloc for SmallAlloc {
        #[inline]
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            let Some(c) = class_of(&l) else { return System.alloc(l) };
            let p = FREE.try_with(|f| {
                let head = f[c].get();
                if !head.is_null() { f[c].set(*(head as *mut *mut u8)); COUNT.with(|n| n[c].set(n[c].get() - 1)); }
                head
            }).unwrap_or(null_mut());
            if !p.is_null() { p } else { System.alloc(class_layout(c)) }
        }
        #[inline]
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            let Some(c) = class_of(&l) else { return System.dealloc(p, l) };
            let kept = COUNT.try_with(|n| {
                let k = n[c].get();
                if k >= KEEP / class_layout(c).size() { return false; }
                n[c].set(k + 1);
                FREE.with(|f| { *(p as *mut *mut u8) = f[c].get(); f[c].set(p); });
                true
            }).unwrap_or(false);
            if !kept { System.dealloc(p, class_layout(c)) }
        }
        #[inline]
        unsafe fn realloc(&self, p: *mut u8, l: Layout, new_size: usize) -> *mut u8 {
            let new = Layout::from_size_align_unchecked(new_size, l.align());
            match (class_of(&l), class_of(&new)) {
                (None, None) => System.realloc(p, l, new_size),
                (Some(a), Some(b)) if a == b => p,
                _ => {
                    let q = self.alloc(new);
                    if !q.is_null() { std::ptr::copy_nonoverlapping(p, q, l.size().min(new_size)); self.dealloc(p, l); }
                    q
                }
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[global_allocator]
static ALLOC: small_alloc::SmallAlloc = small_alloc::SmallAlloc;
