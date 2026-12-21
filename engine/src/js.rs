//! JavaScript semantics the port needs to reproduce exactly: UTF-16 strings, number formatting, sorting, key order,
//! JSON.stringify, localeCompare. See engine/README.md for the traps these exist for.
use indexmap::IndexMap;
use serde_json::Value;
use std::cmp::Ordering;

// ---------------------------------------------------------------------------------------------------------------
// Strings are UTF-16 in JS
// ---------------------------------------------------------------------------------------------------------------

/// `s.length`: UTF-16 code units (a tie bar or a combining mark is one unit, an astral character two).
pub fn len16(s: &str) -> usize { s.encode_utf16().count() }

/// The UTF-16 code units of `s`.
pub fn to16(s: &str) -> Vec<u16> { s.encode_utf16().collect() }

/// Code units back to a string. A lone surrogate (a slice through an astral character) becomes U+FFFD, which JS
/// would keep: avoid slicing astral text by unit offsets.
pub fn from16(u: &[u16]) -> String { String::from_utf16_lossy(u) }

/// Resolve a relative index as `slice` does: negative counts from the end, clamped to [0, len].
fn rel(i: isize, len: usize) -> usize {
    if i < 0 { (len as isize + i).max(0) as usize } else { (i as usize).min(len) }
}

/// `s.slice(start, end)` in code units (`end` None = to the end; negatives count from the end).
pub fn slice16(s: &str, start: isize, end: Option<isize>) -> String {
    if s.is_ascii() {
        let n = s.len();
        let (a, b) = (rel(start, n), end.map_or(n, |e| rel(e, n)));
        return if a < b { s[a..b].to_string() } else { String::new() };
    }
    let u = to16(s);
    let n = u.len();
    let (a, b) = (rel(start, n), end.map_or(n, |e| rel(e, n)));
    if a < b { from16(&u[a..b]) } else { String::new() }
}

/// `s.substring(a, b)`: negatives are 0, and the two are swapped if a > b.
pub fn substring16(s: &str, a: isize, b: Option<isize>) -> String {
    let n = len16(s);
    let c = |i: isize| i.max(0).min(n as isize) as usize;
    let (mut x, mut y) = (c(a), b.map_or(n, c));
    if x > y { std::mem::swap(&mut x, &mut y); }
    slice16(s, x as isize, Some(y as isize))
}

/// `s.charCodeAt(i)` (None for NaN's out of range).
pub fn char_code_at(s: &str, i: usize) -> Option<u16> { s.encode_utf16().nth(i) }

/// `s[i]` / `s.charAt(i)`: one code unit as a string ("" out of range).
pub fn char_at16(s: &str, i: usize) -> String { char_code_at(s, i).map(|c| from16(&[c])).unwrap_or_default() }

/// `s.indexOf(needle, from)` in code units, -1 if absent.
pub fn index_of16(s: &str, needle: &str, from: usize) -> isize {
    let (h, n) = (to16(s), to16(needle));
    let from = from.min(h.len());
    if n.is_empty() { return from as isize; }
    if n.len() > h.len() { return -1; }
    (from..=h.len() - n.len()).find(|&i| h[i..i + n.len()] == n[..]).map_or(-1, |i| i as isize)
}

/// `s.split('')`: one string per code unit (NOT per character: `[...s]` / `Array.from(s)` is [`code_points`]).
pub fn split_units(s: &str) -> Vec<String> { s.encode_utf16().map(|c| from16(&[c])).collect() }

/// `[...s]` / `Array.from(s)`: one string per code point (a combining mark is its own element).
pub fn code_points(s: &str) -> Vec<String> { s.chars().map(|c| c.to_string()).collect() }

/// JS WhiteSpace + LineTerminator (what `trim` and `\s` remove): not quite Rust's `char::is_whitespace`
/// (JS has U+FEFF and lacks U+0085).
pub fn is_js_space(c: char) -> bool {
    matches!(c, '\u{9}' | '\u{A}' | '\u{B}' | '\u{C}' | '\u{D}' | ' ' | '\u{A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}'
        | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}' | '\u{FEFF}')
}

/// `s.trim()`.
pub fn trim(s: &str) -> &str { s.trim_matches(is_js_space) }

