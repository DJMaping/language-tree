//! js/engine/rng.js, exactly: hashString (cyrb53's low word), mulberry32, derive() and the sampling helpers
//! wrap() puts on a stream. Every draw here must consume `next()` exactly as the JavaScript does, in the same order:
//! one extra or missing draw shifts every later value of that stream.
use crate::js::JsStr;
use crate::jsmath;

/// [`hash_string`] fed piece by piece: `HashString::new().push("a|").push("b").done()` is `hash_string("a|b")`.
#[derive(Clone, Copy, Debug)]
pub struct HashString(u32, u32);
impl HashString {
    pub fn new() -> HashString { HashString(0xdeadbeef, 0x41c6ce57) }
    #[inline]
    pub fn push(self, s: &str) -> HashString {
        let HashString(mut h1, mut h2) = self;
        let mut unit = |ch: u32| {
            h1 = (h1 ^ ch).wrapping_mul(2654435761);
            h2 = (h2 ^ ch).wrapping_mul(1597334677);
        };
        if s.is_ascii() { for b in s.bytes() { unit(b as u32); } } else { for c in s.encode_utf16() { unit(c as u32); } }
        HashString(h1, h2)
    }
    pub fn done(self) -> u32 {
        let HashString(h1, h2) = self;
        (h1 ^ (h1 >> 16)).wrapping_mul(2246822507) ^ (h2 ^ (h2 >> 13)).wrapping_mul(3266489909)
    }
}
impl Default for HashString { fn default() -> Self { HashString::new() } }

/// cyrb53 as rng.js uses it: `(4294967296 * (2097151 & h2) + (h1 >>> 0)) >>> 0`, which is h1 >>> 0.
/// Hashes UTF-16 code units, as `charCodeAt` does.
pub fn hash_string(s: &str) -> u32 {
    let mut h1: u32 = 0xdeadbeef;
    let mut h2: u32 = 0x41c6ce57;
    for ch in s.encode_utf16() {
        let ch = ch as u32;
        h1 = (h1 ^ ch).wrapping_mul(2654435761);
        h2 = (h2 ^ ch).wrapping_mul(1597334677);
    }
    h1 = (h1 ^ (h1 >> 16)).wrapping_mul(2246822507) ^ (h2 ^ (h2 >> 13)).wrapping_mul(3266489909);
    // h2's final mix does not reach the result (the >>> 0 keeps h1 only).
    h1
}

/// A mulberry32 stream with rng.js's helpers. `spare` is the cached second Box-Muller value of `gaussian`.
#[derive(Clone, Debug)]
pub struct Rng {
    a: u32,
    spare: Option<f64>,
    /// `seedLabel`: the derive() parts joined by NUL, or String(seed) for make_rng.
    pub label: String,
}

impl Rng {
    /// `makeRng(seed)`: a stream from an explicit uint32 seed (label `String(seed)`).
    pub fn new(seed: u32) -> Rng { Rng { a: seed, spare: None, label: seed.to_string() } }

    /// Uniform float in [0, 1).
    #[inline]
    pub fn next(&mut self) -> f64 {
        self.a = self.a.wrapping_add(0x6d2b79f5);
        let a = self.a;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }

    /// Uniform float in [min, max).
    pub fn float(&mut self, min: f64, max: f64) -> f64 { min + self.next() * (max - min) }

    /// Uniform integer in [min, max], inclusive: `min + Math.floor(next() * (max - min + 1))`.
    pub fn int(&mut self, min: i64, max: i64) -> i64 { min + (self.next() * ((max - min + 1) as f64)).floor() as i64 }

    /// `int` with JS numbers, for callers whose bounds are not integers (the arithmetic is then the JS one).
    pub fn int_f(&mut self, min: f64, max: f64) -> f64 { min + (self.next() * (max - min + 1.0)).floor() }

    /// True with probability p (`bool()` is p = 0.5).
    pub fn bool(&mut self, p: f64) -> bool { self.next() < p }

