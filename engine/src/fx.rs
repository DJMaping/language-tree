//! The engine's maps and sets, on a quick hash (FxHash's multiply and rotate) in place of the standard library's
//! guarded one: a derivation looks words up by the hundred million, and nothing here is fed by a stranger. A
//! `HashMap`'s order never shows (the standard one's changes from run to run); an `IndexMap` keeps insertion order
//! whatever its hash.
#[derive(Clone, Copy, Default)]
pub struct FxHasher(u64);
impl std::hash::Hasher for FxHasher {
    #[inline]
    fn finish(&self) -> u64 { self.0 ^ (self.0 >> 29) }
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut c = bytes.chunks_exact(8);
        for b in &mut c { self.write_u64(u64::from_le_bytes(b.try_into().unwrap())); }
        let r = c.remainder();
        if !r.is_empty() {
            let mut x = 0u64;
            for (i, b) in r.iter().enumerate() { x |= (*b as u64) << (8 * i); }
            self.write_u64(x);
        }
    }
    #[inline]
    fn write_u8(&mut self, x: u8) { self.write_u64(x as u64) }
    #[inline]
    fn write_u16(&mut self, x: u16) { self.write_u64(x as u64) }
    #[inline]
    fn write_u32(&mut self, x: u32) { self.write_u64(x as u64) }
    #[inline]
    fn write_u64(&mut self, x: u64) { self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x517cc1b727220a95); }
    #[inline]
    fn write_usize(&mut self, x: usize) { self.write_u64(x as u64) }
}
pub type FxBuild = std::hash::BuildHasherDefault<FxHasher>;
pub type HashMap<K, V> = std::collections::HashMap<K, V, FxBuild>;
pub type HashSet<K> = std::collections::HashSet<K, FxBuild>;
pub type IndexMap<K, V> = indexmap::IndexMap<K, V, FxBuild>;
pub type IndexSet<K> = indexmap::IndexSet<K, FxBuild>;
