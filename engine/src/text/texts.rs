//! js/engine/text/texts.js: the longer texts (a news report, a letter home, the north wind and the sun...) and
//! `fillText`, which fills their canon names. TEXTS is generated from the JS (scripts/engine-parity/gen-text-data.mjs).
use crate::fx::IndexMap;

/// A text: `{id, name, title, paragraphs}`.
#[derive(Clone, Copy, Debug)]
pub struct Text { pub id: &'static str, pub name: &'static str, pub title: &'static str, pub paragraphs: &'static [&'static str] }

include!("texts_data.rs");

/// A text with its names filled: `{title, paragraphs}`.
#[derive(Clone, Debug, PartialEq)]
pub struct Filled { pub title: String, pub paragraphs: Vec<String> }

/// JS `\w`: ASCII only.
fn is_word(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

/// The `{name}` at the start of `s` (`/\{(\w+)\}/` anchored there): the name and the match's length in bytes.
fn placeholder_at(s: &str) -> Option<(&str, usize)> {
    let rest = s.strip_prefix('{')?;
    let n = rest.find(|c: char| !is_word(c)).unwrap_or(rest.len());
    if n == 0 || !rest[n..].starts_with('}') { return None; }
    Some((&rest[..n], n + 2))
}

/// `/\{\w+\}/.test(s)`
fn has_placeholder(s: &str) -> bool { s.char_indices().any(|(i, c)| c == '{' && placeholder_at(&s[i..]).is_some()) }

/// `s.replace(/\{(\w+)\}/g, (m, k) => names[k] ?? m)`: a name that is absent or null (None) leaves the placeholder.
fn fill(s: &str, names: &IndexMap<String, Option<String>>) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        if let Some((k, len)) = placeholder_at(&s[i..]) {
            match names.get(k) {
                Some(Some(v)) => out.push_str(v),
                _ => out.push_str(&s[i..i + len]),
            }
            i += len;
        } else {
            let c = s[i..].chars().next().unwrap();
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

/// `fillText(text, names)`: the title and paragraphs with their names filled; a paragraph with a name missing is left
/// out, and a title with one is the text's name.
pub fn fill_text(text: &Text, names: &IndexMap<String, Option<String>>) -> Filled {
    fill_text_of(text.name, text.title, text.paragraphs, names)
}

/// `fillText` on a text given by its parts (a text of the caller's own, not one of TEXTS).
pub fn fill_text_of<S: AsRef<str>>(name: &str, title: &str, paragraphs: &[S], names: &IndexMap<String, Option<String>>) -> Filled {
    let title = fill(title, names);
    let paragraphs: Vec<String> = paragraphs.iter().map(|p| fill(p.as_ref(), names)).filter(|p| !has_placeholder(p)).collect();
    if has_placeholder(&title) { return Filled { title: name.to_string(), paragraphs }; }
    Filled { title, paragraphs }
}
