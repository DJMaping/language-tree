//! andah-engine as WebAssembly, for the app (js/engine-wasm.js loads `js/engine.wasm`, built from this crate).
//!
//! The ABI is hand-written and small, so nothing is generated and the repo needs no tool at runtime:
//!
//! - `andah_alloc(len) -> ptr`, `andah_free(ptr, len)`: memory the JS writes its input into.
//! - `andah_call(name_ptr, name_len, in_ptr, in_len) -> status`: runs the function `name` on the UTF-8 JSON input,
//!   and leaves its answer in the output buffer (`andah_out_ptr()`, `andah_out_len()`, valid until the next call):
//!   JSON when status is 0, an error message when it is 1. A panic traps (`panic = "abort"`); its message is in the
//!   output buffer, and the instance must not be used again.
//! - `andah_math(fn, arity, ptr, n)`: `n` records of `arity + 1` f64 at `ptr`, the result written into each record's
//!   last slot. For the maths fuzz (scripts/test-wasm.mjs).
//! - `andah_host_math(on)`: the host's `Math` (1, the default) or the engine's transcriptions (0); see jsmath.rs.
//!
//! The module imports `math.js_exp`, `js_log`, `js_log2`, `js_sin`, `js_cos`, `js_atan2`, `js_acos`, `js_pow`.
use andah_engine::sign;
use andah_engine::speech::{stress, synth};
use andah_engine::jsmath;
use andah_engine::phonology::phonotactics::{syllabify, PtView};
use andah_engine::phonology::romanise::Romanisation;
use andah_engine::script::write::{self as WR, StageCtx, W};
use andah_engine::types::{truthy, Ph, Phoneme};
use andah_engine::lexicon::world_names;
use serde_json::{json, Value};
#[cfg(target_arch = "wasm32")]
use std::alloc::GlobalAlloc;
use andah_engine::text::translate as T;
use andah_engine::text::translate::state::TState;
use andah_engine::text::translate::v::{Obj, V as TV};
use std::cell::RefCell;
use std::rc::Rc;
use std::collections::HashMap;
use std::sync::Arc;

/// The project engine makes and drops millions of small values; the default allocator (dlmalloc) spent most of a
/// derivation finding them room (23 of 27 s for Emaran). Talc is fast at it.
/// Memory is grown in big steps (a quarter of what there is, at least 16 MiB): growing it page by page as talc's own
/// handler does cost 18 of 22 s, the host making each small growth anew.
#[cfg(target_arch = "wasm32")]
static BIG: talc::Talck<talc::locking::AssumeUnlockable, BigSteps> = talc::Talc::new(BigSteps { prev_heap: talc::Span::empty() }).lock();

/// Small values (nearly all of them) come off a list of freed ones of their size, or the end of a 64 KiB piece of
/// talc's memory, and go back on the list: finding each its room in talc was a quarter of a derivation. What a list
/// holds stays its size's (the lists are not given back), which a world at its fullest does not miss.
#[cfg(target_arch = "wasm32")]
struct Sized { free: core::cell::UnsafeCell<[*mut u8; CLASSES + 1]>, bump: core::cell::UnsafeCell<(usize, usize)> }
/// Sizes up to this many bytes, in steps of 16.
#[cfg(target_arch = "wasm32")]
const SMALL: usize = 1024;
#[cfg(target_arch = "wasm32")]
const CLASSES: usize = SMALL / 16;
// one thread: the module has no shared memory
#[cfg(target_arch = "wasm32")]
unsafe impl Sync for Sized {}
#[cfg(target_arch = "wasm32")]
#[global_allocator]
static ALLOC: Sized = Sized { free: core::cell::UnsafeCell::new([core::ptr::null_mut(); CLASSES + 1]), bump: core::cell::UnsafeCell::new((0, 0)) };

#[cfg(target_arch = "wasm32")]
impl Sized {
    #[cold]
    unsafe fn refill(&self, size: usize) -> *mut u8 {
        const PIECE: usize = 64 * 1024;
        let p = GlobalAlloc::alloc(&BIG, std::alloc::Layout::from_size_align_unchecked(PIECE, 16));
        if p.is_null() { return p; }
        *self.bump.get() = (p as usize + size, p as usize + PIECE);
        p
    }
}

