//! js/engine/rng.js: hashString (cyrb53 as it is used, its low word), mulberry32 and derive().
fn hash_string(s: &str) -> u32 {
    let mut h1: u32 = 0xdeadbeef;
    let mut h2: u32 = 0x41c6ce57;
    for ch in s.encode_utf16() {
        let ch = ch as u32;
        h1 = (h1 ^ ch).wrapping_mul(2654435761);
        h2 = (h2 ^ ch).wrapping_mul(1597334677);
    }
    h1 = (h1 ^ (h1 >> 16)).wrapping_mul(2246822507) ^ (h2 ^ (h2 >> 13)).wrapping_mul(3266489909);
    h2 = (h2 ^ (h2 >> 16)).wrapping_mul(2246822507) ^ (h1 ^ (h1 >> 13)).wrapping_mul(3266489909);
    let _ = h2;
    h1
}
pub struct Rng { a: u32 }
impl Rng {
    pub fn next(&mut self) -> f64 {
        self.a = self.a.wrapping_add(0x6d2b79f5);
        let a = self.a;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
    pub fn float(&mut self, min: f64, max: f64) -> f64 { min + self.next() * (max - min) }
}
/// derive(a, b): a stream seeded from the parts joined by NUL.
pub fn derive(parts: &[&str]) -> Rng { Rng { a: hash_string(&parts.join("\u{0}")) } }
