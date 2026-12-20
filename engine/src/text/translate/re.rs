//! (from translator/src/util.rs) Small helpers that make Rust read like the JavaScript it is ported from:
//! JS-flavoured regular expressions (ASCII \b \w \d, lookbehind where the
//! engine has it), replace-with-callback, and JS-like string tests.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

pub enum Re {
    P(regex::Regex),
    F(fancy_regex::Regex),
}

pub struct Caps<'a> {
    pub s: &'a str,
    pub g: Vec<Option<(usize, usize)>>,
}

impl<'a> Caps<'a> {
    /// A group's text, "" where it did not take part (JS undefined).
    pub fn get(&self, i: usize) -> &'a str {
        match self.g.get(i).copied().flatten() { Some((a, b)) => &self.s[a..b], None => "" }
    }
    /// JS truthiness of a group: took part and not empty.
    pub fn has(&self, i: usize) -> bool { !self.get(i).is_empty() }
    pub fn start(&self) -> usize { self.g[0].unwrap().0 }
    pub fn end(&self) -> usize { self.g[0].unwrap().1 }
    pub fn whole(&self) -> &'a str { self.get(0) }
    pub fn before(&self) -> &'a str { &self.s[..self.start()] }
    pub fn after(&self) -> &'a str { &self.s[self.end()..] }
}

impl Re {
    pub fn captures_all<'a>(&self, s: &'a str) -> Vec<Caps<'a>> {
        match self {
            Re::P(r) => r.captures_iter(s).map(|c| Caps { s, g: (0..c.len()).map(|i| c.get(i).map(|m| (m.start(), m.end()))).collect() }).collect(),
            Re::F(r) => r.captures_iter(s).filter_map(|c| c.ok()).map(|c| Caps { s, g: (0..c.len()).map(|i| c.get(i).map(|m| (m.start(), m.end()))).collect() }).collect(),
        }
    }
    pub fn captures<'a>(&self, s: &'a str) -> Option<Caps<'a>> {
        match self {
            Re::P(r) => r.captures(s).map(|c| Caps { s, g: (0..c.len()).map(|i| c.get(i).map(|m| (m.start(), m.end()))).collect() }),
            Re::F(r) => r.captures(s).ok().flatten().map(|c| Caps { s, g: (0..c.len()).map(|i| c.get(i).map(|m| (m.start(), m.end()))).collect() }),
        }
    }
    /// The first match at or after `from`.
    pub fn captures_from<'a>(&self, s: &'a str, from: usize) -> Option<Caps<'a>> {
        match self {
            Re::P(r) => r.captures_at(s, from).map(|c| Caps { s, g: (0..c.len()).map(|i| c.get(i).map(|m| (m.start(), m.end()))).collect() }),
            Re::F(r) => r.captures_from_pos(s, from).ok().flatten().map(|c| Caps { s, g: (0..c.len()).map(|i| c.get(i).map(|m| (m.start(), m.end()))).collect() }),
        }
    }
    pub fn is_match(&self, s: &str) -> bool {
        match self { Re::P(r) => r.is_match(s), Re::F(r) => r.is_match(s).unwrap_or(false) }
    }
}

const JS_SPACE: &str = r"\t\n\x0B\x0C\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}";
/// Translate a JavaScript pattern: ASCII \d \w \b, `(?<name>` is not used.
fn translate(p: &str, fancy: bool) -> String {
    let b: Vec<char> = p.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    let mut in_class = false;
    while i < b.len() {
        let c = b[i];
        if c == '\\' && i + 1 < b.len() {
            let n = b[i + 1];
            match n {
                'd' => out.push_str(if in_class { "0-9" } else { "[0-9]" }),
                's' => out.push_str(if in_class { JS_SPACE } else { concat!('[', r"\t\n\x0B\x0C\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}", ']') }),
                'S' if !in_class => out.push_str(concat!("[^", r"\t\n\x0B\x0C\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}", ']')),
                'w' => out.push_str(if in_class { "A-Za-z0-9_" } else { "[A-Za-z0-9_]" }),
                'b' if !in_class => out.push_str(if fancy { r"(?:(?<![A-Za-z0-9_])(?=[A-Za-z0-9_])|(?<=[A-Za-z0-9_])(?![A-Za-z0-9_]))" } else { r"(?-u:\b)" }),
                'u' if i + 5 < b.len() + 0 && b[i + 2..i + 6].iter().all(|x| x.is_ascii_hexdigit()) => {
                    out.push_str("\\x{"); for k in 0..4 { out.push(b[i + 2 + k]); } out.push('}'); i += 6; continue;
                }
                _ => { out.push(c); out.push(n); }
            }
            i += 2;
            continue;
        }
        if c == '.' && !in_class { out.push_str(r"[^\n\r\x{2028}\x{2029}]"); i += 1; continue; }
        if c == '[' && !in_class { in_class = true; }
        else if c == ']' && in_class { in_class = false; }
        out.push(c);
        i += 1;
    }
    out
}

