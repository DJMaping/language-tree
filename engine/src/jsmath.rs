//! Math.* exactly as V8 13.6 (Node 24) computes it, bit for bit.
//!
//! Where each one comes from (checked against Node by scripts/jsmath-fuzz.mjs + `cargo test -p andah-engine --test jsmath_fuzz`):
//! - `sin`, `cos`, `exp`, `atan2`, `log2`, `log`: fdlibm as V8 ports it in src/base/ieee754.cc, transcribed in
//!   fdlibm.rs and below. Node 24's V8 is built WITHOUT V8_USE_LIBM_TRIG_FUNCTIONS (Chrome's has it), so sin/cos are
//!   fdlibm's, not glibc's. The libm crate is NOT a substitute: its exp, log, atan2, log2, sin and cos are newer
//!   algorithms (musl) and differ on 0.01%..8% of inputs; V8's exp special-cases exp(1) = Math.E.
//! - `acos`: the libm crate (fdlibm e_acos.c, identical bits).
//! - `pow`: v8::internal::math::pow with --use-std-math-pow (the default): NaN and ±1**±Infinity special cases,
//!   y == 2 is x*x, y == 0.5 is sqrt(x + 0) (Infinity for -Infinity), otherwise the C library's pow (see README).
//! - `hypot`: V8's Torque builtin (src/builtins/math.tq): up to three arguments divide by the max and sum the
//!   squares (three with one compensation step), more use a Kahan sum; then sqrt × max.
//! - `sqrt`: IEEE, std.
//! - `round`, `max`, `min`, `sign`: JS semantics (NaN, -0, ties toward +∞).
//!
//! In WebAssembly (`wasm32`) exp, log, log2, sin, cos, atan2, acos and pow come from the host by default: the
//! module imports them (`js_exp` ... from `math`; js/engine-wasm.js passes `Math.*`), so they agree bit for bit
//! with the JS engine running beside the module, whichever V8 that is. Edge/Chrome 159 no longer compute them as
//! Node 24 does (their V8 takes them from LLVM's libc; 3k-84k of 1M fuzz cases differ; pow, hypot, sqrt and round
//! agree: engine/README.md). `set_host_math(false)` uses this file's transcriptions instead (Node 24's maths in any
//! host), pow still the host's: wasm has no C library, and V8's pow is the static UCRT's in Node and the browser.

#[cfg(not(target_arch = "wasm32"))]
pub use crate::fdlibm::{atan2, cos, exp, log2, sin};

#[cfg(target_arch = "wasm32")]
mod host {
    #[link(wasm_import_module = "math")]
    extern "C" {
        pub fn js_exp(x: f64) -> f64;
        pub fn js_log(x: f64) -> f64;
        pub fn js_log2(x: f64) -> f64;
        pub fn js_sin(x: f64) -> f64;
        pub fn js_cos(x: f64) -> f64;
        pub fn js_atan2(y: f64, x: f64) -> f64;
        pub fn js_acos(x: f64) -> f64;
        pub fn js_pow(x: f64, y: f64) -> f64;
    }
    pub static HOST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
    #[inline] pub fn on() -> bool { HOST.load(std::sync::atomic::Ordering::Relaxed) }
}

/// wasm only: take exp, log, log2, sin, cos, atan2 and acos from the host's `Math` (true, the default) or from the
/// transcriptions here (false: Node 24's V8 in any host). pow is the host's either way.
#[cfg(target_arch = "wasm32")]
pub fn set_host_math(on: bool) { host::HOST.store(on, std::sync::atomic::Ordering::Relaxed); }
/// wasm only: whether the host's `Math` is in use.
#[cfg(target_arch = "wasm32")]
pub fn host_math() -> bool { host::on() }

#[cfg(target_arch = "wasm32")] #[inline] pub fn exp(x: f64) -> f64 { if host::on() { unsafe { host::js_exp(x) } } else { crate::fdlibm::exp(x) } }
#[cfg(target_arch = "wasm32")] #[inline] pub fn log2(x: f64) -> f64 { if host::on() { unsafe { host::js_log2(x) } } else { crate::fdlibm::log2(x) } }
#[cfg(target_arch = "wasm32")] #[inline] pub fn sin(x: f64) -> f64 { if host::on() { unsafe { host::js_sin(x) } } else { crate::fdlibm::sin(x) } }
#[cfg(target_arch = "wasm32")] #[inline] pub fn cos(x: f64) -> f64 { if host::on() { unsafe { host::js_cos(x) } } else { crate::fdlibm::cos(x) } }
#[cfg(target_arch = "wasm32")] #[inline] pub fn atan2(y: f64, x: f64) -> f64 { if host::on() { unsafe { host::js_atan2(y, x) } } else { crate::fdlibm::atan2(y, x) } }
#[cfg(target_arch = "wasm32")] #[inline] pub fn log(x: f64) -> f64 { if host::on() { unsafe { host::js_log(x) } } else { log_fdlibm(x) } }
#[cfg(target_arch = "wasm32")] #[inline] pub fn acos(x: f64) -> f64 { if host::on() { unsafe { host::js_acos(x) } } else { libm::acos(x) } }
#[cfg(not(target_arch = "wasm32"))] #[inline] pub fn log(x: f64) -> f64 { log_fdlibm(x) }
#[cfg(not(target_arch = "wasm32"))] 
// ---------------------------------------------------------------------------------------------------------------
// The simple ones
// ---------------------------------------------------------------------------------------------------------------