/// Compare strings as JS `<` and the default sort do: by UTF-16 code units. (Rust's `str` order is by code point,
/// which differs when an astral character meets U+E000..U+FFFF.)
pub fn cmp16(a: &str, b: &str) -> Ordering {
    if a.is_ascii() && b.is_ascii() { return a.cmp(b); }
    a.encode_utf16().cmp(b.encode_utf16())
}

// ---------------------------------------------------------------------------------------------------------------
// Numbers
// ---------------------------------------------------------------------------------------------------------------

/// `String(x)` / template interpolation of a number: shortest round-trip digits in JS's layout
/// (exponent from 1e21 up and below 1e-6, "1e+21", "-0" is "0").
pub fn num_to_string(x: f64) -> String {
    if x.is_nan() { return "NaN".into(); }
    if x == 0.0 { return "0".into(); }
    if x.is_infinite() { return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() }; }
    if x < 0.0 { return format!("-{}", num_to_string(-x)); }
    // Rust's {:e} gives the shortest round-trip digits: "d.ddde-7"
    let (digits, n) = shortest_digits(x);
    let k = digits.len() as i32;
    if k <= n && n <= 21 {
        format!("{}{}", digits, "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{}", "0".repeat((-n) as usize), digits)
    } else {
        let e = n - 1;
        let sign = if e < 0 { '-' } else { '+' };
        if k == 1 { format!("{}e{}{}", digits, sign, e.abs()) } else { format!("{}.{}e{}{}", &digits[..1], &digits[1..], sign, e.abs()) }
    }
}

/// The shortest digits that read back as x (positive, finite), and n with x ≈ 0.digits × 10^n. Rust's {:e} finds the
/// shortest length, but when x lies exactly halfway between two shortest candidates it takes the upper one, and V8
/// takes the one with an even last digit ("1267699418053516.2", not ".3"): 67 of 200,000 fuzzed numbers did.
fn shortest_digits(x: f64) -> (String, i32) {
    let e = format!("{:e}", x);
    let (mant, exp) = e.split_once('e').unwrap();
    let mut d: Vec<u8> = mant.bytes().filter(|c| *c != b'.').map(|b| b - b'0').collect();
    let mut n = exp.parse::<i32>().unwrap() + 1;
    let last = *d.last().unwrap();
    if d.len() >= 2 && last % 2 == 1 {
        // the exact value's significant digits and magnitude
        let ex = format!("{:.1074}", x);
        let (ip, fp) = ex.split_once('.').unwrap();
        let all: Vec<u8> = ip.bytes().chain(fp.bytes()).map(|b| b - b'0').collect();
        let lead = all.iter().position(|&b| b != 0).unwrap();
        let mag = ip.len() as i32 - lead as i32;
        let mut sig = all[lead..].to_vec();
        while sig.last() == Some(&0) { sig.pop(); }
        let mut up = d.clone(); up.push(5);              // exactly between d and d+1
        let mut down = d.clone(); *down.last_mut().unwrap() -= 1; down.push(5); // between d-1 and d
        if mag == n && sig == up {
            let mut i = d.len();
            loop {
                if i == 0 { d.insert(0, 1); n += 1; break; }
                i -= 1;
                if d[i] == 9 { d[i] = 0; } else { d[i] += 1; break; }
            }
        } else if mag == n && sig == down {
            *d.last_mut().unwrap() -= 1;
        }
        while d.len() > 1 && d.last() == Some(&0) { d.pop(); }
    }
    (d.iter().map(|b| (b + b'0') as char).collect(), n)
}

/// `x.toFixed(f)`: the exact decimal value rounded half UP (JS picks the larger n on a tie; Rust's `{:.2}` rounds
/// half to even, so `(0.125).toFixed(2)` is "0.13" here and "0.12" from format!).
pub fn to_fixed(x: f64, f: usize) -> String {
    if x.is_nan() { return "NaN".into(); }
    if x.abs() >= 1e21 { return num_to_string(x); }
    let neg = x < 0.0;
    // every finite double's exact decimal expansion fits in 1074 fractional digits
    let exact = format!("{:.1074}", x.abs());
    let (int, frac) = exact.split_once('.').unwrap();
    let mut digits: Vec<u8> = int.bytes().chain(frac.bytes().take(f)).map(|b| b - b'0').collect();
    let round_up = frac.as_bytes().get(f).map_or(false, |&d| d >= b'5');
    if round_up {
        let mut i = digits.len();
        loop {
            if i == 0 { digits.insert(0, 1); break; }
            i -= 1;
            if digits[i] == 9 { digits[i] = 0; } else { digits[i] += 1; break; }
        }
    }
    let s: String = digits.iter().map(|d| (d + b'0') as char).collect();
    let (ip, fp) = s.split_at(s.len() - f);
    let body = if f == 0 { ip.to_string() } else { format!("{}.{}", ip, fp) };
    if neg { format!("-{}", body) } else { body }
}