thread_local! {
    static CACHE: RefCell<HashMap<String, Rc<Re>>> = RefCell::new(HashMap::new());
}

/// A cached regular expression from a JS pattern.
pub fn re(p: &str) -> Rc<Re> {
    CACHE.with(|c| {
        if let Some(r) = c.borrow().get(p) { return r.clone(); }
        let plain = translate(p, false);
        let r = match regex::Regex::new(&plain) {
            Ok(r) => Re::P(r),
            Err(_) => Re::F(fancy_regex::Regex::new(&translate(p, true)).unwrap_or_else(|e| panic!("bad regex {p}: {e}"))),
        };
        let r = Rc::new(r);
        c.borrow_mut().insert(p.to_string(), r.clone());
        r
    })
}
/// The same, case-insensitive (JS flag i).
pub fn rei(p: &str) -> Rc<Re> { re(&format!("(?i){p}")) }

pub fn test(p: &str, s: &str) -> bool { re(p).is_match(s) }
pub fn testi(p: &str, s: &str) -> bool { rei(p).is_match(s) }

/// JS String.replace with a function, global or first match only.
pub fn replace_with<F: FnMut(&Caps) -> String>(r: &Re, s: &str, global: bool, mut f: F) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    let mut last = 0;
    let all = if global { r.captures_all(s) } else { r.captures(s).into_iter().collect() };
    for c in all {
        let (a, b) = (c.start(), c.end());
        out.push_str(&s[last..a]);
        out.push_str(&f(&c));
        last = b;
    }
    out.push_str(&s[last..]);
    out
}
/// replace(/re/g, 'literal') where `lit` may use $1..$9 and $& like JS.
pub fn replace_lit(r: &Re, s: &str, global: bool, lit: &str) -> String {
    replace_with(r, s, global, |c| expand(lit, c))
}
pub fn expand(lit: &str, c: &Caps) -> String {
    let b: Vec<char> = lit.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] == '$' && i + 1 < b.len() {
            let n = b[i + 1];
            if n.is_ascii_digit() { out.push_str(c.get(n as usize - '0' as usize)); i += 2; continue; }
            if n == '&' { out.push_str(c.get(0)); i += 2; continue; }
            if n == '$' { out.push('$'); i += 2; continue; }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}
/// Shorthands: global replace with a pattern string and a literal.
pub fn rl(s: &str, pat: &str, lit: &str) -> String { replace_lit(&re(pat), s, true, lit) }
pub fn rli(s: &str, pat: &str, lit: &str) -> String { replace_lit(&rei(pat), s, true, lit) }
pub fn rl1(s: &str, pat: &str, lit: &str) -> String { replace_lit(&re(pat), s, false, lit) }
pub fn rf<F: FnMut(&Caps) -> String>(s: &str, pat: &str, f: F) -> String { replace_with(&re(pat), s, true, f) }
pub fn rfi<F: FnMut(&Caps) -> String>(s: &str, pat: &str, f: F) -> String { replace_with(&rei(pat), s, true, f) }
pub fn rf1<F: FnMut(&Caps) -> String>(s: &str, pat: &str, f: F) -> String { replace_with(&re(pat), s, false, f) }

pub fn ends(w: &str, suf: &str) -> bool { w.ends_with(suf) }
pub fn cap_first(s: &str) -> String {
    let mut it = s.chars();
    match it.next() { Some(c) => c.to_uppercase().collect::<String>() + it.as_str(), None => String::new() }
}
/// JS capitalised(): each word's first letter upper-cased (letters only, after start or whitespace).
pub fn capitalised(w: &str) -> String {
    rf(w, r"(^|\s)(\p{L})", |c| format!("{}{}", c.get(1), c.get(2).to_uppercase()))
}
pub fn last_char(s: &str) -> Option<char> { s.chars().last() }
/// JS slice(0, -n) on characters.
pub fn chop(s: &str, n: usize) -> String { let c: Vec<char> = s.chars().collect(); c[..c.len().saturating_sub(n)].iter().collect() }
pub fn rli1(s: &str, pat: &str, lit: &str) -> String { replace_lit(&rei(pat), s, false, lit) }
fn is_wordc(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }
/// JS lookbehind `(?<!\b(?:w1|w2|...))` / `(?<=\bw )`: the text ends with the word, which starts at a word boundary.
pub fn ends_word_in(before: &str, words: &[&str]) -> bool {
    words.iter().any(|w| before.ends_with(w) && { let rest = &before[..before.len() - w.len()]; rest.chars().last().map(|c| !is_wordc(c)).unwrap_or(true) })
}
/// `(?<!\b(?:w1|w2) )` : the text ends with "word ".
pub fn prev_word_in(before: &str, words: &[&str]) -> bool {
    words.iter().any(|w| { let suf = format!("{w} "); before.ends_with(&suf) && { let rest = &before[..before.len() - suf.len()]; rest.chars().last().map(|c| !is_wordc(c)).unwrap_or(true) } })
}