#[inline] pub fn acos(x: f64) -> f64 { libm::acos(x) }
#[inline] pub fn sqrt(x: f64) -> f64 { x.sqrt() }
#[inline] pub fn abs(x: f64) -> f64 { x.abs() }
#[inline] pub fn floor(x: f64) -> f64 { x.floor() }
#[inline] pub fn ceil(x: f64) -> f64 { x.ceil() }
#[inline] pub fn trunc(x: f64) -> f64 { x.trunc() }

/// Math.round: the nearest integer, ties toward +∞, -0 kept (`Math.round(-0.4)` is -0). V8's own lowering:
/// `r = ceil(x); if (r - 0.5 > x) r -= 1`.
#[inline]
pub fn round(x: f64) -> f64 {
    if !x.is_finite() { return x; }
    let r = x.ceil();
    if r - 0.5 > x { r - 1.0 } else { r }
}

/// Math.max of two: NaN if either is NaN, and +0 beats -0.
#[inline]
pub fn max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { return f64::NAN; }
    if a == 0.0 && b == 0.0 { return if a.is_sign_negative() && b.is_sign_negative() { -0.0 } else { 0.0 }; }
    if a > b { a } else { b }
}

/// Math.min of two: NaN if either is NaN, and -0 beats +0.
#[inline]
pub fn min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() { return f64::NAN; }
    if a == 0.0 && b == 0.0 { return if a.is_sign_negative() || b.is_sign_negative() { -0.0 } else { 0.0 }; }
    if a < b { a } else { b }
}

/// Math.max(...xs): -Infinity for none.
pub fn max_of(xs: &[f64]) -> f64 { xs.iter().fold(f64::NEG_INFINITY, |m, &x| max(m, x)) }
/// Math.min(...xs): Infinity for none.
pub fn min_of(xs: &[f64]) -> f64 { xs.iter().fold(f64::INFINITY, |m, &x| min(m, x)) }

/// Math.sign: NaN, ±0 kept, else ±1.
#[inline]
pub fn sign(x: f64) -> f64 { if x.is_nan() || x == 0.0 { x } else if x > 0.0 { 1.0 } else { -1.0 } }

/// Math.imul.
#[inline]
pub fn imul(a: i32, b: i32) -> i32 { a.wrapping_mul(b) }

// ---------------------------------------------------------------------------------------------------------------
// pow (also the ** operator)
// ---------------------------------------------------------------------------------------------------------------

/// Math.pow / `**`, as v8::internal::math::pow with --use-std-math-pow (TurboFan's x**2 and x**0.5 agree).
pub fn pow(x: f64, y: f64) -> f64 {
    if y.is_nan() { return f64::NAN; }
    if y.is_infinite() && (x == 1.0 || x == -1.0) { return f64::NAN; }
    if y == 2.0 { return x * x; }
    if y == 0.5 { return if x.is_infinite() { f64::INFINITY } else { (x + 0.0).sqrt() }; }
    #[cfg(target_arch = "wasm32")]
    { unsafe { host::js_pow(x, y) } }
    #[cfg(not(target_arch = "wasm32"))]
    { x.powf(y) }
}

// ---------------------------------------------------------------------------------------------------------------
// hypot
// ---------------------------------------------------------------------------------------------------------------

/// Math.hypot(a, b) (the fast path of V8's builtin for two arguments).
pub fn hypot2(a: f64, b: f64) -> f64 {
    let (a, b) = (a.abs(), b.abs());
    if a == f64::INFINITY || b == f64::INFINITY { return f64::INFINITY; }
    let m = max(a, b);
    if m.is_nan() { return f64::NAN; }
    if m == 0.0 { return 0.0; }
    ((a / m) * (a / m) + (b / m) * (b / m)).sqrt() * m
}

