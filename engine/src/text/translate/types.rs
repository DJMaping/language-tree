//! A token of the sentence (translate.js's `{ w, proper, name, ... }` objects): spread and changed as values, so a
//! plain struct; what a token carries of the analysis (a relative clause, an apposition) is the shared object itself.
use super::v::V;

#[derive(Clone, Debug, Default)]
pub struct Tok {
    pub w: String,
    pub proper: bool,
    pub name: bool,
    pub ordinal: bool,
    pub score: bool,
    pub decimal: bool,
    pub grouped: bool,
    pub after_comma: bool,
    pub comp: bool,
    pub participle: bool,
    pub ends: bool,
    pub float: Option<String>,
    /// tok.rel, tok.appos, tok.ppAside: the analysis's objects (V::U where unset)
    pub rel: V,
    pub appos: V,
    pub pp_aside: V,
    pub kinds: Option<Vec<String>>,
}
impl Tok {
    pub fn word(w: &str) -> Tok { Tok { w: w.to_string(), ..Default::default() } }
}