#[cfg(target_arch = "wasm32")]
unsafe impl GlobalAlloc for Sized {
    #[inline]
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        if l.size() > SMALL || l.align() > 16 { return GlobalAlloc::alloc(&BIG, l); }
        let class = l.size().div_ceil(16);
        let head = &mut (*self.free.get())[class];
        if !head.is_null() {
            let p = *head;
            *head = *(p as *mut *mut u8);
            return p;
        }
        let bump = &mut *self.bump.get();
        let size = class.max(1) * 16;
        if bump.0 + size <= bump.1 {
            let p = bump.0 as *mut u8;
            bump.0 += size;
            return p;
        }
        self.refill(size)
    }
    #[inline]
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
        if l.size() > SMALL || l.align() > 16 { return GlobalAlloc::dealloc(&BIG, p, l); }
        let head = &mut (*self.free.get())[l.size().div_ceil(16)];
        *(p as *mut *mut u8) = *head;
        *head = p;
    }
    #[inline]
    unsafe fn realloc(&self, p: *mut u8, l: std::alloc::Layout, new: usize) -> *mut u8 {
        let small = |n: usize| n <= SMALL && l.align() <= 16;
        if small(l.size()) && small(new) && l.size().div_ceil(16) == new.div_ceil(16) { return p; }
        if !small(l.size()) && !small(new) { return GlobalAlloc::realloc(&BIG, p, l, new); }
        let to = self.alloc(std::alloc::Layout::from_size_align_unchecked(new, l.align()));
        if !to.is_null() {
            core::ptr::copy_nonoverlapping(p, to, l.size().min(new));
            self.dealloc(p, l);
        }
        to
    }
}

#[cfg(target_arch = "wasm32")]
struct BigSteps { prev_heap: talc::Span }

#[cfg(target_arch = "wasm32")]
impl talc::OomHandler for BigSteps {
    fn handle_oom(talc: &mut talc::Talc<Self>, layout: std::alloc::Layout) -> Result<(), ()> {
        const PAGE: usize = 64 * 1024;
        let required = (layout.size() + 8).max(layout.align() * 2);
        let have = core::arch::wasm32::memory_size::<0>();
        // never to the 65536th page: its end, 2^32, wraps to 0 in a 32-bit address
        const MAX_PAGES: usize = 65535;
        if have >= MAX_PAGES { return Err(()); }
        let mut delta = ((required + PAGE - 1) / PAGE).max(have / 4).max(256).min(MAX_PAGES - have);
        let prev = loop {
            if delta == 0 { return Err(()); }
            let r = core::arch::wasm32::memory_grow::<0>(delta);
            if r != usize::MAX { break r; }
            // near the 4 GiB ceiling: no more than needed
            let need = (required + PAGE - 1) / PAGE;
            delta = if delta > need { need.max(delta / 2) } else { delta / 2 };
        };
        let old_acme = (prev * PAGE) as *mut u8;
        let new_acme = old_acme.wrapping_add(delta * PAGE);
        if let Some((base, acme)) = talc.oom_handler.prev_heap.get_base_acme() {
            if acme == old_acme {
                talc.oom_handler.prev_heap = unsafe { talc.extend(talc.oom_handler.prev_heap, talc::Span::new(base, new_acme)) };
                return Ok(());
            }
        }
        talc.oom_handler.prev_heap = unsafe { talc.claim(talc::Span::new(old_acme, new_acme)).unwrap() };
        Ok(())
    }
}

thread_local! {
    /// The world (`world.open`): every family's project, kept between calls, as the app's lang-project keeps its own.
    static WORLD: RefCell<Option<std::rc::Rc<andah_engine::project::world::World>>> = const { RefCell::new(None) };
    /// A file the host handed over (`andah_give`) while answering `host.read`.
    static GIVEN: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
    static OUT: RefCell<Vec<u8>> = RefCell::new(Vec::new());
    /// Stages sent once (`write.setStage`) and named by the caller's key.
    static STAGES: RefCell<HashMap<String, Arc<Value>>> = RefCell::new(HashMap::new());
}

fn set_out(bytes: Vec<u8>) { OUT.with(|o| *o.borrow_mut() = bytes); }

fn layout(len: usize) -> std::alloc::Layout { std::alloc::Layout::from_size_align(len.max(1), 8).unwrap() }

/// `len` bytes, 8-aligned (so f64 records can live there).
#[no_mangle]
pub extern "C" fn andah_alloc(len: usize) -> *mut u8 { unsafe { std::alloc::alloc(layout(len)) } }

