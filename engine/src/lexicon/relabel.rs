//! js/engine/lexicon/relabel.js: Earth's farm species re-labelled as Andah's own, where meanings are shown and read.

/// `RELABEL`: the engine's name, the name shown.
pub static RELABEL: &[(&str, &str)] = &[
    ("dog", "Farl"), ("cow", "Verr"), ("bull", "Verr bull"), ("sheep", "Osig"), ("goat", "Nema"), ("pig", "Ata"),
    ("chicken", "Tnsiam"), ("horse", "Taletana"), ("wheat", "Vasis"), ("barley", "Tomeu"), ("rice", "Kenio"),
];

/// `RELABELLED`: the species the older words now carry (one-word names), in the Set's order.
pub fn relabelled() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for (_, v) in RELABEL { if !v.contains(' ') && !out.contains(v) { out.push(v); } }
    out
}

/// JS `\w` (ASCII word characters).
fn is_w(c: u16) -> bool { c < 128 && ((c as u8).is_ascii_alphanumeric() || c == b'_' as u16) }

/// `shownGloss(g)`: `g.replace(/\b(dog|cow|...)\b/g, ...)`, the alternatives tried in RELABEL's order at each place.
pub fn shown_gloss(g: &str) -> String {
    let u: Vec<u16> = g.encode_utf16().collect();
    let mut out: Vec<u16> = Vec::with_capacity(u.len());
    let boundary = |i: usize| -> bool {
        let before = i > 0 && is_w(u[i - 1]);
        let after = i < u.len() && is_w(u[i]);
        before != after
    };
    let mut i = 0;
    while i < u.len() {
        let mut hit = None;
        if boundary(i) {
            for (k, v) in RELABEL {
                let kw: Vec<u16> = k.encode_utf16().collect();
                if u[i..].starts_with(&kw) && boundary(i + kw.len()) { hit = Some((kw.len(), *v)); break; }
            }
        }
        match hit {
            Some((n, v)) => { out.extend(v.encode_utf16()); i += n; }
            None => { out.push(u[i]); i += 1; }
        }
    }
    String::from_utf16_lossy(&out)
}

/// `readGloss(word)`: a species name typed in English, read as the word the engine knows it by ("Farl" is "dog").
/// (`String(word).toLowerCase()`: Rust's lowercase agrees with JS's for these ASCII keys; a non-ASCII input can only
/// miss.)
pub fn read_gloss(word: &str) -> Option<&'static str> {
    let w = word.to_lowercase();
    let mut found = None;
    for (earth, andah) in RELABEL { if andah.to_lowercase() == w { found = Some(*earth); } }
    found
}