/// `Number(s)` for the strings the engine converts (decimal, with JS whitespace trimmed; "" is 0; else NaN).
/// Hex/octal/binary literals and "Infinity" are handled; numeric separators are not (JS rejects them too).
pub fn str_to_num(s: &str) -> f64 {
    let t = trim(s);
    if t.is_empty() { return 0.0; }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    for (p, r) in [("0x", 16), ("0X", 16), ("0o", 8), ("0O", 8), ("0b", 2), ("0B", 2)] {
        if let Some(d) = t.strip_prefix(p) {
            return if !d.is_empty() && d.chars().all(|c| c.is_digit(r)) { d.chars().fold(0.0, |a, c| a * r as f64 + c.to_digit(r).unwrap() as f64) } else { f64::NAN };
        }
    }
    let ok = t.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'));
    if !ok || t.contains("inf") { return f64::NAN; }
    t.parse::<f64>().unwrap_or(f64::NAN)
}

/// What `String(v)` gives for a value used as a derive() part or a template piece.
pub trait JsStr {
    fn js_str(&self) -> String;
}
impl JsStr for str { fn js_str(&self) -> String { self.to_string() } }
impl JsStr for &str { fn js_str(&self) -> String { self.to_string() } }
impl JsStr for String { fn js_str(&self) -> String { self.clone() } }
impl JsStr for f64 { fn js_str(&self) -> String { num_to_string(*self) } }
impl JsStr for bool { fn js_str(&self) -> String { self.to_string() } }
macro_rules! js_str_int { ($($t:ty),*) => { $(impl JsStr for $t { fn js_str(&self) -> String { self.to_string() } })* } }
js_str_int!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);
impl<T: JsStr> JsStr for Option<T> {
    /// None is `undefined` (String(undefined) is "undefined"; a null would be "null": use Value for that).
    fn js_str(&self) -> String { self.as_ref().map_or("undefined".into(), |v| v.js_str()) }
}
impl JsStr for Value {
    fn js_str(&self) -> String {
        match self {
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Number(n) => num_to_string(n.as_f64().unwrap()),
            Value::String(s) => s.clone(),
            Value::Array(a) => a.iter().map(|v| if v.is_null() { String::new() } else { v.js_str() }).collect::<Vec<_>>().join(","),
            Value::Object(_) => "[object Object]".into(),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Sorting
// ---------------------------------------------------------------------------------------------------------------

/// The default `Array.prototype.sort()` (no comparator) on strings: by UTF-16 code units, stable.
pub fn sort_default(v: &mut [String]) { v.sort_by(|a, b| cmp16(a, b)); }

/// The default sort on numbers: JS compares them AS STRINGS (`[10, 9, 1].sort()` is [1, 10, 9]).
pub fn sort_default_nums(v: &mut [f64]) { v.sort_by(|a, b| cmp16(&num_to_string(*a), &num_to_string(*b))); }

/// A JS comparator result (`a - b`, `x || y` chains) as an Ordering: negative is Less, positive Greater,
/// 0 and NaN Equal (V8 treats NaN as 0). With `sort_by` (stable, like V8's TimSort) a consistent comparator gives
/// exactly V8's order.
pub fn ord(c: f64) -> Ordering { if c < 0.0 { Ordering::Less } else if c > 0.0 { Ordering::Greater } else { Ordering::Equal } }

/// `a || b` on comparator numbers (0 and NaN are falsy).
pub fn or_cmp(a: f64, b: impl FnOnce() -> f64) -> f64 { if a != 0.0 && !a.is_nan() { a } else { b() } }

// ---------------------------------------------------------------------------------------------------------------
// localeCompare
// ---------------------------------------------------------------------------------------------------------------

const L1: [u8; 128] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    6, 12, 16, 28, 38, 29, 27, 15, 17, 18, 24, 32, 9, 8, 14, 25, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 11, 10, 33, 34, 35, 13,
    23, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 19, 26, 20, 31, 7,
    30, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 21, 36, 22, 37, 0,
];
const L3: [u8; 128] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0,
];

/// `a.localeCompare(b)` where V8 can answer it without ICU: both strings made only of the ASCII characters its fast
/// path weighs (letters, digits, punctuation, space; src/objects/intl-objects.cc TryFastCompareStrings). Letters
/// compare case-insensitively first ("a" < "B" < "b"), punctuation sorts before digits before letters. None when
/// either string has anything else; [`locale_cmp`] then asks ICU.
pub fn locale_compare_ascii(a: &str, b: &str) -> Option<Ordering> {
    let (x, y) = (a.as_bytes(), b.as_bytes());
    let ok = |c: u8| c < 128 && L1[c as usize] != 0;
    if !x.iter().all(|&c| ok(c)) || !y.iter().all(|&c| ok(c)) { return None; }
    let n = x.len().min(y.len());
    let mut l3 = Ordering::Equal;
    for i in 0..n {
        let (l, r) = (x[i] as usize, y[i] as usize);
        match L1[l].cmp(&L1[r]) { Ordering::Equal => {}, o => return Some(o) }
        if l != r && l3 == Ordering::Equal { l3 = L3[l].cmp(&L3[r]); }
    }
    match x.len().cmp(&y.len()) { Ordering::Equal => Some(l3), o => Some(o) }
}

/// `a.localeCompare(b)` as an Ordering: the ASCII fast path above, else ICU's root collation through ICU4X
/// (icu_collator with its compiled CLDR data; Node's default locale here is en-GB, which tailors nothing in root).
/// Fuzzed against Node (ICU 78): 100,000 IPA pairs and 100,000 ASCII pairs, 0 differ.
pub fn locale_cmp(a: &str, b: &str) -> Ordering {
    if let Some(o) = locale_compare_ascii(a, b) { return o; }
    use icu_collator::{options::CollatorOptions, Collator, CollatorBorrowed};
    static C: std::sync::OnceLock<CollatorBorrowed<'static>> = std::sync::OnceLock::new();
    C.get_or_init(|| Collator::try_new(Default::default(), CollatorOptions::default()).expect("root collator")).compare(a, b)
}

/// localeCompare as a comparator number (-1, 0, 1).
pub fn locale_compare(a: &str, b: &str) -> f64 {
    match locale_cmp(a, b) { Ordering::Less => -1.0, Ordering::Greater => 1.0, Ordering::Equal => 0.0 }
}

// ---------------------------------------------------------------------------------------------------------------
// Objects: key order
// ---------------------------------------------------------------------------------------------------------------

/// An insertion-ordered map, as a JS `Map` (any keys, pure insertion order) or the string part of an object.
pub type JsMap<K, V> = IndexMap<K, V>;

/// Whether a property key is an array index ("0", "17"; not "017", "-1", "1.5", or 2^32-1 and up). Such keys are
/// enumerated FIRST, in ascending numeric order, by Object.keys / for-in / JSON.stringify / spread, whatever their
/// insertion order. A JS `Map` does not do this.
pub fn is_array_index(k: &str) -> bool {
    if k.is_empty() || k.len() > 10 || !k.bytes().all(|b| b.is_ascii_digit()) { return false; }
    if k.len() > 1 && k.starts_with('0') { return false; }
    k.parse::<u64>().map_or(false, |n| n < 4294967295)
}

/// The order `Object.keys` gives for keys inserted in this order: array indices ascending, then the rest as inserted.
pub fn object_key_order<'a, I: IntoIterator<Item = &'a str>>(keys: I) -> Vec<&'a str> {
    let all: Vec<&str> = keys.into_iter().collect();
    let mut idx: Vec<&str> = all.iter().copied().filter(|k| is_array_index(k)).collect();
    idx.sort_by_key(|k| k.parse::<u64>().unwrap());
    idx.extend(all.iter().copied().filter(|k| !is_array_index(k)));
    idx
}

