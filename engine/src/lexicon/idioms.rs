//! js/engine/lexicon/idioms.js: sayings, how a language talks about character and feeling through the body.
//! A family keeps one seat of feeling and one picture per meaning, drawn from its seed; a language now and then
//! takes another attested picture. The SAYINGS table is generated from the JS (idioms_data.rs).
pub use super::idioms_data::SAYINGS;
use crate::derive;
use crate::types::{truthy, Entry};

pub const SEATS: [&str; 4] = ["heart", "liver", "belly", "head"];

/// One saying: `{meaning, literal, words, seat}`.
#[derive(Clone, Debug)]
pub struct Saying<'a> { pub meaning: &'static str, pub literal: String, pub words: [&'a Entry; 2], pub seat: &'static str }

fn live<'a>(entries: &'a [Entry], g: &str) -> Option<&'a Entry> {
    let ok = |e: &&Entry| e.gloss == g && !e.retired() && !truthy(e.get("paradigm"));
    entries.iter().find(|e| ok(e) && e.core).or_else(|| entries.iter().find(ok))
}

/// `/^(SOV|OSV|OVS)$/`
fn verb_last(order: &str) -> bool { matches!(order, "SOV" | "OSV" | "OVS") }

/// The language's sayings. `family_key` keys the family's seat and pictures, `lang_key` a language's own
/// departures; `adjective` and `order` are `state.syntax?.adjective` and `state.syntax?.order`.
pub fn sayings_of<'a>(entries: &'a [Entry], adjective: Option<&str>, order: Option<&str>, family_key: &str, lang_key: &str) -> (&'static str, Vec<Saying<'a>>) {
    let seat = SEATS[derive!(family_key, "sayings", "seat").int(0, SEATS.len() as i64 - 1) as usize];
    let adj_first = adjective == Some("AdjN");
    let verb_first = !verb_last(order.filter(|o| !o.is_empty()).unwrap_or("SVO"));
    let mut out = Vec::new();
    for &(meaning, pictures) in SAYINGS {
        let n = pictures.len() as i64;
        let mut k = derive!(family_key, "sayings", meaning).int(0, n - 1);
        if n > 1 && derive!(lang_key, "sayings", meaning).bool(0.2) { k = (k + 1 + derive!(lang_key, "sayings", meaning, "which").int(0, n - 2)) % n; }
        let pic: Vec<&'static str> = pictures[k as usize].iter().map(|g| if *g == "SEAT" { seat } else { *g }).collect();
        let verb = pic[0] == "v";
        let (a, b) = if verb { (pic[1], pic[2]) } else { (pic[0], pic[1]) };
        let (Some(ea), Some(eb)) = (live(entries, a), live(entries, b)) else { continue };
        let words = if verb { if verb_first { [ea, eb] } else { [eb, ea] } } else if adj_first { [ea, eb] } else { [eb, ea] };
        out.push(Saying { meaning, literal: if verb { format!("{} the {}", a, b) } else { format!("{} {}", a, b) }, words, seat });
    }
    (seat, out)
}
