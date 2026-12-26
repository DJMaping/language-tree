//! readNP and its helpers (translate.js 1103-1107, 1500-1780): one noun phrase as the JS builds it, key by key.
use super::data::eng;
use super::lex::*;
use super::re::*;
use super::types::*;
use super::v::*;
use super::words::*;
use crate::jo;
use crate::fx::IndexSet;
use std::cell::RefCell;

/// The words a sentence uses that the lexicon has no meaning for (a JS Set: insertion order).
#[derive(Default, Debug)]
pub struct Miss(pub RefCell<IndexSet<String>>);
impl Miss {
    pub fn add(&self, w: &str) { self.0.borrow_mut().insert(w.to_string()); }
    pub fn items(&self) -> Vec<String> { self.0.borrow().iter().cloned().collect() }
    pub fn merge(&self, other: &Miss) { for m in other.items() { self.add(&m); } }
}

/// `{ det: null, num: null, quant: null, adjs: [], head: null, pron: null, possessor: null, plural: false, and: null, proper: null }`
pub fn np_new() -> Obj {
    jo! { "det": V::Null, "num": V::Null, "quant": V::Null, "adjs": Arr::new(), "head": V::Null, "pron": V::Null, "possessor": V::Null, "plural": false, "and": V::Null, "proper": V::Null }
}
pub fn adjs_push(np: &Obj, g: impl Into<V>) { np.arr("adjs").push(g.into()); }
fn adjs_len(np: &Obj) -> usize { np.arr("adjs").len() }

pub fn no_counts(toks: &[Tok], k: isize) -> bool {
    let n = tk(toks, k + 1);
    if at_boundary(n) { return false; }
    let n = n.unwrap();
    !is_pron(&n.w) && !aux(&n.w) && !in_list(&n.w, &["no", "yes"]) && !(verb_of(&n.w).is_some() && !is_noun(&n.w) && !(test(r"(ing|ed|en)$", &n.w) && is_noun(tw(toks, k + 2)))) && !is_conj(&n.w)
}
pub fn in_np(prev: &str) -> bool {
    !prev.is_empty() && (is_det(prev) || is_prep(prev) || number_glosses(prev).is_some() || is_quant(prev) || (adj_of(prev).is_some() && !is_noun(prev)) || (verb_of(prev).is_some() && !aux(prev)))
}
/// `quality(t)`: a quality before a noun, an adjective or a word English has no meaning for.
pub fn quality_t(t: Option<&Tok>) -> bool {
    let Some(t) = t else { return false };
    test(r"^[a-z]+$", &t.w) && (adj_of(&t.w).is_some() || !english_word(&t.w)) && !is_conj(&t.w) && !is_det(&t.w)
}
pub fn noun_ahead(toks: &[Tok], k: isize) -> bool {
    let mut j = k;
    while let Some(t) = tk(toks, j) {
        if !((quality_t(Some(t)) || (in_list(&t.w, &["and", "or", "but"]) && quality_t(tk(toks, j + 1)))) && !is_noun(&t.w)) { break; }
        j += 1;
    }
    (tk(toks, j).is_some() && is_noun(tw(toks, j))) || (j > k && !english_word(tw(toks, j - 1)))
}
pub fn approx_at(toks: &[Tok], k: isize) -> usize {
    let num = |t: Option<&Tok>| t.map(|t| number_glosses(&t.w).is_some() || t.decimal).unwrap_or(false);
    let year = |k2: isize| test(r"^\d{4}$", tw(toks, k2)) && !tk(toks, k2).unwrap().grouped && !is_noun(tw(toks, k2 + 1)) && number_glosses(tw(toks, k2 + 1)).is_none();
    let w = tw(toks, k);
    if eng().approx.contains_key(w) && num(tk(toks, k + 1)) && !year(k + 1) { return 1; }
    if in_list(w, &["more", "less", "fewer"]) && tw(toks, k + 1) == "than" && num(tk(toks, k + 2)) { return 2; }
    0
}