/// # Safety
/// `ptr` and `len` must come from one `andah_alloc`.
#[no_mangle]
pub unsafe extern "C" fn andah_free(ptr: *mut u8, len: usize) { std::alloc::dealloc(ptr, layout(len)) }

#[no_mangle]
pub extern "C" fn andah_out_ptr() -> *const u8 { OUT.with(|o| o.borrow().as_ptr()) }
#[no_mangle]
pub extern "C" fn andah_out_len() -> usize { OUT.with(|o| o.borrow().len()) }

#[no_mangle]
pub extern "C" fn andah_host_math(on: u32) {
    #[cfg(target_arch = "wasm32")]
    jsmath::set_host_math(on != 0);
    let _ = on;
}

fn install_panic_hook() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    ONCE.call_once(|| std::panic::set_hook(Box::new(|info| set_out(format!("panic: {}", info).into_bytes()))));
}

/// # Safety
/// The pointers must address `*_len` readable bytes of this module's memory.
#[no_mangle]
pub unsafe extern "C" fn andah_call(name_ptr: *const u8, name_len: usize, in_ptr: *const u8, in_len: usize) -> u32 {
    install_panic_hook();
    let name = std::str::from_utf8(std::slice::from_raw_parts(name_ptr, name_len)).unwrap_or("");
    let input = std::slice::from_raw_parts(in_ptr, in_len);
    let res = serde_json::from_slice::<Value>(input).map_err(|e| format!("bad JSON input: {}", e)).and_then(|v| call(name, &v));
    match res {
        Ok(v) => { set_out(serde_json::to_vec(&v).unwrap()); 0 }
        Err(e) => { set_out(e.into_bytes()); 1 }
    }
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "host")]
extern "C" {
    /// The host reads the data file at this repository path and, if it has it, hands its bytes over with `andah_give`
    /// before returning (1: given, 0: no such file).
    fn read(path_ptr: *const u8, path_len: usize) -> u32;
}

/// # Safety
/// `ptr` and `len` must come from one `andah_alloc`; the bytes are copied, and the host frees them.
#[no_mangle]
pub unsafe extern "C" fn andah_give(ptr: *const u8, len: usize) {
    let b = std::slice::from_raw_parts(ptr, len).to_vec();
    GIVEN.with(|g| *g.borrow_mut() = Some(b));
}

/// A data file from the host.
fn host_read(path: &str) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        GIVEN.with(|g| *g.borrow_mut() = None);
        if unsafe { read(path.as_ptr(), path.len()) } == 0 { return None; }
        return GIVEN.with(|g| g.borrow_mut().take()).and_then(|b| String::from_utf8(b).ok());
    }
    #[cfg(not(target_arch = "wasm32"))]
    { std::fs::read_to_string(path).ok() }
}

fn world() -> Result<std::rc::Rc<andah_engine::project::world::World>, String> {
    WORLD.with(|w| w.borrow().clone()).ok_or_else(|| "world.open first".to_string())
}

fn str_of<'a>(a: &'a Value, k: &str) -> Result<&'a str, String> { a[k].as_str().ok_or_else(|| format!("{k} must be a string")) }
fn num_of(a: &Value, k: &str) -> Result<f64, String> { a[k].as_f64().ok_or_else(|| format!("{k} must be a number")) }

thread_local! {
    static NAMES: std::cell::RefCell<std::collections::HashMap<u64, std::rc::Rc<andah_engine::lexicon::names::NameState>>> = Default::default();
}
fn held_names(key: u64) -> Option<std::rc::Rc<andah_engine::lexicon::names::NameState>> { NAMES.with(|m| m.borrow().get(&key).cloned()) }
fn names_of(a: &Value) -> Result<std::rc::Rc<andah_engine::lexicon::names::NameState>, String> {
    a["key"].as_u64().and_then(held_names).ok_or_else(|| "names.load first".to_string())
}

/// The math functions by number, for `andah_math`: as scripts/jsmath-fuzz.mjs names them.
pub const MATH_FNS: [&str; 13] = ["exp", "log", "log2", "pow", "sin", "cos", "atan2", "hypot", "hypot3", "hypot5", "acos", "sqrt", "round"];