// ---------------------------------------------------------------------------------------------------------------
// JSON.stringify
// ---------------------------------------------------------------------------------------------------------------

/// `JSON.stringify(v)` for a serde_json Value: numbers as `String(x)` (5, not 5.0; 1e+21), object keys in JS order
/// (array indices first), strings escaped as JS does. Write every JSON the port produces through this, never
/// `serde_json::to_string` (which writes "5.0" for an f64 5).
pub fn stringify(v: &Value) -> String {
    let mut s = String::new();
    write_json(&mut s, v, None, 0);
    s
}

/// `JSON.stringify(v, null, indent)`.
pub fn stringify_pretty(v: &Value, indent: usize) -> String {
    let mut s = String::new();
    write_json(&mut s, v, Some(indent), 0);
    s
}

/// A serde value (any Serialize) as JSON.stringify would write the JS object it stands for.
pub fn stringify_ser<T: serde::Serialize>(v: &T) -> String { stringify(&serde_json::to_value(v).expect("serialize")) }

pub fn quote(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_json(out: &mut String, v: &Value, indent: Option<usize>, depth: usize) {
    let nl = |out: &mut String, d: usize| if let Some(n) = indent { out.push('\n'); out.push_str(&" ".repeat(n * d)); };
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() { out.push_str(&i.to_string()) }
            else if let Some(u) = n.as_u64() { out.push_str(&u.to_string()) }
            else { let f = n.as_f64().unwrap(); out.push_str(&if f.is_finite() { num_to_string(f) } else { "null".into() }) }
        }
        Value::String(s) => quote(out, s),
        Value::Array(a) => {
            if a.is_empty() { out.push_str("[]"); return; }
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 { out.push(','); }
                nl(out, depth + 1);
                write_json(out, x, indent, depth + 1);
            }
            nl(out, depth);
            out.push(']');
        }
        Value::Object(m) => {
            if m.is_empty() { out.push_str("{}"); return; }
            out.push('{');
            for (i, k) in object_key_order(m.keys().map(|k| k.as_str())).into_iter().enumerate() {
                if i > 0 { out.push(','); }
                nl(out, depth + 1);
                quote(out, k);
                out.push(':');
                if indent.is_some() { out.push(' '); }
                write_json(out, &m[k], indent, depth + 1);
            }
            nl(out, depth);
            out.push('}');
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// serde helpers for JS shapes
// ---------------------------------------------------------------------------------------------------------------

/// A JS `Map` exported as `[...map]` (an array of [key, value] pairs, the parity exporters' convention), kept in
/// insertion order. Use with `#[serde(with = "crate::js::map_entries")]` on an `IndexMap<K, V>`.
pub mod map_entries {
    use indexmap::IndexMap;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::hash::Hash;
    pub fn serialize<K: Serialize, V: Serialize, S: Serializer>(m: &IndexMap<K, V>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(m.iter())
    }
    pub fn deserialize<'de, K: Deserialize<'de> + Eq + Hash, V: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<IndexMap<K, V>, D::Error> {
        let v: Vec<(K, V)> = Vec::deserialize(d)?;
        Ok(v.into_iter().collect())
    }
}

/// [`map_entries`] for a Map that may be absent: None is no key at all, Some(empty) is `[]`. Use with
/// `#[serde(default, skip_serializing_if = "Option::is_none", with = "crate::js::opt_map_entries")]`.
pub mod opt_map_entries {
    use indexmap::IndexMap;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::hash::Hash;
    pub fn serialize<K: Serialize, V: Serialize, S: Serializer>(m: &Option<IndexMap<K, V>>, s: S) -> Result<S::Ok, S::Error> {
        match m { Some(m) => s.collect_seq(m.iter()), None => s.serialize_none() }
    }
    pub fn deserialize<'de, K: Deserialize<'de> + Eq + Hash, V: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Option<IndexMap<K, V>>, D::Error> {
        let v: Option<Vec<(K, V)>> = Option::deserialize(d)?;
        Ok(v.map(|v| v.into_iter().collect()))
    }
}

/// An f64 that JSON.stringify wrote as null because it was NaN (or ±Infinity): reads null as NaN, writes NaN as null.
pub mod nan_null {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(x: &f64, s: S) -> Result<S::Ok, S::Error> {
        if x.is_finite() { s.serialize_f64(*x) } else { s.serialize_none() }
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
        Ok(Option::<f64>::deserialize(d)?.unwrap_or(f64::NAN))
    }
}

/// A key that may be absent, null, or a value: `Option<Option<T>>` (None = absent, Some(None) = null). Use with
/// `#[serde(default, skip_serializing_if = "Option::is_none", with = "absent_null")]`.
pub mod absent_null {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    pub fn serialize<T: Serialize, S: Serializer>(x: &Option<Option<T>>, s: S) -> Result<S::Ok, S::Error> {
        match x { Some(Some(v)) => v.serialize(s), _ => s.serialize_none() }
    }
    pub fn deserialize<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Option<Option<T>>, D::Error> {
        Ok(Some(Option::<T>::deserialize(d)?))
    }
}

/// A JSON value whose key may be absent or present (null included): `Option<Value>`, None = absent, Some(Null) =
/// null. Use with `#[serde(default, skip_serializing_if = "Option::is_none", with = "crate::js::present")]`.
pub mod present {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use serde_json::Value;
    pub fn serialize<S: Serializer>(x: &Option<Value>, s: S) -> Result<S::Ok, S::Error> {
        match x { Some(v) => v.serialize(s), None => s.serialize_none() }
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Value>, D::Error> { Value::deserialize(d).map(Some) }
}

// ---------------------------------------------------------------------------------------------------------------
// Key order of a struct read from JS
// ---------------------------------------------------------------------------------------------------------------

/// The key order an object was read in, where it is not the order its Rust struct writes (Lastnu's built entries
/// list theirs otherwise). None for the struct's own order. Writing puts the keys back in it, and any key it does not
/// name after them, as a JS spread `{...e, k}` keeps the old keys' places and appends new ones. Never part of
/// equality: two objects with the same keys and values are equal whatever their order.
#[derive(Clone, Debug, Default)]
pub struct KeyOrder(pub Option<std::sync::Arc<[String]>>);
impl PartialEq for KeyOrder { fn eq(&self, _: &Self) -> bool { true } }

impl KeyOrder {
    /// The order of `keys` if it is not the canonical one: `fields` (the struct's own keys, in the order it writes
    /// them) in that relative order, before any other key (which a flattened `rest` takes in insertion order).
    pub fn of<'a>(keys: impl Iterator<Item = &'a String> + Clone, fields: &[&str]) -> KeyOrder {
        let (mut last, mut rest_seen) = (0usize, false);
        let mut canonical = true;
        for k in keys.clone() {
            match fields.iter().position(|f| f == k) {
                Some(i) => { if i < last || rest_seen { canonical = false; break; } last = i; }
                None => rest_seen = true,
            }
        }
        if canonical { KeyOrder(None) } else { KeyOrder(Some(keys.cloned().collect::<Vec<_>>().into())) }
    }
    /// `v` (an object written in the struct's own order) with its keys put back in this order.
    pub fn apply(&self, v: Value) -> Value {
        let Some(order) = &self.0 else { return v };
        let Value::Object(mut m) = v else { return v };
        let mut out = serde_json::Map::new();
        for k in order.iter() { if let Some(x) = m.shift_remove(k) { out.insert(k.clone(), x); } }
        for (k, x) in std::mem::take(&mut m) { out.insert(k, x); }
        Value::Object(out)
    }
}

/// A quick hash for maps kept inside the engine (never iterated where order shows): FxHash's multiply and rotate.
#[derive(Clone, Copy, Default)]
pub struct FxHasher(u64);
impl std::hash::Hasher for FxHasher {
    fn finish(&self) -> u64 { self.0 ^ (self.0 >> 29) }
    fn write(&mut self, bytes: &[u8]) {
        let mut c = bytes.chunks_exact(8);
        for b in &mut c { self.write_u64(u64::from_le_bytes(b.try_into().unwrap())); }
        let r = c.remainder();
        if !r.is_empty() { let mut b = [0u8; 8]; b[..r.len()].copy_from_slice(r); self.write_u64(u64::from_le_bytes(b)); }
    }
    fn write_u8(&mut self, x: u8) { self.write_u64(x as u64) }
    fn write_u16(&mut self, x: u16) { self.write_u64(x as u64) }
    fn write_u32(&mut self, x: u32) { self.write_u64(x as u64) }
    fn write_u64(&mut self, x: u64) { self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x517cc1b727220a95); }
    fn write_usize(&mut self, x: usize) { self.write_u64(x as u64) }
}
pub type FxBuild = std::hash::BuildHasherDefault<FxHasher>;
pub type FxMap<K, V> = std::collections::HashMap<K, V, FxBuild>;