    /// A uniformly chosen element; None (and NO draw) for an empty slice, as JS returns undefined first.
    pub fn pick<'a, T>(&mut self, arr: &'a [T]) -> Option<&'a T> {
        if arr.is_empty() { return None; }
        let i = (self.next() * arr.len() as f64).floor() as usize;
        arr.get(i)
    }

    /// Index form of `pick`.
    pub fn pick_index(&mut self, len: usize) -> Option<usize> {
        if len == 0 { return None; }
        Some((self.next() * len as f64).floor() as usize)
    }

    /// Weighted choice. `weight_of` is called twice per item, as in JS (once for the total, once while rolling).
    /// Weights go through `Math.max(0, w)` (a NaN weight makes the total NaN, and then the last item is chosen).
    pub fn pick_weighted<'a, T>(&mut self, arr: &'a [T], mut weight_of: impl FnMut(&T) -> f64) -> Option<&'a T> {
        self.pick_weighted_index(arr.len(), |i| weight_of(&arr[i])).map(|i| &arr[i])
    }

    /// Index form of `pick_weighted`.
    pub fn pick_weighted_index(&mut self, len: usize, mut weight_of: impl FnMut(usize) -> f64) -> Option<usize> {
        let mut total = 0.0;
        for i in 0..len { total += jsmath::max(0.0, weight_of(i)); }
        // `if (total <= 0) return rng.pick(arr)`: NaN <= 0 is false, so a NaN total rolls on.
        if total <= 0.0 { return self.pick_index(len); }
        let mut roll = self.next() * total;
        for i in 0..len {
            roll -= jsmath::max(0.0, weight_of(i));
            if roll < 0.0 { return Some(i); }
        }
        // arr[arr.length - 1]: undefined for an empty array
        if len == 0 { None } else { Some(len - 1) }
    }

    /// Fisher-Yates on a copy.
    pub fn shuffle<T: Clone>(&mut self, arr: &[T]) -> Vec<T> {
        let mut out = arr.to_vec();
        self.shuffle_in_place(&mut out);
        out
    }

    /// Fisher-Yates in place (the same draws as `shuffle`).
    pub fn shuffle_in_place<T>(&mut self, out: &mut [T]) {
        if out.len() < 2 { return; }
        let mut i = out.len() - 1;
        while i > 0 {
            let j = (self.next() * (i + 1) as f64).floor() as usize;
            out.swap(i, j);
            i -= 1;
        }
    }

    /// k distinct elements in random order (`shuffle(arr).slice(0, clamp(k))`): always shuffles the whole array.
    pub fn sample<T: Clone>(&mut self, arr: &[T], k: f64) -> Vec<T> {
        let mut s = self.shuffle(arr);
        let n = jsmath::max(0.0, jsmath::min(k, arr.len() as f64));
        s.truncate(if n.is_nan() { 0 } else { n as usize });
        s
    }

    /// Box-Muller, with the second value cached for the next call.
    pub fn gaussian(&mut self, mean: f64, sd: f64) -> f64 {
        if let Some(v) = self.spare.take() { return mean + sd * v; }
        let (mut u, mut v, mut s);
        loop {
            u = self.next() * 2.0 - 1.0;
            v = self.next() * 2.0 - 1.0;
            s = u * u + v * v;
            if !(s >= 1.0 || s == 0.0) { break; }
        }
        let mul = jsmath::sqrt((-2.0 * jsmath::log(s)) / s);
        self.spare = Some(v * mul);
        mean + sd * (u * mul)
    }

    /// `Math.exp(gaussian(0, sigma))` (default sigma 0.3).
    pub fn lognormal(&mut self, sigma: f64) -> f64 { jsmath::exp(self.gaussian(0.0, sigma)) }

    /// `Math.max(min, Math.min(max, Math.round(gaussian(mean, sd))))`; pass ±INFINITY for the defaults.
    pub fn about_int(&mut self, mean: f64, sd: f64, min: f64, max: f64) -> f64 {
        jsmath::max(min, jsmath::min(max, jsmath::round(self.gaussian(mean, sd))))
    }
}

/// `makeRng(seed)` (the seed is taken `>>> 0`).
pub fn make_rng(seed: u32) -> Rng { Rng::new(seed) }

/// `derive(...parts)` with the parts already turned into strings (as `String(part)`).
pub fn derive(parts: &[&str]) -> Rng {
    let label = parts.join("\u{0}");
    Rng { a: hash_string(&label), spare: None, label }
}

/// `derive(...parts)` for mixed parts: each goes through `String()` (see [`JsStr`]), so numbers format as JS does.
pub fn derive_js(parts: &[&dyn JsStr]) -> Rng {
    let label = parts.iter().map(|p| p.js_str()).collect::<Vec<_>>().join("\u{0}");
    Rng { a: hash_string(&label), spare: None, label }
}

/// `derive!(seed, id, "purpose", 3)`: any mix of strings and numbers, each formatted by JS `String()`.
#[macro_export]
macro_rules! derive {
    ($($p:expr),+ $(,)?) => { $crate::rng::derive_js(&[$(&$p as &dyn $crate::js::JsStr),+]) };
}

/// Zipf-Mandelbrot weight `1 / Math.pow(rank + q, s)` (defaults s = 1, q = 2.7).
pub fn zipf_weight(rank: f64, s: f64, q: f64) -> f64 { 1.0 / jsmath::pow(rank + q, s) }