/// Math.hypot(...xs), any number of arguments.
pub fn hypot(xs: &[f64]) -> f64 {
    match xs.len() {
        0 => 0.0,
        1 => xs[0].abs(),
        2 => hypot2(xs[0], xs[1]),
        3 => {
            let (a, b, c) = (xs[0].abs(), xs[1].abs(), xs[2].abs());
            if a == f64::INFINITY || b == f64::INFINITY || c == f64::INFINITY { return f64::INFINITY; }
            let m = max(max(a, b), c);
            if m.is_nan() { return f64::NAN; }
            if m == 0.0 { return 0.0; }
            let pa = (a / m) * (a / m);
            let pb = (b / m) * (b / m);
            let comp = (pa + pb) - pa - pb;
            let pc = (c / m) * (c / m) - comp;
            (pa + pb + pc).sqrt() * m
        }
        _ => {
            let mut nan = false;
            let mut m = 0.0f64;
            let mut abs = vec![0.0f64; xs.len()];
            for (i, &v) in xs.iter().enumerate() {
                if v.is_nan() { nan = true; } else {
                    let a = v.abs();
                    abs[i] = a;
                    if a > m { m = a; }
                }
            }
            if m == f64::INFINITY { return f64::INFINITY; }
            if nan { return f64::NAN; }
            if m == 0.0 { return 0.0; }
            let (mut sum, mut comp) = (0.0f64, 0.0f64);
            for &a in &abs {
                let n = a / m;
                let summand = n * n - comp;
                let pre = sum + summand;
                comp = (pre - sum) - summand;
                sum = pre;
            }
            sum.sqrt() * m
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// log: fdlibm e_log.c, as in V8's src/base/ieee754.cc
// ---------------------------------------------------------------------------------------------------------------

#[inline] fn hi(x: f64) -> i32 { (x.to_bits() >> 32) as u32 as i32 }
#[inline] fn lo(x: f64) -> u32 { x.to_bits() as u32 }
#[inline] fn with_hi(x: f64, h: i32) -> f64 { f64::from_bits((x.to_bits() & 0xFFFF_FFFF) | ((h as u32 as u64) << 32)) }

/// fdlibm's log (Node 24's `Math.log`).
pub fn log_fdlibm(mut x: f64) -> f64 {
    const LN2_HI: f64 = 6.93147180369123816490e-01;
    const LN2_LO: f64 = 1.90821492927058770002e-10;
    const TWO54: f64 = 1.80143985094819840000e+16;
    const LG1: f64 = 6.666666666666735130e-01;
    const LG2: f64 = 3.999999999940941908e-01;
    const LG3: f64 = 2.857142874366239149e-01;
    const LG4: f64 = 2.222219843214978396e-01;
    const LG5: f64 = 1.818357216161805012e-01;
    const LG6: f64 = 1.531383769920937332e-01;
    const LG7: f64 = 1.479819860511658591e-01;
    let mut hx = hi(x);
    let lx = lo(x);
    let mut k: i32 = 0;
    if hx < 0x00100000 {
        if ((hx & 0x7FFFFFFF) as u32 | lx) == 0 { return f64::NEG_INFINITY; }
        if hx < 0 { return f64::NAN; }
        k -= 54;
        x *= TWO54;
        hx = hi(x);
    }
    if hx >= 0x7FF00000 { return x + x; }
    k += (hx >> 20) - 1023;
    hx &= 0x000FFFFF;
    let i = (hx + 0x95F64) & 0x100000;
    x = with_hi(x, hx | (i ^ 0x3FF00000));
    k += i >> 20;
    let f = x - 1.0;
    if (0x000FFFFF & (2 + hx)) < 3 {
        if f == 0.0 {
            if k == 0 { return 0.0; }
            let dk = k as f64;
            return dk * LN2_HI + dk * LN2_LO;
        }
        let r = f * f * (0.5 - 0.33333333333333333 * f);
        if k == 0 { return f - r; }
        let dk = k as f64;
        return dk * LN2_HI - ((r - dk * LN2_LO) - f);
    }
    let s = f / (2.0 + f);
    let dk = k as f64;
    let z = s * s;
    let mut i = hx - 0x6147A;
    let w = z * z;
    let j = 0x6B851 - hx;
    let t1 = w * (LG2 + w * (LG4 + w * LG6));
    let t2 = z * (LG1 + w * (LG3 + w * (LG5 + w * LG7)));
    i |= j;
    let r = t2 + t1;
    if i > 0 {
        let hfsq = 0.5 * f * f;
        if k == 0 { f - (hfsq - s * (hfsq + r)) } else { dk * LN2_HI - ((hfsq - (s * (hfsq + r) + dk * LN2_LO)) - f) }
    } else if k == 0 {
        f - s * (f - r)
    } else {
        dk * LN2_HI - ((s * (f - r) - dk * LN2_LO) - f)
    }
}

/// Math.PI.
pub const PI: f64 = std::f64::consts::PI;