fn fig(np: &Obj) -> Option<f64> { np.get("figure").num() }
/// JS `np.figure >= x` (null and undefined are no number: false)
fn fig_ge(np: &Obj, x: f64) -> bool { match np.get("figure") { V::N(f) => f >= x, V::Null => 0.0 >= x, _ => false } }
fn fig_lt(np: &Obj, x: f64) -> bool { match np.get("figure") { V::N(f) => f < x, V::Null => 0.0 < x, _ => false } }

/// The token's own relative clause, apposition and phrase aside, carried onto the phrase (`if (toks[i].rel) np.rel = ...`).
fn carry(np: &Obj, t: &Tok, rel: bool, appos: bool, pp: bool) {
    if rel && t.rel.truthy() { np.set("rel", t.rel.clone()); }
    if appos && t.appos.truthy() { np.set("appos", t.appos.clone()); }
    if pp && t.pp_aside.truthy() && np.get("pp").is_nullish() { np.set("pp", t.pp_aside.clone()); }
}

/// `readNP(toks, i, missing, { compound, objectAt })` -> [np, next index]
pub fn read_np(toks: &[Tok], i0: usize, missing: &Miss, compound: bool, object_at: bool) -> (Option<Obj>, usize) {
    let e = eng();
    let start = i0 as isize;
    let mut i = i0 as isize;
    let np = np_new();
    let mut any = false;
    let len = toks.len() as isize;
    let tkw = |k: isize| tw(toks, k).to_string();
    while i < len {
        let t = &toks[i as usize];
        let w_s = t.w.clone();
        let w = w_s.as_str();
        let proper = t.proper;
        let next = tk(toks, i + 1);
        if w == "while" && (np.t("proper") || np.t("head")) && !np.t("det") { break; }
        if in_list(w, &["lie", "lies"]) && np.t("proper") && !np.t("head") && is_prep(tw(toks, i + 1)) { break; }
        if t.after_comma && (t.name || t.proper) && (np.t("head") || np.t("num") || np.t("possessor") || np.t("dem") || np.t("pron")) { break; }
        if w == "the" || w == "a" || w == "an" {
            if np.t("head") || np.t("pron") || np.t("proper") || np.t("unknown") || !np.get("figure").is_nullish() { break; }
            np.set("det", if w == "the" { "def" } else { "indef" }); any = true; i += 1; continue;
        }
        if in_list(w, &["this", "that", "these", "those"]) && !np.t("head") {
            np.set("dem", if w == "this" || w == "these" { "this" } else { "that" });
            if w == "these" || w == "those" { np.set("plural", true); }
            any = true; i += 1; continue;
        }
        if let Some(og) = ordinal_of(w) {
            if !np.t("head") && next.is_some() && (is_noun(&next.unwrap().w) || adj_of(&next.unwrap().w).is_some() || is_quant(&next.unwrap().w)) { adjs_push(&np, og); any = true; i += 1; continue; }
        }
        if let Some(og) = ordinal_of(w) {
            if (np.t("det") || np.t("possessor")) && !np.t("head") { adjs_push(&np, og); carry(&np, t, true, false, false); any = true; i += 1; continue; }
        }
        if w == "only" && (np.t("det") || np.t("possessor")) && !np.t("head") && next.is_some() && (is_noun(&next.unwrap().w) || adj_of(&next.unwrap().w).is_some() || is_quant(&next.unwrap().w) || !english_word(&next.unwrap().w)) {
            adjs_push(&np, adj_of("single").unwrap_or_else(|| "single".into())); any = true; i += 1; continue;
        }
        if w == "final" && (np.t("det") || np.t("quant")) && !np.t("head") && !(next.is_some() && !next.unwrap().name && (is_noun(&next.unwrap().w) || adj_of(&next.unwrap().w).is_some()
            || (verb_of(&next.unwrap().w).map(|v| v.tense == "PRS").unwrap_or(false) && !test(r"s$", &next.unwrap().w) && !aux(&next.unwrap().w)))) {
            adjs_push(&np, adj_of("last").unwrap_or_else(|| "last".into())); np.set("head", "match (game)"); carry(&np, t, true, false, false); any = true; i += 1; continue;
        }
        if in_list(w, &["nothing", "something", "someone"]) && !np.t("head") && !np.t("pron") {
            if w == "someone" { if np.get("quant").is_nullish() { np.set("quant", "some"); } np.set("head", "person"); } else { np.set("head", w); }
            carry(&np, t, true, false, false); any = true; i += 1; continue;
        }
        if in_list(w, &["top", "bottom"]) && !np.t("head") && number_glosses(&tkw(i + 1)).is_some() && is_noun(w) { adjs_push(&np, noun_of(w).unwrap().gloss); any = true; i += 1; continue; }
        let near = approx_at(toks, i);
        if near > 0 && !np.t("head") && !np.t("num") {
            np.set("approx", e.approx.get(w).cloned().unwrap_or_else(|| if w == "more" { "more".into() } else { "less".into() }));
            i += near as isize - 1; any = true; i += 1; continue;
        }
        if t.ordinal && !np.t("head") {
            match w { "1" => adjs_push(&np, "first"), "2" => adjs_push(&np, "second (ordinal)"), "3" => adjs_push(&np, "third"), _ => for g in number_glosses(w).unwrap_or_default() { adjs_push(&np, g) } }
            any = true; i += 1; continue;
        }
        let ng = number_glosses(w);
        if let (Some(ng), false) = (&ng, np.t("head")) {
            if t.grouped { np.set("grouped", true); }
            let parts: Vec<String> = match np.get("numParts") {
                V::A(p) if p.len() > 0 || true => { if np.get("numParts").truthy() && in_list(&ng[0], &["hundred", "thousand", "million", "billion", "trillion"]) { let mut v = p.strs(); v.extend(ng.iter().cloned()); v } else { ng.clone() } }
                _ => ng.clone(),
            };
            np.set("numParts", Arr::of_strs(&parts));
            np.set("num", parts.join(" "));
            np.set("figure", if test(r"^\d+$", w) { V::N(crate::js::str_to_num(w)) } else { V::Null });
            any = true;
            let year_like = np.get("det").st() == "def" && fig_ge(&np, 1000.0) && fig_lt(&np, 2100.0) && !t.grouped && !np.t("quant") && adjs_len(&np) == 0;
            np.set("yearLike", year_like);
            if np.get("num").st() != "one" && !year_like { np.set("plural", true); }
            if tw(toks, i + 1) == "of" && (is_det(tw(toks, i + 2)) || is_pron(tw(toks, i + 2))) {
                let (whole, j) = read_np(toks, (i + 2) as usize, missing, true, false);
                if let Some(wh) = whole {
                    np.set("possessor", wh); i = j as isize - 1;
                    if is_verbish(tk(toks, j as isize)) { i = j as isize; break; }
                }
            }
            i += 1; continue;
        }
        if let Some(mo) = re(r"^month (\d+)$").captures(w) {
            if !np.t("head") && !np.t("pron") {
                np.set("head", "moon"); np.set("month", crate::js::str_to_num(mo.get(1))); any = true;
                if np.t("num") { np.set("day", np.get("numParts")); np.set("num", V::Null); np.set("numParts", V::Null); np.set("plural", false); }
                let nw = tkw(i + 1);
                if let Some(yr) = number_glosses(&nw) { if test(r"^\d+$", &nw) { np.set("year", Arr::of_strs(&yr)); i += 1; } }
                i += 1; continue;
            }
        }
        if is_quant(w) && !np.t("head") && !(w == "no" && !any && !no_counts(toks, i)) {
            if w == "half" && (np.t("det") || adjs_len(&np) > 0) && !np.t("quant") { np.set("head", "half"); any = true; i += 1; continue; }
            np.set("quant", quant_of(w).unwrap().as_str()); any = true;
            if tw(toks, i + 1) == "of" { i += 1; np.set("quantOf", true); }
            i += 1; continue;
        }
        if let Some((gloss, person, kind)) = e.pronouns.get(w) {
            if !np.t("head") && !np.t("pron") {
                if kind == "poss" || (kind == "objposs" && next.is_some() && (is_noun(&next.unwrap().w) || adj_of(&next.unwrap().w).is_some())) {
                    np.set("possessor", jo! { "pron": jo! { "gloss": gloss, "person": person } }); any = true; i += 1; continue;
                }
                if any && !np.t("quantOf") { break; }
                np.set("pron", jo! { "gloss": gloss, "person": person });
                any = true; i += 1;
                break;
            }
        }
        if w == "'s" && (np.t("head") || np.t("proper")) {
            let owner = np.spread();
            np.set("det", V::Null); np.set("num", V::Null); np.set("quant", V::Null); np.set("adjs", Arr::new()); np.set("head", V::Null); np.set("pron", V::Null);
            np.set("possessor", owner); np.set("plural", false); np.set("proper", V::Null);
            i += 1; continue;
        }
        if t.name && fig_ge(&np, 1000.0) && fig_lt(&np, 10000.0) && !np.t("grouped") && !np.t("det") && !np.t("head") && !in_list(w, &["afa", "bfa"]) && !is_unit(w.split(' ').next().unwrap_or("")) { break; }
        if t.name && !np.t("head") && !np.t("pron") && !np.t("proper") {
            np.set("proper", w); any = true; carry(&np, t, true, true, true);
            if let Some(ks) = &t.kinds {
                let last = noun_of(ks.last().unwrap()).unwrap();
                for x in &ks[..ks.len() - 1] { adjs_push(&np, noun_of(x).map(|n| n.gloss).or_else(|| adj_of(x)).unwrap_or_else(|| verb_of(x).unwrap().gloss)); }
                np.set("head", last.gloss.as_str()); if last.plural { np.set("plural", true); }
                let ends_at = |t: Option<&Tok>| at_boundary(t) || { let t = t.unwrap(); aux(&t.w) || is_prep(&t.w) || is_conj(&t.w) || is_verbish(Some(t)) };
                loop {
                    let Some(n1) = tk(toks, i + 1) else { break };
                    if !(!n1.proper && is_noun(&n1.w) && !is_pron(&n1.w) && !aux(&n1.w)
                        && !(verb_of(&n1.w).is_some() && test(r"(s|ed)$", &n1.w) && !noun_of(&n1.w).unwrap().plural) && ends_at(tk(toks, i + 2))) { break; }
                    i += 1;
                    let nn = noun_of(&toks[i as usize].w).unwrap();
                    adjs_push(&np, np.get("head")); np.set("head", nn.gloss.as_str()); np.set("plural", nn.plural);
                }
            }
            i += 1; continue;
        }
        if (e.s.role_words.contains(w) || (test(r"(?:er|or|ist)$", w) && is_noun(w) && verb_of(w).is_none())) && next.map(|n| n.name).unwrap_or(false) && !np.t("pron") && !(np.t("head") && np.t("proper")) {
            if np.t("head") { adjs_push(&np, np.get("head")); np.set("head", V::Null); }
            let n = noun_of(w);
            np.set("head", n.as_ref().map(|n| n.gloss.clone()).unwrap_or_else(|| "player (sport)".into()));
            if n.as_ref().map(|n| n.plural).unwrap_or(false) { np.set("plural", true); }
            if np.t("proper") && np.get("possessor").is_nullish() { np.set("possessor", jo! { "proper": np.get("proper"), "adjs": Arr::new() }); }
            i += 1;
            let ti = &toks[i as usize];
            np.set("proper", ti.w.as_str()); carry(&np, ti, true, true, true); any = true; i += 1; continue;
        }
        let prev_w = tw(toks, i - 1);
        if i == start && (is_prep(prev_w) || (object_at && in_list(tw(toks, i + 1), &[",", "and", "or"]))) && verb_of(w).map(|v| v.tense == "PROG").unwrap_or(false) && !is_noun(w) && !is_noun(tw(toks, i + 1)) {
            if let Some(cn) = converted_noun(w) { let _ = cn; np.set("head", converted_noun(w).unwrap()); any = true; i += 1; continue; }
        }
        if i == start && is_prep(prev_w) && !in_list(prev_w, &["to", "than", "as", "like"]) && !is_conj(prev_w) && verb_of(w).map(|v| v.tense == "PRS").unwrap_or(false) && !test(r"s$", w) && !is_noun(w) && adj_of(w).is_none() && !is_pron(w) && !aux(w)
            && (next.is_none() || at_boundary(next) || is_conj(&next.unwrap().w) || (verb_of(&next.unwrap().w).map(|v| v.tense == "PST").unwrap_or(false) && !is_noun(&next.unwrap().w))) {
            if converted_noun(w).is_some() { np.set("head", converted_noun(w).unwrap()); any = true; i += 1; continue; }
        }
        let adj_sense = match e.adj_senses.get(w) {
            Some(sense) if !np.t("head") && !np.t("pron") && next.is_some() && {
                let nx = &next.unwrap().w;
                (is_noun(nx) || adj_of(nx).is_some() || (test(r"^[a-z]+$", nx) && !english_word(nx))) && !aux(nx)
            } => lex_get(sense).and_then(|v| v.iter().find(|c| c.pos == "adj").cloned()),
            _ => None,
        };
        if let Some(c) = adj_sense { adjs_push(&np, c.gloss); any = true; i += 1; continue; }
        let noun_next = next.is_some() && (is_noun(&next.unwrap().w) || (adj_of(&next.unwrap().w).is_some() && !is_noun(&next.unwrap().w) && (is_noun(&tkw(i + 2)) || tk(toks, i + 2).map(|t| t.proper).unwrap_or(false))));
        let pv = if !np.t("head") && !np.t("pron") && (test(r"(ing|ed|en|wn)$", w) || ((np.t("det") || adjs_len(&np) > 0) && !aux(w) && verb_of(w).map(|v| v.tense == "PST" || v.tense == "PRF").unwrap_or(false)))
            && adj_of(w).is_none() && (!is_noun(w) || (test(r"ing$", w) && noun_next)) && !(np.t("proper") && !np.t("det") && test(r"ed$", w)) { verb_of(w) } else { None };
        if let Some(pv) = &pv {
            if in_list(&pv.tense, &["PROG", "PST", "PRF"]) && noun_next && !verb_of(&next.unwrap().w).map(|v| test(r"PST|PRF", &v.tense)).unwrap_or(false) && !aux(&next.unwrap().w) {
                adjs_push(&np, pv.gloss.as_str()); any = true; i += 1; continue;
            }
        }
        if w == "very" && !np.t("head") && adj_of(&tkw(i + 1)).is_some() { adjs_push(&np, "very"); any = true; i += 1; continue; }
        if !np.t("head") && !np.t("pron") && !np.t("proper") && !np.t("unknown") && test(r"ly$", w) && ly_adverb(w).is_some() && !is_noun(w) && adj_of(w).is_none() && next.is_some()
            && (adj_of(&next.unwrap().w).is_some() || verb_of(&next.unwrap().w).map(|v| in_list(&v.tense, &["PST", "PRF", "PROG"])).unwrap_or(false))
            && (noun_ahead(toks, i + 1) || is_noun(&tkw(i + 2))) {
            adjs_push(&np, ly_adverb(w).unwrap()); any = true; i += 1; continue;
        }
        if in_list(w, &["and", "or", "but"]) && adjs_len(&np) > 0 && !np.t("head") && !np.t("pron") && !np.t("proper") && !np.t("unknown") && quality_t(next) && noun_ahead(toks, i + 1) { i += 1; continue; }
        if adj_of(w).is_some() && !np.t("head") && !(is_noun(w) && !(next.is_some() && (next.unwrap().name || is_noun(&next.unwrap().w) || adj_of(&next.unwrap().w).is_some()))) {
            if let Some(dg) = degree_in(w) { adjs_push(&np, dg.degree); }
            adjs_push(&np, adj_of(w).unwrap());
            if t.rel.truthy() && np.get("rel").is_nullish() { np.set("rel", t.rel.clone()); }
            any = true; i += 1; continue;
        }
        let n = noun_of(w);
        let n2 = next.and_then(|x| noun_of(&x.w));
        let after2 = tk(toks, i + 2);
        let ends = |t: Option<&Tok>| at_boundary(t) || { let t = t.unwrap(); t.after_comma || aux(&t.w) || is_prep(&t.w) || is_conj(&t.w) || (verb_of(&t.w).is_some() && !is_noun(&t.w)) };
        if compound && n.is_some() && !np.t("head") && !np.t("proper") && !n.as_ref().unwrap().plural && test(r"ing$", &tkw(i + 1)) && n2.is_none() && converted_noun(&tkw(i + 1)).is_some() && ends(tk(toks, i + 2)) {
            adjs_push(&np, n.unwrap().gloss); any = true; i += 1; continue;
        }
        if compound && n.is_some() && !np.t("head") && !np.t("proper") && !n.as_ref().unwrap().plural && test(r"ing$", &tkw(i + 1)) && verb_of(&tkw(i + 1)).map(|v| v.tense == "PROG").unwrap_or(false)
            && after2.is_some() && is_noun(&after2.unwrap().w) && ends(tk(toks, i + 3)) {
            adjs_push(&np, n.unwrap().gloss); any = true; i += 1; continue;
        }
        if n.is_some() && !np.t("head") && !np.t("proper") && test(r"^[a-hj-z]$", &tkw(i + 1)) && next.unwrap().proper {
            let nn = n.as_ref().unwrap();
            if after2.is_some() && is_noun(&after2.unwrap().w) && !at_boundary(after2) { adjs_push(&np, nn.gloss.as_str()); }
            else { np.set("head", nn.gloss.as_str()); if nn.plural { np.set("plural", true); } }
            np.set("label", tkw(i + 1).to_uppercase()); i += 1; any = true; i += 1; continue;
        }
        let in_pp = noun_of(&tkw(i + 1)).map(|n| n.plural).unwrap_or(false) && (aux(&tkw(i + 2)) || (is_prep(tw(toks, start - 1))
            && (at_boundary(after2) || ((is_subject_pron(&tkw(i + 2)) || tkw(i + 2) == "it") && is_verbish(tk(toks, i + 3))))));
        let run_ends = |k: isize| -> bool {
            let mut q = k;
            while let Some(tq) = tk(toks, q) {
                if !(!tq.after_comma && (is_noun(&tq.w) || (adj_of(&tq.w).is_some() && verb_of(&tq.w).is_none())) && !is_pron(&tq.w) && !aux(&tq.w) && !tq.proper) { break; }
                q += 1;
            }
            q > k + 1 && is_noun(tw(toks, q - 1)) && (tk(toks, q).is_none() || ends(tk(toks, q)) || tk(toks, q - 1).unwrap().rel.truthy())
                && !(k..q - 1).any(|z| noun_of(tw(toks, z)).map(|nn| nn.plural).unwrap_or(false) && adj_of(tw(toks, z)).is_none())
        };
        if compound && n.is_some() && !np.t("head") && !n.as_ref().unwrap().plural && next.is_some() && test(r"^[a-z][a-z-]*[a-z]$", &tkw(i + 1)) && !english_word(&tkw(i + 1)) && is_noun(&tkw(i + 2))
            && (ends(tk(toks, i + 3)) || tk(toks, i + 2).unwrap().rel.truthy()) {
            adjs_push(&np, n.unwrap().gloss); any = true; i += 1; continue;
        }
        let verb_later = |k: isize| -> bool {
            let mut q = k;
            while let Some(tq) = tk(toks, q) {
                if at_boundary(Some(tq)) || is_conj(&tq.w) { break; }
                if aux(&tq.w) || (verb_of(&tq.w).map(|v| v.tense == "PST" || v.tense == "PRF").unwrap_or(false) && !is_noun(&tq.w)) { return true; }
                q += 1;
            }
            false
        };
        if compound && n.is_some() && !np.t("head") && tw(toks, i + 1) == "back" && (tk(toks, i + 2).is_none() || at_boundary(after2) || is_prep(&tkw(i + 2)) || is_conj(&tkw(i + 2))) {
            let nn = n.unwrap();
            np.set("head", nn.gloss.as_str()); if nn.plural { np.set("plural", true); }
            carry(&np, t, true, false, false);
            i += 1; any = true; break;
        }
        if compound && n.is_some() && !np.t("head") && !n.as_ref().unwrap().plural && n2.is_some() && !next.unwrap().after_comma && !is_pron(&next.unwrap().w)
            && !(verb_of(&next.unwrap().w).is_some() && (!is_noun(&next.unwrap().w) || (test(r"(s|ed)$", &next.unwrap().w) && !in_pp && !(object_at && i == start && test(r"s$", &next.unwrap().w)) && !(test(r"s$", &next.unwrap().w) && verb_later(i + 2)))))
            && (ends(after2) || in_pp || (is_noun(&after2.unwrap().w) && !is_pron(&after2.unwrap().w) && !(verb_of(&after2.unwrap().w).is_some() && test(r"(s|ed)$", &after2.unwrap().w) && !noun_of(&after2.unwrap().w).map(|x| x.plural).unwrap_or(false)) && !n2.as_ref().unwrap().plural && ends(tk(toks, i + 3))) || run_ends(i + 1)) {
            adjs_push(&np, n.unwrap().gloss); any = true; i += 1; continue;
        }
        if n.is_some() && !np.t("head") && np.t("proper")
            && (verb_of(w).is_none() || (((adjs_len(&np) > 0 || np.t("det") || (test(r"(?:an|ese|ish)$", np.get("proper").st()) && !test(r"ing$", w))) && !test(r"(s|ed)$", w) && (is_verbish(next) || at_boundary(next) || is_prep(tw(toks, i + 1)) || is_pron(tw(toks, i + 1))))
                || (!test(r"(s|ed)$", w) && verb_of(&tkw(i + 1)).map(|v| v.tense == "PST" || v.tense == "PRF").unwrap_or(false) && !is_noun(&tkw(i + 1))))) {
            let nn = n.unwrap();
            np.set("head", nn.gloss.as_str()); if nn.plural { np.set("plural", true); }
            carry(&np, t, true, true, true);
            any = true; i += 1; continue;
        }
        if n.is_some() && !np.t("head") && !np.t("proper") {
            let nn = n.unwrap();
            np.set("head", nn.gloss.as_str()); if nn.plural { np.set("plural", true); } any = true;
            carry(&np, t, true, true, true);
            if tw(toks, i + 1) == "of" && tk(toks, i + 2).is_some() {
                let w2 = tkw(i + 2);
                let v2 = verb_of(&w2);
                let cond = !(v2.is_some() && !is_noun(&w2) && !(test(r"(ed|ing|en)$", &w2) && is_noun(&tkw(i + 3))))
                    || (v2.as_ref().map(|v| v.tense == "PROG").unwrap_or(false) && converted_noun(&w2).is_some() && !is_noun(&tkw(i + 3)));
                if cond {
                    let (owner, j) = read_np(toks, (i + 2) as usize, missing, true, false);
                    if let Some(o) = owner {
                        if np.t("possessor") { if np.get("pp").is_nullish() { np.set("pp", jo! { "prep": "of", "np": o }); } } else { np.set("possessor", o); }
                        i = j as isize - 1;
                    }
                }
            }
            i += 1; continue;
        }
        if !np.t("head") && !np.t("pron") && !(np.t("unknown") && test(r"[^s]s$", np.get("unknown").st())) && (np.t("det") || np.t("possessor") || adjs_len(&np) > 0 || np.t("dem") || np.t("quant"))
            && !(np.t("dem") && !np.t("det") && !np.t("possessor") && adjs_len(&np) == 0 && !np.t("quant")) && !is_noun(w) && !aux(w) && converted_noun(w).is_some() {
            np.set("head", converted_noun(w).unwrap()); carry(&np, t, true, false, false); any = true; i += 1; continue;
        }
        if t.score && any && !np.t("head") && next.is_some() && is_noun(&next.unwrap().w) { np.set("score", w); i += 1; continue; }
        if t.score && any { break; }
        if proper && !np.t("head") && !np.t("pron") && !np.t("proper") {
            np.set("proper", t.w.as_str()); np.set("head", V::Null); any = true; carry(&np, t, true, true, true); i += 1; continue;
        }
        if !np.t("head") && !np.t("pron") && !np.t("proper") && test(r"^[a-z][a-z-]*[a-z]$", w) && verb_of(w).is_none() && !is_prep(w) && !time_word(w) && !is_conj(w) && !is_wh(w) && !is_interj(w) && !in_list(w, &["not", "to"]) && !aux(w)
            && (any || next.is_none() || verb_of(&tkw(i + 1)).is_some() || is_prep(&tkw(i + 1)) || (i == start && is_prep(prev_w))
                || (i == start && prev_w == "and" && (next.is_none() || in_list(&tkw(i + 1), &[".", "!", "?"])))
                || (is_noun(&tkw(i + 1)) && verb_of(&tkw(i + 1)).is_none() && !test(r"ly$", w))) {
            missing.add(w); any = true;
            let mut k = i + 1;
            while let Some(tk_) = tk(toks, k) {
                let ok = (test(r"^[a-z]+$", &tk_.w) && !is_noun(&tk_.w) && verb_of(&tk_.w).is_none() && !is_prep(&tk_.w) && !is_conj(&tk_.w) && !aux(&tk_.w) && !is_det(&tk_.w))
                    || (in_list(&tk_.w, &["and", "or", "but"]) && quality_t(tk(toks, k + 1)));
                if !ok { break; }
                k += 1;
            }
            if tk(toks, k).is_some() && is_noun(&tkw(k)) && k > i { adjs_push(&np, w); i += 1; continue; }
            if np.t("unknown") { adjs_push(&np, np.get("unknown")); }
            np.set("head", V::Null); np.set("unknown", w); carry(&np, t, true, false, false);
            i += 1; continue;
        }
        break;
    }
    if !any { return (None, i as usize); }
    let adjs = np.arr("adjs").items();
    if np.get("det").st() == "def" && !adjs.is_empty() && !np.t("head") && !np.t("pron") && !np.t("proper") && !np.t("unknown") && e.s.people_adjs.contains(adjs[adjs.len() - 1].st())
        && !(adjs.len() >= 2 && in_list(adjs[adjs.len() - 2].st(), &["most", "more"])) { np.set("head", "people"); np.set("plural", true); }
    if np.t("yearLike") && np.t("head") && !np.t("pron") && !np.t("proper") { np.set("year", np.get("numParts")); np.set("num", V::Null); np.set("numParts", V::Null); np.set("figure", V::Null); }
    np.del("yearLike");
    if (fig_ge(&np, 1000.0) || (fig_ge(&np, 100.0) && is_prep(tw(toks, start - 1)))) && fig_lt(&np, 10000.0) && !np.t("grouped") && !np.t("head") && !np.t("pron") && !np.t("proper") && !np.t("unknown") {
        np.set("year", np.get("numParts")); np.set("num", V::Null); np.set("numParts", V::Null); np.set("head", "year"); np.set("plural", false);
    }
    let _ = fig;
    let last_noun = |k: isize| is_noun(tw(toks, k)) && (tk(toks, k + 1).is_none() || in_list(tw(toks, k + 1), &[".", "!", "?", ",", "and", "or"]) || in_list(tw(toks, k + 1), &["is", "are", "was", "were"]));
    let cw = tw(toks, i).to_string();
    if in_list(&cw, &["and", "or"]) && np.t("head") && test(r"ing$", &tkw(i + 1)) && verb_of(&tkw(i + 1)).map(|v| v.tense == "PROG").unwrap_or(false) && !is_noun(&tkw(i + 1)) && converted_noun(&tkw(i + 1)).is_some()
        && (aux(&tkw(i + 2)) || at_boundary(tk(toks, i + 2)) || is_prep(&tkw(i + 2))) {
        np.set("and", jo! { "det": V::Null, "num": V::Null, "quant": V::Null, "adjs": Arr::new(), "head": converted_noun(&tkw(i + 1)).unwrap(), "pron": V::Null, "possessor": V::Null, "plural": false, "and": V::Null, "proper": V::Null });
        if cw == "or" { np.set("andLink", "or"); }
        return (Some(np), (i + 2) as usize);
    }
    if in_list(&cw, &["and", "or"]) && tk(toks, i + 1).is_some() && (verb_of(&tkw(i + 1)).is_none() || last_noun(i + 1) || (quality_t(tk(toks, i + 1)) && noun_ahead(toks, i + 1))) {
        let (other, j) = read_np(toks, (i + 1) as usize, missing, true, false);
        if let Some(o) = other {
            if cw == "and" || o.t("head") || o.t("pron") || o.t("proper") || o.t("unknown") || o.t("num") {
                np.set("and", o); if cw == "or" { np.set("andLink", "or"); }
                return (Some(np), j);
            }
        }
    }
    (Some(np), i as usize)
}