/// # Safety
/// `ptr` must address `n * (arity + 1)` f64s of this module's memory, 8-aligned.
#[no_mangle]
pub unsafe extern "C" fn andah_math(f: u32, arity: usize, ptr: *mut f64, n: usize) {
    let recs = std::slice::from_raw_parts_mut(ptr, n * (arity + 1));
    for r in recs.chunks_exact_mut(arity + 1) {
        let a = &r[..arity];
        r[arity] = match f {
            0 => jsmath::exp(a[0]), 1 => jsmath::log(a[0]), 2 => jsmath::log2(a[0]), 3 => jsmath::pow(a[0], a[1]),
            4 => jsmath::sin(a[0]), 5 => jsmath::cos(a[0]), 6 => jsmath::atan2(a[0], a[1]), 7 => jsmath::hypot2(a[0], a[1]),
            8 | 9 => jsmath::hypot(a), 10 => jsmath::acos(a[0]), 11 => jsmath::sqrt(a[0]), 12 => jsmath::round(a[0]),
            _ => f64::NAN,
        };
    }
}

fn phonemes(v: &Value) -> Result<Vec<Ph>, String> {
    v.as_array().ok_or("a form is an array of phonemes")?.iter()
        .map(|p| serde_json::from_value::<Phoneme>(p.clone()).map(Arc::new).map_err(|e| format!("phoneme: {}", e))).collect()
}
thread_local! { static LOADED: RefCell<HashMap<u64, Rc<TState>>> = RefCell::new(HashMap::new()); }
/// The language `state.load` kept under `a.key`.
fn loaded(a: &Value) -> Result<Rc<TState>, String> {
    let key = a["key"].as_u64().ok_or("state: key")?;
    LOADED.with(|m| m.borrow().get(&key).cloned()).ok_or_else(|| "state: not loaded".into())
}

fn pt_of(v: Option<&Value>) -> Option<PtView> { v.filter(|p| truthy(Some(p))).map(PtView::from_value) }
fn stage_of(v: &Value) -> Result<Arc<Value>, String> {
    match v {
        Value::String(k) => STAGES.with(|m| m.borrow().get(k).cloned()).ok_or_else(|| format!("no stage {:?}: write.setStage first", k)),
        Value::Object(_) => Ok(Arc::new(v.clone())),
        _ => Err("stage: a key or a stage object".into()),
    }
}
fn w_of(v: &Value) -> W {
    W {
        sign: v.get("sign").and_then(|s| s.as_u64()).map(|i| i as usize),
        reading: v.get("reading").and_then(|r| r.as_str()).unwrap_or("").to_string(),
        bare: truthy(v.get("bare")),
        mark: v.get("mark").and_then(|m| m.as_str()).map(|s| s.to_string()),
        capital: truthy(v.get("capital")),
    }
}
fn words_of(v: &Value) -> Vec<Vec<W>> {
    let a = v.as_array().map(|a| a.as_slice()).unwrap_or(&[]);
    // as layoutWritten: one word's signs, or an array of words
    if a.first().map_or(false, |x| x.is_array()) { a.iter().map(|w| w.as_array().map_or(vec![], |s| s.iter().map(w_of).collect())).collect() } else { vec![a.iter().map(w_of).collect()] }
}

/// The functions the ABI offers, by name. Each takes and returns JSON.
pub fn call(name: &str, a: &Value) -> Result<Value, String> {
    Ok(match name {
        "version" => json!({ "engine": "andah-engine", "version": env!("CARGO_PKG_VERSION"), "hostMath": host_math() }),
        // speech/stress.js withStress and speech/synth.js speak (samples as numbers: each reads back as the same f32)
        // a language the app holds, kept here under the app's number for it, so its words cross once
        "state.load" => {
            let st = Rc::new(TState::from_plain(&a["state"]));
            let key = a["key"].as_u64().ok_or("state.load: key")?;
            LOADED.with(|m| m.borrow_mut().insert(key, st));
            Value::Null
        }
        "state.drop" => { LOADED.with(|m| m.borrow_mut().remove(&a["key"].as_u64().unwrap_or(0))); Value::Null }
        "translate" => {
            let options = TV::from_json(&a["options"]).obj().cloned().unwrap_or_else(Obj::new);
            let st = loaded(a)?;
            match a["english"].as_str() {
                Some(text) => T::translate_text(&st, text, &options).to_json(),
                // already analysed
                None => T::translate(&st, &TV::from_json(&a["english"]).obj().cloned().ok_or("translate: english")?, &options).to_json(),
            }
        }
        "analyseEnglish" => T::analyse_english(a["english"].as_str().unwrap_or("")).to_json(),
        "grammarNotes" => json!(T::grammar_notes(&*loaded(a)?)),
        "readBack" => andah_engine::text::readback::read_back(&*loaded(a)?, a["text"].as_str().unwrap_or("")),
        "export.files" => {
            use andah_engine::export::formats as fm;
            let st = fm::FState::from_value(a["state"].clone());
            let o = &a["opts"];
            let name = o.get("name");
            let lineage = o.get("lineage").and_then(|l| l.as_array()).map(|l| l.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect());
            let mut out = serde_json::Map::new();
            for kind in a["want"].as_array().into_iter().flatten().filter_map(|k| k.as_str()) {
                out.insert(kind.into(), match kind {
                    "md" => json!(fm::grammar_sketch(&st, &fm::SketchOpts { name: name.cloned(), lineage: Option::clone(&lineage), lexicon_limit: None })),
                    "csv" => json!(fm::lexicon_csv(&st, true)),
                    "pgd" => json!(fm::polyglot_pgd(&st, name)),
                    "json" => json!(fm::stage_json(&st)),
                    _ => return Err(format!("export.files: no format {kind}")),
                });
            }
            Value::Object(out)
        }
        "export.lexurgy" => {
            let rules: Vec<andah_engine::types::Rule> = serde_json::from_value(a["changeSet"]["rules"].clone()).map_err(|e| e.to_string())?;
            let inventory: andah_engine::types::Inventory = serde_json::from_value(a["inventory"].clone()).map_err(|e| e.to_string())?;
            json!(andah_engine::export::lexurgy::change_set_to_lexurgy(&a["changeSet"], &rules, &inventory, a["name"].as_str()))
        }
        "pidgin.concepts" => json!(andah_engine::contact::pidgin::CONCEPTS),
        "sign.tables" => {
            let d = sign::data();
            json!({ "HANDSHAPES": d["HANDSHAPES"], "NATIONS": d["NATIONS"], "SPEC": d["SPEC"], "CONCEPTS": d["CONCEPTS"] })
        }
        "sign.build" => sign::generate::build_sign_languages(&a),
        "sign.svg" => json!(sign::draw::sign_svg(&a["form"], a.get("width"))),
        "sign.hand" => json!(sign::draw::hand_svg(a.get("hs"), a.get("pr"), a.get("fg"))),
        "speech.withStress" => json!(stress::with_stress(a["langId"].as_str(), pt_of(a.get("pt")).as_ref(), a["ipa"].as_str().unwrap_or(""))),
        "speech.speak" => {
            let n = |k: &str, d: f64| a.get(k).and_then(|x| x.as_f64()).unwrap_or(d);
            json!(synth::speak(a["text"].as_str().unwrap_or(""), n("pitch", 120.0), n("rate", 1.0), n("scale", 1.0)))
        }
        // {key, stage}: keep a stage for later calls, so a big one crosses once
        "write.setStage" => {
            let k = a.get("key").and_then(|k| k.as_str()).ok_or("write.setStage: key")?.to_string();
            let st = a.get("stage").cloned().ok_or("write.setStage: stage")?;
            STAGES.with(|m| m.borrow_mut().insert(k, Arc::new(st)));
            Value::Null
        }
        "write.dropStage" => { if let Some(k) = a.get("key").and_then(|k| k.as_str()) { STAGES.with(|m| m.borrow_mut().remove(k)); } Value::Null }
        // {stage, pt?, words: [{form, concept?, capital?, domain?}]} -> [[{sign (index), reading, bare?, mark?, capital?}]]
        // write.js writeWord on each word
        "write.words" => {
            let stage = stage_of(a.get("stage").unwrap_or(&Value::Null))?;
            let cx = StageCtx::new(&stage);
            let pt = pt_of(a.get("pt"));
            let mut out = vec![];
            for w in a.get("words").and_then(|w| w.as_array()).ok_or("write.words: words")? {
                let form = phonemes(w.get("form").unwrap_or(&Value::Null))?;
                let ws = WR::write_word(&cx, &form, w.get("concept").and_then(|c| c.as_str()), pt.as_ref(), truthy(w.get("capital")), w.get("domain").and_then(|d| d.as_str()));
                out.push(Value::Array(ws.iter().map(|x| x.to_value()).collect()));
            }
            Value::Array(out)
        }
        // {stage, written, size?, gap?}: write.js wordSvg (written as write.words gives it: one word or words)
        "write.svg" => {
            let stage = stage_of(a.get("stage").unwrap_or(&Value::Null))?;
            let words = words_of(a.get("written").unwrap_or(&Value::Null));
            let size = a.get("size").and_then(|s| s.as_f64()).unwrap_or(48.0);
            let gap = a.get("gap").and_then(|s| s.as_f64()).unwrap_or(0.08);
            Value::String(WR::word_svg(&stage, &words, size, gap))
        }
        // {pt?, forms: [[phoneme]]} -> each form's syllables (phonotactics.js syllabify)
        "phonotactics.syllabify" => {
            let pt = pt_of(a.get("pt")).unwrap_or_else(PtView::default_pt);
            let mut out = vec![];
            for f in a.get("forms").and_then(|f| f.as_array()).ok_or("syllabify: forms")? {
                out.push(serde_json::to_value(syllabify(&phonemes(f)?, &pt)).map_err(|e| e.to_string())?);
            }
            Value::Array(out)
        }
        // {romanisation: {map: [[ipa, letters]], toneMark: [[tone, mark]], scheme}, forms: [[phoneme]]} -> spellings
        "romanise.spell" => {
            let rom = Romanisation::from_value(a.get("romanisation").unwrap_or(&Value::Null)).ok_or("romanise.spell: romanisation")?;
            let mut out = vec![];
            for f in a.get("forms").and_then(|f| f.as_array()).ok_or("romanise.spell: forms")? { out.push(Value::String(rom.spell(&phonemes(f)?))); }
            Value::Array(out)
        }
        // {stamps?, noCache?}: open the world, reading its data files through `host.read` (as `World::load` reads the
        // disk); `stamps` is ANDAH_CACHE_STAMPS's file, which lets the stores be read
        "world.open" => {
            use andah_engine::project::world::{World, WorldOpts};
            let opts = WorldOpts { no_cache: truthy(a.get("noCache")), stamps: a.get("stamps").filter(|s| s.is_object()).cloned().map(std::rc::Rc::new) };
            let w = World::load_with(std::path::Path::new(""), std::rc::Rc::new(host_read), opts);
            let n = w.family_keys().len();
            WORLD.with(|x| *x.borrow_mut() = Some(w));
            json!({ "families": n })
        }
        "world.close" => { WORLD.with(|x| *x.borrow_mut() = None); Value::Null }
        // {id, year?, keys?, omit?, compact?}: a language's state (`stateInWorld(id, year)`, or at the end of its life), only
        // the keys asked for, or all but `omit`
        "world.state" => {
            let w = world()?;
            let id = a.get("id").and_then(|v| v.as_str()).ok_or("world.state: id")?;
            let st = match a.get("year").and_then(|y| y.as_f64()) { Some(y) => w.state_in_world(id, y)?, None => w.end_state(id)? };
            let Some(st) = st else { return Ok(Value::Null) };
            let keys: Option<Vec<&str>> = a.get("keys").and_then(|k| k.as_array()).map(|k| k.iter().filter_map(|x| x.as_str()).collect());
            let omit: Vec<&str> = a.get("omit").and_then(|k| k.as_array()).map(|k| k.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default();
            let compact = truthy(a.get("compact"));
            // only the keys wanted are made JSON (a whole state is tens of megabytes, most of it the histories)
            let mut m = serde_json::Map::new();
            for (k, f) in &st.keys {
                if keys.as_ref().is_some_and(|ks| !ks.contains(&k.as_str())) || omit.contains(&k.as_str()) { continue; }
                // compact: a word's sounds as one short string (cache.rs `compact`), read back by js/rust-project.js
                if let Some(v) = if compact { andah_engine::project::cache::compactly(|| f.to_value()) } else { f.to_value() } { m.insert(k.clone(), v); }
            }
            Value::Object(m)
        }
        // the trade languages' words for modern things worked out since last asked, and those another world of the
        // same chart worked out (scripts/build-families.js, whose processes share them)
        "world.tradeWords" => world()?.inputs.trade_words.take_fresh(),
        "world.giveTradeWords" => { world()?.inputs.trade_words.give(a)?; Value::Null }
        // the same for the sound changes ([[family, key, { sig, cs }]])
        "world.freshEdges" => world()?.fresh_edges(),
        "world.giveEdges" => { world()?.give_edges(a)?; Value::Null }
        // {id}: let go of its family's full project, the build being done with it
        "world.release" => { world()?.release_family(a.get("id").and_then(|v| v.as_str()).ok_or("world.release: id")?); Value::Null }
        // people's names, naming customs and place names by language id (engine/src/lexicon/world_names.rs)
        "names.customs" => {
            let w = world()?;
            let list = |k: &str| w.doc[k].as_array().cloned().unwrap_or_default();
            let model = andah_engine::lexicon::naming::NamingModel::from_values(&list("languages"), list("borrowings"));
            world_names::customs(&w, &model, str_of(a, "id")?, num_of(a, "year")?)?
        }
        "names.people" => {
            let people = world_names::people_of(&*world()?, str_of(a, "id")?, num_of(a, "year")?, &a["customs"], num_of(a, "count")?, a["sex"].as_str(), str_of(a, "seed")?)?;
            Value::Array(people.iter().map(|p| p.to_value()).collect())
        }
        "names.places" => {
            let seed: Vec<&str> = a["seed"].as_array().ok_or("names.places: seed")?.iter().filter_map(|x| x.as_str()).collect();
            let f = &a["founders"];
            let founders = if f.is_null() { None } else {
                Some(world_names::Founders { customs: &f["customs"], count: num_of(f, "count")?, year: num_of(f, "year")?, seed: str_of(f, "seed")? })
            };
            let mut taken = a["taken"].as_object().into_iter().flatten().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())).collect::<andah_engine::fx::IndexMap<_, _>>();
            let held = taken.len();
            let across = world_names::Across { taken: &mut taken, transfers: Some(&a["transfers"]).filter(|t| !t.is_null()), named_like: a["namedLike"].as_str() };
            let made = world_names::places(&*world()?, str_of(a, "id")?, &seed, num_of(a, "count")?, &a["real"], a["country"].as_str(), founders, across)?;
            json!({
                "habit": made.habit.map(|(mix, repeats)| json!({ "traditions": mix.iter().map(|(name, share)| json!({ "name": name, "share": share })).collect::<Vec<_>>(), "repeats": repeats })),
                "names": made.names.iter().map(|n| n.to_value()).collect::<Vec<_>>(),
                "rivers": made.rivers.iter().map(|r| r.to_value()).collect::<Vec<_>>(),
                "taken": taken.iter().skip(held).map(|(k, v)| (k.clone(), json!(v))).collect::<serde_json::Map<_, _>>(),
            })
        }
        // the family's default naming custom for one language (`namingCustoms`)
        "names.familyCustoms" => andah_engine::lexicon::people::naming_customs(&a["seed"] as &dyn andah_engine::js::JsStr, &a["key"] as &dyn andah_engine::js::JsStr, a["genitive"].as_str()).to_value(),
        // the same on states the app holds: "names.load" {key, state, founding?: key} then ops by key
        "names.load" => {
            let founding = a["founding"].as_u64().and_then(held_names);
            let st = world_names::state_from(&a["state"], founding)?;
            let key = num_of(a, "key")? as u64;
            NAMES.with(|m| m.borrow_mut().insert(key, std::rc::Rc::new(st)));
            Value::Null
        }
        "names.strata" => andah_engine::lexicon::toponyms::strata_value(),
        "names.drop" => { NAMES.with(|m| m.borrow_mut().remove(&a["key"].as_u64().unwrap_or(0))); Value::Null }
        "names.customsFrom" => {
            let list = |k: &str| a[k].as_array().cloned().unwrap_or_default();
            let model = andah_engine::lexicon::naming::NamingModel::from_values(&list("languages"), list("borrowings"));
            match world_names::customs_from(&model, &list("languages"), &a["seeds"], &a["genitive"], str_of(a, "id")?, num_of(a, "year")?) {
                Ok(c) => json!({ "text": andah_engine::lexicon::naming::describe_value(&c), "customs": c }),
                Err(need) => json!({ "need": need }),
            }
        }
        "names.peopleIn" => {
            let st = names_of(a)?;
            let people = world_names::people_in(&st, &a["customs"], num_of(a, "count")?, a["sex"].as_str(), num_of(a, "year")?, str_of(a, "seed")?)?;
            Value::Array(people.iter().map(|p| p.to_value()).collect())
        }
        "names.placesIn" => {
            let seed: Vec<&str> = a["seed"].as_array().ok_or("names.placesIn: seed")?.iter().filter_map(|x| x.as_str()).collect();
            let project = world_names::Supplied::new(&a["project"], &held_names)?;
            let f = &a["founders"];
            let founders = if f.is_null() { None } else {
                Some(world_names::Founders { customs: &f["customs"], count: num_of(f, "count")?, year: num_of(f, "year")?, seed: str_of(f, "seed")? })
            };
            let made = world_names::places_in(&project, str_of(a, "id")?, &seed, num_of(a, "count")?, &a["real"], a["country"].as_str(), founders)?;
            json!({ "names": made.names.iter().map(|n| n.to_value()).collect::<Vec<_>>(), "rivers": made.rivers.iter().map(|r| r.to_value()).collect::<Vec<_>>() })
        }
        "names.layer" => {
            let seed: Vec<&str> = a["seed"].as_array().ok_or("names.layer: seed")?.iter().filter_map(|x| x.as_str()).collect();
            let project = world_names::Supplied::new(&a["project"], &held_names)?;
            let kinds: Option<Vec<String>> = a["kinds"].as_array().map(|k| k.iter().filter_map(|x| x.as_str().map(String::from)).collect());
            let mut rng = andah_engine::rng::derive(&seed);
            let made = andah_engine::lexicon::toponyms::coin_archaic_layer(&project, str_of(a, "id")?, &mut rng, kinds.as_deref(), num_of(a, "count")?)?;
            let form = |w: &[andah_engine::types::Ph]| serde_json::to_value(w).unwrap_or(Value::Null);
            Value::Array(made.iter().map(|n| n.to_value_with(&form)).collect())
        }
        // a name for one thing: the first of up to six draws from one stream that gives a name
        "names.generate" => {
            let st = names_of(a)?;
            let seed: Vec<&str> = a["seed"].as_array().ok_or("names.generate: seed")?.iter().filter_map(|x| x.as_str()).collect();
            let mut rng = andah_engine::rng::derive(&seed);
            let name = (0..6).find_map(|_| andah_engine::lexicon::names::generate_name(&st, &mut rng, a["kind"].as_str(), None));
            name.map_or(Value::Null, |n| json!({ "spelling": n.spelling, "ipa": n.ipa, "gloss": n.gloss }))
        }
        // the command-line name tools (scripts/lang-names.js), by language id
        "names.many" => {
            let seed: Vec<&str> = a["seed"].as_array().ok_or("names.many: seed")?.iter().filter_map(|x| x.as_str()).collect();
            let made = world_names::generated(&*world()?, str_of(a, "id")?, &seed, num_of(a, "count")?, a["kind"].as_str())?;
            Value::Array(made.iter().map(|n| json!({ "spelling": n.spelling, "ipa": n.ipa, "etymology": n.etymology })).collect())
        }
        "names.coined" => {
            let seed: Vec<&str> = a["seed"].as_array().ok_or("names.coined: seed")?.iter().filter_map(|x| x.as_str()).collect();
            let made = world_names::coined(&*world()?, str_of(a, "id")?, str_of(a, "ancestor")?, &seed, num_of(a, "count")? as usize, a["kind"].as_str())?;
            Value::Array(made.iter().map(|n| json!({ "spelling": n.spelling, "ipa": n.ipa, "coinedForm": andah_engine::features::word_to_ipa(&n.coined.form),
                "etymology": n.coined.etymology, "steps": n.steps.iter().map(|s| s.to.clone()).collect::<Vec<_>>(), "opaque": n.opaque })).collect())
        }
        "names.identify" => {
            let ids: Vec<String> = a["ids"].as_array().ok_or("names.identify: ids")?.iter().filter_map(|x| x.as_str().map(String::from)).collect();
            let ranked = world_names::identify(&*world()?, str_of(a, "text")?, &ids)?;
            Value::Array(ranked.iter().map(|r| json!({ "name": r.name, "score": r.score.score, "ipa": r.score.ipa, "reasons": r.score.reasons })).collect())
        }
        "names.sources" => andah_engine::lexicon::names::name_sources_value(),
        // the sound changes, contact and species worked out afresh, per family, for the JS engine's store
        "world.storeUpdates" => {
            let w = world()?;
            Value::Object(w.store_updates().into_iter().collect())
        }
        // what this world worked out for Rust's own store, each family's file as it should now be
        "world.ownUpdates" => {
            let w = world()?;
            Value::Object(w.own_updates().into_iter().collect())
        }
        _ => return Err(format!("no function {:?}", name)),
    })
}

fn host_math() -> bool {
    #[cfg(target_arch = "wasm32")]
    { jsmath::host_math() }
    #[cfg(not(target_arch = "wasm32"))]
    { false }
}
