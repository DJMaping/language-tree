//! readClause and readClauseBody (translate.js 1782-2241): one clause as the JS builds it, key by key.
use super::data::eng;
use super::lex::*;
use super::np::*;
use super::rel::noun_command;
use super::re::*;
use super::types::*;
use super::v::*;
use super::words::*;
use crate::jo;

pub const MAKES_INTO: &[&str] = &["make", "makes", "made", "making", "call", "calls", "called", "calling", "name", "names", "named", "naming", "elect", "elects", "elected", "crown", "crowned", "consider", "considers", "considered",
    "judge", "judged", "deem", "deemed", "declare", "declared", "appoint", "appointed", "rank", "ranks", "ranked", "ranking", "placing"];
pub fn makes_into(w: &str) -> bool { in_list(w, MAKES_INTO) }

/// `{ det: null, ..., head, ... }`: a bare noun phrase with only its head.
pub fn head_np(head: impl Into<V>, plural: bool) -> Obj {
    jo! { "det": V::Null, "num": V::Null, "quant": V::Null, "adjs": Arr::new(), "head": head.into(), "pron": V::Null, "possessor": V::Null, "plural": plural, "and": V::Null, "proper": V::Null }
}
fn sv(c: &Obj, k: &str) -> String { c.get(k).st().to_string() }
fn copular(c: &Obj) -> bool { eng().s.copular.contains(c.get("verb").st()) && c.get("verb").as_str().is_some() }
fn set_has(set: &crate::fx::HashSet<String>, v: &V) -> bool { v.as_str().map(|s| set.contains(s)).unwrap_or(false) }
/// `c.modal ? c.complement : c.verb`
fn main_verb(c: &Obj) -> V { if c.t("modal") { c.get("complement") } else { c.get("verb") } }
fn verb_form(c: &Obj) -> String { c.get("verbForm").st().to_string() }

/// `readClause(toks, missing, sentenceQuestion)`
pub fn read_clause(toks: &[Tok], missing: &Miss, sq: bool) -> Obj {
    let float = toks.iter().find(|t| t.float.is_some()).and_then(|t| t.float.clone());
    let c = read_clause_body(toks, missing, sq);
    let np = c.get("surfaceSubject").or_else(|| c.get("subject"));
    if let (Some(f), Some(np)) = (float, np.obj()) { if !np.t("quant") { np.set("quant", f); } }
    c
}

fn is_aux_w(w: &str) -> bool { in_list(w, &["do", "does", "did", "will", "shall", "can", "could", "should", "ought", "may", "must", "would", "am", "is", "are", "was", "were", "have", "has", "had"]) }
fn be_form(a: &str) -> bool { in_list(a, &["am", "is", "are", "was", "were", "be", "been", "being"]) }

pub fn read_clause_body(toks: &[Tok], missing: &Miss, sq: bool) -> Obj {
    let e = eng();
    let c = jo! { "link": V::Null, "subject": V::Null, "object": V::Null, "recipient": V::Null, "predicate": V::Null, "obliques": Arr::new(), "adverbs": Arr::new(), "verb": V::Null, "tense": "PRS", "neg": false, "question": false, "wh": V::Null, "imperative": false, "interjections": Arr::new(), "complement": V::Null };
    let adverbs = c.arr("adverbs");
    let obliques = c.arr("obliques");
    let interjections = c.arr("interjections");
    let mut i: isize = 0;
    let tkw = |k: isize| tw(toks, k).to_string();
    let w0 = tkw(0);
    let link_here = || -> bool {
        if !is_prep(&w0) || toks[0].participle || (is_prep(&tkw(1)) && tkw(1) != "of") { return true; }
        let (np, j) = read_np(toks, 1, &Miss::default(), true, false);
        let mut k = j as isize;
        while let Some(t) = tk(toks, k) { if test(r"ly$", &t.w) && ly_adverb(&t.w).is_some() && !is_noun(&t.w) { k += 1; } else { break; } }
        if np.is_some() && is_verbish(tk(toks, k)) { return true; }
        let mut n: isize = 1;
        while let Some(t) = tk(toks, n) { if t.proper || t.name || in_list(&t.w, &[",", "and"]) { n += 1; } else { break; } }
        n > 3 && is_verbish(tk(toks, n)) && !is_noun(&tkw(n))
    };
    if tk(toks, 1).is_some() && !is_conj(&w0) && (adv_of(&w0).is_some() || ly_adverb(&w0).is_some()) && !is_noun(&w0) && adj_of(&w0).is_none() && is_conj(&tkw(1)) && !is_prep(&tkw(1)) && !in_list(&tkw(1), &["and", "or", "but"]) {
        adverbs.push(adv_of(&w0).or_else(|| ly_adverb(&w0)).unwrap()); c.set("link", tkw(1)); i = 2;
    } else if tk(toks, 0).is_some() && is_conj(&w0) && link_here() && !(sq && is_wh(&w0) && aux(&tkw(1))) { c.set("link", w0.as_str()); c.set("participle", toks[0].participle); i = 1; }
    else if tk(toks, 0).map(|t| t.comp).unwrap_or(false) { c.set("link", "that"); c.set("comp", true); i = 1; }
    while let Some(t) = tk(toks, i) {
        if !(is_interj(&t.w) && !(t.w == "no" && no_counts(toks, i))) { break; }
        interjections.push(interj_of(&t.w).unwrap().as_str()); i += 1;
        if tw(toks, i) == "and" && is_interj(tw(toks, i + 1)) { i += 1; }
    }
    if tw(toks, i) == "let us" {
        c.set("hortative", true); i += 1;
        c.set("subject", jo! { "det": V::Null, "num": V::Null, "quant": V::Null, "adjs": Arr::new(), "head": V::Null, "pron": jo! { "gloss": "we", "person": "1PL", "inclusive": true }, "possessor": V::Null, "plural": false, "and": V::Null, "proper": V::Null });
    } else if ((tw(toks, i) == "let" && !in_list(c.get("link").st(), &["and", "but", "or", "then"])) || (tw(toks, i) == "may" && !sq)) && tk(toks, i + 1).is_some() {
        let (np, j) = read_np(toks, (i + 1) as usize, missing, true, false);
        if let Some(np) = np { if tk(toks, j as isize).is_some() && verb_of(&toks[j].w).is_some() { c.set("mood", if tw(toks, i) == "let" { "JUSS" } else { "OPT" }); c.set("subject", np); i = j as isize; } }
    }
    {
        let from = (i.max(0) as usize).min(toks.len());
        let rest: Vec<Tok> = toks[from..].iter().filter(|t| !in_list(&t.w, &[".", "!", "?", ","]) && !(is_interj(&t.w) && !is_noun(&t.w))).cloned().collect();
        let v0 = if !rest.is_empty() { verb_of(&rest[0].w) } else { None };
        if !rest.is_empty() && !c.t("link") && (v0.is_none() || test(r"\(v\)$", &v0.as_ref().unwrap().gloss)) && is_noun(&rest[0].w) {
            let (np, j) = read_np(&rest, 0, &Miss::default(), true, false);
            if let Some(np) = np {
                if j >= rest.len() && (np.t("head") || np.t("and")) {
                    for t in &toks[from..] { if is_interj(&t.w) && !is_noun(&t.w) { interjections.push(interj_of(&t.w).unwrap().as_str()); } }
                    c.set("subject", read_np(&rest, 0, missing, true, false).0);
                    c.set("utterance", true);
                    return c;
                }
            }
        }
    }
    let mut auxes: Vec<String> = vec![];
    loop {
        let w = tkw(i);
        if tk(toks, i).is_none() || w.is_empty() || c.t("wh") { break; }
        if time_word(&w) && !(w == "there" && (is_aux_w(&tkw(i + 1)) || e.s.there_verbs.contains(&tkw(i + 1)))) { adverbs.push(w.as_str()); i += 1; continue; }
        if let Some(a) = adv_of(&w) { adverbs.push(a); i += 1; continue; }
        if ly_adverb(&w).is_some() && !is_noun(&w) && adj_of(&w).is_none() && verb_of(&tkw(i + 1)).is_some() { adverbs.push(ly_adverb(&w).unwrap()); i += 1; continue; }
        if is_prep(&w) && (w != "to" || is_det(&tkw(i + 1))) && tk(toks, i + 1).is_some() && approx_at(toks, i) == 0 {
            let (np, j) = read_np(toks, (i + 1) as usize, missing, true, false);
            if let Some(np) = np { obliques.push(jo! { "prep": w.as_str(), "np": np }); i = j as isize; continue; }
        }
        let tn = |x: &str| noun_of(x).map(|n| e.s.time_nouns.contains(&n.gloss)).unwrap_or(false);
        if e.s.time_lead.contains(&w) || number_glosses(&w).is_some() || (in_list(&w, &["a", "an"]) && tn(&tkw(i + 1)) && in_list(&tkw(i + 2), &["ago", "later", "earlier"]))
            || (tn(&w) && in_list(&tkw(i + 1), &["ago", "later", "earlier"])) {
            let (np, j) = read_np(toks, i as usize, missing, true, false);
            if let Some(np) = np {
                let jj = j as isize;
                if set_has(&e.s.time_nouns, &np.get("head")) && tk(toks, jj).is_some() && verb_of(&tkw(jj)).is_none() && !is_aux_w(&tkw(jj)) {
                    let ago = tkw(jj) == "ago";
                    obliques.push(jo! { "prep": if ago { "before" } else { "at" }, "np": np }); i = if ago { jj + 1 } else { jj }; continue;
                }
            }
        }
        break;
    }
    let nobl = obliques.len() > 0;
    let where_first = (nobl || in_list(&tkw(i), &["outside", "inside", "nearby", "above", "below", "beyond", "behind", "here"])) && e.s.there_verbs.contains(&tkw(i + if nobl { 0 } else { 1 }))
        && is_det(&tkw(i + if nobl { 1 } else { 2 })) && !c.t("subject") && !sq;
    if where_first && !nobl { let w = tkw(i); adverbs.push(adv_of(&w).or_else(|| adj_of(&w)).unwrap_or(w)); i += 1; }
    if (tkw(i) == "there" || where_first) && e.s.there_verbs.contains(&tkw(i + if where_first { 0 } else { 1 })) && !sq {
        if where_first { i -= 1; }
        let (np, j) = read_np(toks, (i + 2) as usize, missing, true, false);
        if let Some(np) = np {
            if (np.t("head") || np.t("proper") || np.t("unknown")) && !np.t("pron") {
                let v = verb_of(&tkw(i + 1)).unwrap();
                c.set("subject", np); c.set("verb", v.gloss.as_str()); c.set("verbForm", tkw(i + 1)); c.set("tense", v.tense.as_str()); if !where_first { adverbs.push("there"); } c.set("thereVerb", true);
                i = j as isize;
            }
        }
    }
    if tkw(i) == "there" && is_aux_w(&tkw(i + 1)) && !sq {
        let cop = tkw(i + 1);
        let mut k = i + 2;
        let mut pre: Vec<String> = vec![];
        while tk(toks, k).is_some() && in_list(&tkw(k), &["once", "still", "also", "always", "never", "often", "now", "then", "only", "already", "sometimes"]) && tk(toks, k + 1).is_some() && !aux(&tkw(k + 1)) { pre.push(tkw(k)); k += 1; }
        let (np, j) = read_np(toks, k as usize, missing, true, false);
        if let Some(np) = np {
            for a in &pre { adverbs.push(adv_of(a).unwrap_or_else(|| a.clone())); }
            c.set("subject", np); c.set("verb", "be"); c.set("existential", true);
            c.set("tense", if in_list(&cop, &["was", "were"]) { "PST" } else if cop == "will" { "FUT" } else { "PRS" }); i = j as isize;
        }
    }
    if !c.t("verb") && tkw(i) == "how" && in_list(&tkw(i + 1), &["many", "much"]) {
        let (np, j) = read_np(toks, (i + 1) as usize, missing, true, false);
        if let Some(np) = np { np.set("howMany", true); c.set("wh", "how"); c.set("whNP", np); i = j as isize; }
    }
    if !c.t("verb") && !c.t("wh") && in_list(&tkw(i), &["whose", "which", "what"]) && tk(toks, i + 1).is_some() && (is_noun(&tkw(i + 1)) || adj_of(&tkw(i + 1)).is_some()) && !aux(&tkw(i + 1)) {
        let (np, j) = read_np(toks, (i + 1) as usize, missing, true, false);
        if let Some(np) = np {
            if np.t("head") || np.t("proper") {
                if tkw(i) == "whose" { np.set("possessor", jo! { "det": V::Null, "num": V::Null, "quant": V::Null, "adjs": Arr::new(), "head": "who", "pron": V::Null, "possessor": V::Null, "plural": false, "and": V::Null, "proper": V::Null, "relPronoun": true }); }
                else { np.set("whDet", tkw(i)); }
                c.set("wh", e.wh.get(&tkw(i)).cloned().unwrap_or_else(|| "who".into())); c.set("whNP", np); i = j as isize;
            }
        }
    }
    if !c.t("verb") && !c.t("wh") && tkw(i) == "how" && adj_of(&tkw(i + 1)).is_some() && is_aux_w(&tkw(i + 2)) { c.set("wh", "how"); c.set("whAdj", adj_of(&tkw(i + 1)).unwrap()); i += 2; }
    if !c.t("verb") && !c.t("wh") && tk(toks, i).is_some() && is_wh(&tkw(i)) { c.set("wh", e.wh.get(&tkw(i)).unwrap().as_str()); i += 1; }
    let mut inverted = false;
    if !c.t("verb") && tk(toks, i).is_some() && is_aux_w(&tkw(i)) && (sq || c.t("wh")) { auxes.push(tkw(i)); i += 1; c.set("question", !c.t("wh")); inverted = true; }
    if tkw(i) == "not" { c.set("neg", true); i += 1; }
    while !c.t("subject") && tk(toks, i).is_some() && test(r"ly$", &tkw(i)) && !is_noun(&tkw(i)) && (ly_adverb(&tkw(i)).is_some() || !english_word(&tkw(i)))
        && ((is_verbish(tk(toks, i + 1)) && !is_noun(&tkw(i + 1))) || tk(toks, i + 1).map(|t| t.after_comma).unwrap_or(false) || tkw(i + 1) == "to") {
        if let Some(a) = ly_adverb(&tkw(i)) { adverbs.push(a); } else { missing.add(&tkw(i)); }
        i += 1;
    }
    let verb_next = tk(toks, i + 1).is_some() && (verb_of(&tkw(i + 1)).is_some() || is_aux_w(&tkw(i + 1)) || {
        if !is_prep(&tkw(i + 1)) || !is_noun(&tkw(i)) { false } else {
            let (pp, j) = read_np(toks, (i + 2) as usize, &Miss::default(), true, false);
            pp.is_some() && is_verbish(tk(toks, j as isize))
        }
    });
    let command_noun = !c.t("subject") && !c.t("wh") && auxes.is_empty() && noun_command(toks, i);
    if !c.t("subject") && !c.t("wh") && auxes.is_empty() && test(r"ing$", &tkw(i)) && verb_of(&tkw(i)).map(|v| v.tense == "PROG").unwrap_or(false)
        && toks[((i + 1) as usize).min(toks.len())..].iter().any(|t| in_list(&t.w, &["is", "was"])) && converted_noun(&tkw(i)).is_some() {
        let subj = head_np(converted_noun(&tkw(i)).unwrap(), false);
        c.set("subject", subj.clone()); i += 1;
        if tk(toks, i).is_some() && !is_prep(&tkw(i)) && !aux(&tkw(i)) {
            let (what, j) = read_np(toks, i as usize, missing, false, false);
            if let Some(what) = what { if (what.t("head") || what.t("proper") || what.t("pron")) && in_list(&tkw(j as isize), &["is", "was"]) { subj.set("possessor", what); i = j as isize; } }
        }
    }
    if !c.t("subject") && !c.t("wh") && auxes.is_empty() && tk(toks, i).is_some() && !is_noun(&tkw(i)) && verb_of(&tkw(i)).map(|v| v.tense == "PRS").unwrap_or(false) && in_list(&tkw(i + 1), &["was", "is", "were", "are"])
        && !test(r"s$", &tkw(i)) && converted_noun(&tkw(i)).is_some() && !sq {
        c.set("subject", head_np(converted_noun(&tkw(i)).unwrap(), false)); i += 1;
    }
    if !c.t("subject") && !c.t("wh") && auxes.is_empty() && tk(toks, i).is_some() && !is_noun(&tkw(i)) && verb_of(&tkw(i)).map(|v| v.tense == "PRS").unwrap_or(false) && is_prep(&tkw(i + 1)) && converted_noun(&tkw(i)).is_some() {
        let (pp, j) = read_np(toks, (i + 2) as usize, &Miss::default(), true, false);
        let jj = j as isize;
        if pp.is_some() && (aux(&tkw(jj)) || (verb_of(&tkw(jj)).map(|v| v.tense == "PST").unwrap_or(false) && !is_noun(&tkw(jj)) && test(r"[^s]s$", &tkw(i)))) {
            c.set("subject", head_np(converted_noun(&tkw(i)).unwrap(), test(r"[^s]s$", &tkw(i)))); i += 1;
        }
    }
    let mut q_end = i + 1;
    while tk(toks, q_end).is_some() && adj_of(&tkw(q_end)).is_some() && !is_noun(&tkw(q_end)) { q_end += 1; }
    let ing_quality = !c.t("subject") && (!c.t("wh") || in_list(&tkw(i - 1), &["where", "when"])) && auxes.is_empty() && test(r"ing$", &tkw(i)) && verb_of(&tkw(i)).map(|v| v.tense == "PROG").unwrap_or(false)
        && is_noun(&tkw(q_end)) && toks[((q_end + 1) as usize).min(toks.len())..].iter().any(|t| is_verbish(Some(t)))
        && (!toks[i as usize].after_comma || toks[((i + 2) as usize).min(toks.len())..].iter().any(|t| aux(&t.w)));
    let sense_quality = !c.t("subject") && auxes.is_empty() && e.adj_senses.contains_key(&tkw(i)) && toks[((i + 2).max(0) as usize).min(toks.len())..].iter().any(|t| aux(&t.w));
    let pair_subject = !c.t("subject") && !c.t("wh") && auxes.is_empty() && is_noun(&tkw(i)) && in_list(&tkw(i + 1), &["and", "or"]) && is_noun(&tkw(i + 2)) && in_list(&tkw(i + 3), &["are", "were"]);
    if !c.t("subject") && !c.t("existential") && (!command_noun || pair_subject) && tk(toks, i).is_some()
        && (verb_of(&tkw(i)).is_none() || is_pron(&tkw(i)) || (is_noun(&tkw(i)) && verb_next) || ing_quality || sense_quality || pair_subject) {
        let (mut np, mut j) = read_np(toks, i as usize, missing, true, false);
        if np.is_some() && inverted && in_list(&auxes[0], &["do", "does", "did", "will", "would", "can", "could", "shall", "should", "may", "might", "must"]) && !is_verbish(tk(toks, j as isize)) && j as isize - 1 > i
            && verb_of(&tkw(j as isize - 1)).map(|v| v.tense == "PRS").unwrap_or(false) {
            let (bare, j2) = read_np(toks, i as usize, &Miss::default(), false, false);
            if bare.is_some() && j2 < j && verb_of(&tkw(j2 as isize)).is_some() { np = bare; j = j2; }
        }
        if let Some(np) = np { c.set("subject", np); i = j as isize; }
    }
    if let Some(subj) = c.o("subject") {
        if !subj.t("pron") && tk(toks, i).is_some() && is_prep(&tkw(i)) {
            let mut pps: Vec<(String, Obj, usize, usize)> = vec![];
            let mut j = i;
            while tk(toks, j).is_some() && is_prep(&tkw(j)) && !(tkw(j) == "to" && verb_of(&tkw(j + 1)).is_some() && !is_noun(&tkw(j + 1))) {
                let (pp, j2) = read_np(toks, (j + 1) as usize, &Miss::default(), true, false);
                let Some(pp) = pp else { break };
                pps.push((tkw(j), pp, (j + 1) as usize, j2)); j = j2 as isize;
            }
            if !pps.is_empty() && (is_verbish(tk(toks, j)) || tkw(j) == "not") {
                for p in &pps { read_np(toks, p.2, missing, true, false); }
                subj.set("pp", jo! { "prep": pps[0].0.as_str(), "np": pps[0].1.clone() });
                for k in 1..pps.len() { if pps[k - 1].1.get("pp").is_nullish() { pps[k - 1].1.set("pp", jo! { "prep": pps[k].0.as_str(), "np": pps[k].1.clone() }); } }
                i = j;
            }
        }
    }
    let be_aux = |k: isize| in_list(&tkw(k), &["be", "been", "being"]) && (verb_of(&tkw(k + 1)).is_some() || converted_ing(&tkw(k + 1))) && !is_aux_w(&tkw(k + 1)) && !in_list(&tkw(k + 1), &["be", "been", "being"]);
    let very_quality = |k: isize| tkw(k) == "very" && adj_of(&tkw(k + 1)).is_some();
    let ly_between = |k: isize, auxes: &Vec<String>| (!auxes.is_empty() || (c.t("subject") && (!is_noun(&tkw(k + 1)) || verb_of(&tkw(k + 1)).map(|v| v.tense == "PST").unwrap_or(false))))
        && ((ly_adverb(&tkw(k)).is_some() && adj_of(&tkw(k)).is_none()) || (test(r"[a-z]{4}ly$", &tkw(k)) && adj_of(&tkw(k)).is_some() && adj_of(&crate::js::slice16(&tkw(k), 0, Some(-2))).is_none() && auxes.is_empty()))
        && !is_noun(&tkw(k)) && verb_of(&tkw(k + 1)).is_some();
    let ly_unknown = |k: isize| test(r"^[a-z]+ly$", &tkw(k)) && !english_word(&tkw(k)) && is_verbish(tk(toks, k + 1));
    let has_thing = |k: isize| in_list(&tkw(k), &["has", "have", "had"]) && test(r"ing$", &tkw(k + 1)) && !in_list(&tkw(k + 1), &["being", "been"]) && noun_ahead(toks, k + 2) && is_noun(&tkw(k + 2));
    let going_to = |k: isize| tkw(k) == "going" && tkw(k + 1) == "to" && verb_of(&tkw(k + 2)).is_some() && !is_det(&tkw(k + 2));
    while tk(toks, i).is_some() && !has_thing(i) && (is_aux_w(&tkw(i)) || be_aux(i) || tkw(i) == "not" || (time_word(&tkw(i)) && !very_quality(i)) || adv_of(&tkw(i)).is_some() || ly_between(i, &auxes) || ly_unknown(i) || going_to(i)) {
        let w = tkw(i);
        if ly_unknown(i) { missing.add(&w); }
        else if w == "not" { c.set("neg", true); }
        else if ly_between(i, &auxes) { adverbs.push(V::from(ly_adverb(&w).or_else(|| adj_of(&w)))); }
        else if time_word(&w) { adverbs.push(w.as_str()); }
        else if let Some(a) = adv_of(&w) { adverbs.push(a); }
        else if w == "going" && tkw(i + 1) == "to" { auxes.push("will".into()); i += 1; }
        else { auxes.push(w.clone()); }
        i += 1;
    }
    let mut v = if tk(toks, i).is_some() && !c.t("existential") { verb_of(&tkw(i)) } else { None };
    let copula = auxes.iter().any(|a| in_list(a, &["am", "is", "are", "was", "were"]));
    if v.is_none() && tk(toks, i).is_some() && !c.t("existential") && (!copula || converted_ing(&tkw(i))) && (c.t("subject") || command_noun) && !is_prep(&tkw(i)) && !time_word(&tkw(i)) && !in_list(&tkw(i), &["the", "a", "an", "well"]) {
        v = converted_verb(&tkw(i)).map(|cv| VerbInfo { gloss: cv.gloss, tense: cv.tense });
    }
    if let Some(vv) = &v {
        let adj_too = || lex_get(&tkw(i)).cloned().or_else(|| via_synonym(&tkw(i))).unwrap_or_default().iter().any(|x| x.pos == "adj");
        if auxes.iter().any(|a| be_form(a)) && (vv.tense == "PST" || vv.tense == "PRF") && adj_too() && tkw(i + 1) != "by" { v = None; }
    }
    if let Some(vv) = &v {
        if copula && !auxes.iter().any(|a| in_list(a, &["will", "shall", "can", "could", "would", "should", "may", "might", "must", "do", "does", "did", "to"])) && vv.tense == "PRS" && adj_of(&tkw(i)).is_some() && !test(r"(?:s|ing)$", &tkw(i)) { v = None; }
    }
    if let Some(vv) = &v {
        c.set("verb", vv.gloss.as_str()); c.set("tense", vv.tense.as_str()); c.define_hidden("verbForm", tkw(i));
        if auxes.is_empty() && c.get("tense").st() == "PRS" && e.s.same_past.contains(&tkw(i)) {
            if let Some(s) = c.o("subject") {
                if !s.t("plural") && !s.t("and") && (!s.t("pron") || in_list(s.get("pron").get("gloss").st(), &["he", "she", "it"])) { c.set("tense", "PST"); }
            }
        }
        i += 1;
        let gw = test(r"^(get|gets|got|gotten|getting)$", &tkw(i - 1));
        if gw && tk(toks, i).is_some() && adj_of(&tkw(i)).is_some() && !is_noun(&tkw(i + 1)) { c.set("verb", "become"); }
        else if gw && in_list(&tkw(i), &["home", "there", "here", "back", "to"]) { c.set("verb", "arrive"); }
    }
    let has = |ws: &[&str], auxes: &Vec<String>| auxes.iter().any(|a| ws.contains(&a.as_str()));
    let vt = v.as_ref().map(|v| v.tense.clone()).unwrap_or_default();
    if has(&["will", "shall"], &auxes) { c.set("tense", "FUT"); }
    else if has(&["did"], &auxes) { c.set("tense", "PST"); }
    else if has(&["do", "does"], &auxes) { c.set("tense", "PRS"); }
    else if has(&["have", "has"], &auxes) && v.is_some() && (vt == "PST" || vt == "PRF") { c.set("tense", "PRF"); }
    if v.is_some() && has(&["have", "has", "had"], &auxes) && vt == "PRS" && is_noun(&tkw(i - 1)) { v = None; c.set("verb", V::Null); i -= 1; if !has(&["will", "shall"], &auxes) { c.set("tense", "PRS"); } }
    else if has(&["had"], &auxes) && v.is_some() { c.set("tense", "PST"); }
    else if has(&["was", "were"], &auxes) && vt == "PROG" { c.set("tense", "PST"); }
    else if has(&["am", "is", "are"], &auxes) && vt == "PROG" { c.set("tense", "PROG"); }
    else if vt == "PRF" && !has(&["have", "has"], &auxes) { c.set("tense", "PST"); }
    if v.is_some() && auxes.iter().any(|a| be_form(a)) && (vt == "PST" || vt == "PRF") && c.get("verb").st() != "be born" {
        c.set("passive", true);
        c.set("tense", if has(&["will", "shall"], &auxes) { "FUT" } else if has(&["have", "has"], &auxes) { "PRF" } else if has(&["had", "was", "were"], &auxes) { "PST" } else if has(&["being"], &auxes) { "PROG" } else { "PRS" });
    }
    if has(&["can", "may"], &auxes) { c.set("modal", "can"); }
    if has(&["could"], &auxes) { c.set("modal", "can"); if !has(&["will"], &auxes) { c.set("tense", "PST"); } }
    if has(&["must", "should", "ought"], &auxes) { c.set("modal", "must"); }
    if !c.t("verb") {
        let cop = auxes.iter().find(|a| in_list(a, &["am", "is", "are", "was", "were"]));
        if let Some(cop) = cop { c.set("verb", "be"); let t = if in_list(cop, &["was", "were"]) { "PST" } else if c.get("tense").st() == "FUT" { "FUT" } else { "PRS" }; c.set("tense", t); }
        else if auxes.iter().any(|a| in_list(a, &["have", "has", "had"])) { c.set("verb", "have"); let t = if auxes.iter().any(|a| a == "had") { "PST" } else if has(&["will", "shall"], &auxes) { "FUT" } else { "PRS" }; c.set("tense", t); }
        else if auxes.iter().any(|a| in_list(a, &["do", "did", "does"])) { c.set("verb", "do"); }
    }
    if !c.t("subject") && c.t("verb") && !c.t("wh") && !c.t("question") { c.set("imperative", true); }
    if c.t("imperative") {
        let finite = if auxes.iter().any(|a| in_list(a, &["am", "is", "are", "was", "were", "has", "had", "does", "did"])) { Some("aux") } else if test(r"[^su]s$", &verb_form(&c)) && obliques.len() == 0 { Some("s") } else { None };
        if let Some(f) = finite { c.define_hidden("finite", f); }
    }
    if let Some(s) = c.o("subject") { if s.t("and") && (auxes.iter().any(|a| in_list(a, &["is", "was", "has", "does"])) || test(r"[^s]s$", &verb_form(&c))) { s.set("oneThing", true); } }
    let cv = sv(&c, "verb");
    if tkw(i) == "to" && tk(toks, i + 1).is_some() && verb_of(&tkw(i + 1)).is_some() { c.set("complement", verb_of(&tkw(i + 1)).unwrap().gloss); i += 2; }
    else if tkw(i) == "to" && c.t("verb") && !e.s.motion.contains(&cv) && !e.s.two_objects.contains(&cv) && converted_verb(&tkw(i + 1)).is_some() && at_boundary(tk(toks, i + 2)) { c.set("complement", converted_verb(&tkw(i + 1)).unwrap().gloss); i += 2; }
    else if c.t("verb") && !copular(&c) && test(r"ing$", &tkw(i)) && verb_of(&tkw(i)).map(|v| v.tense == "PROG").unwrap_or(false) && !c.t("complement") && !(cv == "have" && is_noun(&tkw(i + 1)))
        && !(in_list(&tkw(i + 1), &[",", "and", "or"]) && converted_noun(&tkw(i)).is_some()) { c.set("complement", verb_of(&tkw(i)).unwrap().gloss); i += 1; }
    else if c.t("modal") && c.t("verb") { c.set("complement", c.get("verb")); c.set("verb", c.get("modal")); }
    let mut last_slot: Option<&str> = None;
    while (i as usize) < toks.len() {
        let w = tkw(i);
        if in_list(&w, &[".", "!", "?"]) { i += 1; continue; }
        if (w == "and" || w == "or") && last_slot.is_some() && c.t("object") && !is_prep(&tkw(i + 1)) && !is_verbish(tk(toks, i + 1)) && {
            let r = read_np(toks, (i + 1) as usize, &Miss::default(), true, false).0;
            r.is_some() && !read_np(toks, (i + 1) as usize, &Miss::default(), true, false).0.unwrap().t("pron")
        } { i += 1; continue; }
        if c.t("imperative") && w == "yall" { c.set("addressee", "PL"); i += 1; continue; }
        let cverb = sv(&c, "verb");
        if w == "not" && tkw(i + 1) == "to" && c.t("verb") && verb_of(&tkw(i + 2)).is_some() && !(e.s.motion.contains(&cverb) && is_noun(&tkw(i + 2))) { c.set("negPurpose", true); i += 1; continue; }
        if w == "not" { c.set("neg", true); i += 1; continue; }
        if (w == "and" || w == "or") && obliques.len() > 0 && is_prep(&tkw(i + 1)) && !(tkw(i + 1) == "to" && verb_of(&tkw(i + 2)).is_some() && !is_noun(&tkw(i + 2))) { c.set("joinNext", w.as_str()); i += 1; continue; }
        if w == "very" && copular(&c) && !c.t("predicate") && adj_of(&tkw(i + 1)).is_some() { c.set("veryPredicate", true); i += 1; continue; }
        if time_word(&w) { adverbs.push(w.as_str()); i += 1; continue; }
        if let Some(a) = adv_of(&w) { adverbs.push(a); i += 1; continue; }
        if w == "well" && !is_noun(&tkw(i + 1)) { if copular(&c) && !c.t("predicate") { c.set("predicate", jo! { "adj": "healthy" }); } else { adverbs.push("good"); } i += 1; continue; }
        if w == "back" && !(tk(toks, i + 1).is_some() && (is_noun(&tkw(i + 1)) || in_list(&tkw(i + 1), &["the", "a", "my", "his", "her"]))) { adverbs.push("back (adv)"); i += 1; continue; }
        if ly_adverb(&w).is_some() && !is_noun(&w) && adj_of(&w).is_none() {
            if copular(&c) && !c.t("predicate") && !verb_of(&tkw(i + 1)).map(|v| v.tense == "PST" || v.tense == "PRF").unwrap_or(false) { c.set("predicate", jo! { "adj": ly_adverb(&w).unwrap() }); } else { adverbs.push(ly_adverb(&w).unwrap()); }
            i += 1; continue;
        }
        if w == "to" && c.t("verb") && tk(toks, i + 1).is_some() && verb_of(&tkw(i + 1)).is_some() && !(e.s.motion.contains(&cverb) && is_noun(&tkw(i + 1))) {
            let sub = read_clause(&toks[(i + 1) as usize..], missing, false);
            sub.set("imperative", false); sub.set("mood", V::Null); sub.set("infinitive", true); sub.set("subject", c.get("subject")); sub.set("subjectShared", true); sub.set("tense", "PRS");
            if c.t("negPurpose") { sub.set("neg", true); c.del("negPurpose"); }
            c.set("purpose", sub); c.set("purposeKind", if copular(&c) { "complement" } else { "purpose" });
            break;
        }
        if (is_prep(&w) || w == "out of") && approx_at(toks, i) == 0 {
            let prep = if w == "out of" { "from".to_string() } else { w.clone() };
            let (np, j) = read_np(toks, (i + 1) as usize, missing, true, false);
            if let Some(np) = np {
                let o = jo! { "prep": prep.as_str(), "np": np };
                if c.t("joinNext") { o.set("join", c.get("joinNext")); }
                obliques.push(o); c.del("joinNext"); last_slot = Some("oblique"); i = j as isize; continue;
            }
            let a = adj_of(&w).or_else(|| adv_of(&w));
            if a.is_some() && copular(&c) && !c.t("predicate") { c.set("predicate", jo! { "adj": a.unwrap() }); }
            else if a.is_some() && at_boundary(tk(toks, i + 1)) { adverbs.push(a.unwrap()); }
            i += 1; continue;
        }
        if toks[i as usize].score {
            if c.get("scores").is_nullish() { c.set("scores", Arr::new()); }
            c.arr("scores").push(w.as_str()); i += 1; continue;
        }
        if is_interj(&w) && !in_list(&w, &["no", "yes", "hello", "hi"]) && !is_noun(&w) && verb_of(&w).is_none() { interjections.push(interj_of(&w).unwrap().as_str()); i += 1; continue; }
        if in_list(&w, &["left", "right"]) && c.t("verb") && (e.s.motion.contains(&cverb) || in_list(&cverb, &["turn", "look", "see"])) && (at_boundary(tk(toks, i + 1)) || is_conj(&tkw(i + 1)) || (is_prep(&tkw(i + 1)) && tkw(i + 1) != "of")) {
            adverbs.push(format!("{w} (side)")); i += 1; continue;
        }
        if c.t("verb") && ordinal_of(&w).is_some() && (at_boundary(tk(toks, i + 1)) || is_conj(&tkw(i + 1)) || is_prep(&tkw(i + 1))) { adverbs.push(ordinal_of(&w).unwrap().as_str()); i += 1; continue; }
        if c.t("verb") && !copular(&c) && adj_of(&w).is_some() && !is_noun(&w) && number_glosses(&w).is_none() && (at_boundary(tk(toks, i + 1)) || is_prep(&tkw(i + 1)) || is_conj(&tkw(i + 1)) || time_word(&tkw(i + 1)))
            && !(in_list(&tkw(i + 1), &["and", "or", "but"]) && quality_t(tk(toks, i + 2)) && noun_ahead(toks, i + 2)) {
            adverbs.push(adj_of(&w).unwrap()); if let Some(dg) = degree_in(&w) { adverbs.push(dg.degree); } i += 1; continue;
        }
        if copular(&c) && !c.t("predicate") {
            let a = adj_of(&w);
            let nx = tk(toks, i + 1);
            if a.is_some() && !(is_noun(&w) && nx.is_some() && (is_noun(&tkw(i + 1)) || adj_of(&tkw(i + 1)).is_some()) && !is_prep(&tkw(i + 1))) && !(nx.map(|t| t.after_comma).unwrap_or(false) && noun_ahead(toks, i)) {
                let pred = jo! { "adj": a.unwrap() };
                c.set("predicate", pred.clone()); if let Some(dg) = degree_in(&w) { adverbs.push(dg.degree); } i += 1;
                loop {
                    if in_list(&tkw(i), &["and", "or", "but"]) && adj_of(&tkw(i + 1)).is_some() && !is_noun(&tkw(i + 2)) {
                        if pred.get("more").is_nullish() { pred.set("more", Arr::new()); }
                        pred.arr("more").push(jo! { "link": tkw(i), "adj": adj_of(&tkw(i + 1)).unwrap() }); i += 2;
                    } else if tk(toks, i).map(|t| t.after_comma).unwrap_or(false) && adj_of(&tkw(i)).is_some() && !is_noun(&tkw(i)) && !is_noun(&tkw(i + 1)) && verb_of(&tkw(i)).is_none() {
                        if pred.get("more").is_nullish() { pred.set("more", Arr::new()); }
                        pred.arr("more").push(jo! { "link": "and", "adj": adj_of(&tkw(i)).unwrap() }); i += 1;
                    } else { break; }
                }
                continue;
            }
        }
        let mv = main_verb(&c);
        let compound = c.t("object") || copular(&c) || !set_has(&e.s.two_objects, &mv);
        let object_at = !c.t("object") && !copular(&c) && c.t("verb") && !e.s.comp_verbs.contains(&cverb);
        let (np, j) = read_np(toks, i as usize, missing, compound, object_at);
        let jj = j as isize;
        let slot2 = if c.t("modal") { "complement2" } else { "complement" };
        if c.t("object") && !c.t(slot2) && set_has(&e.s.cause_verbs, &mv) && verb_of(&w).map(|v| v.tense == "PRS").unwrap_or(false)
            && (!is_noun(&w) || at_boundary(tk(toks, i + 1)) || is_conj(&tkw(i + 1)) || (is_prep(&tkw(i + 1)) && tkw(i + 1) != "of")) {
            c.set(slot2, verb_of(&w).unwrap().gloss); i += 1; continue;
        }
        if let Some(np) = &np { if tkw(jj) == "ago" { obliques.push(jo! { "prep": "before", "np": np }); i = jj + 1; continue; } }
        if let Some(np) = &np {
            if set_has(&e.s.time_nouns, &np.get("head")) && (np.t("quant") || np.t("dem") || np.t("num")) && !(copular(&c) && !c.t("predicate")) { obliques.push(jo! { "prep": "at", "np": np }); i = jj; continue; }
        }
        if let Some(np) = np {
            if copular(&c) && !c.t("predicate") { c.set("predicate", jo! { "np": np }); }
            else if !c.t("object") { c.set("object", np); last_slot = Some("object"); }
            else if !np.t("pron") && in_list(&tkw(i - 1), &["and", "or"]) && last_slot.is_some() {
                let mut tail = if last_slot == Some("oblique") { obliques.at(obliques.len() - 1).get("np").obj().unwrap().clone() } else { c.o("object").unwrap() };
                while let Some(n) = tail.o("and") { tail = n; }
                tail.set("and", np); if tkw(i - 1) == "or" { tail.set("andLink", "or"); }
            }
            else if !c.t("recipient") && !np.t("pron") && tk(toks, i).map(|t| t.after_comma).unwrap_or(false) && !set_has(&e.s.two_objects, &main_verb(&c)) {
                let mut tail = c.o("object").unwrap(); while let Some(n) = tail.o("and") { tail = n; } tail.set("and", np);
            }
            else if !c.t("recipient") && !c.t("predicate") && !np.t("pron") && makes_into(&verb_form(&c)) { c.set("predicate", jo! { "np": np }); }
            else if !c.t("recipient") && !(c.t("predicate") && !copular(&c)) { c.set("recipient", c.get("object")); c.set("object", np); }
            else { obliques.push(jo! { "prep": "with", "np": np }); }
            i = jj;
            continue;
        }
        if copular(&c) && !c.t("predicate") && test(r"^[a-z]", &w) { missing.add(&w); c.set("predicate", jo! { "adj": w.as_str() }); i += 1; continue; }
        if !test(r"^[.,!?]$", &w) && test(r"^[a-z]", &w) { missing.add(&w); }
        i += 1;
    }
    if c.t("whAdj") {
        if copular(&c) && !c.t("predicate") { c.set("predicate", jo! { "adj": c.get("whAdj") }); } else { adverbs.0.borrow_mut().insert(0, c.get("whAdj")); }
    }
    if c.t("whNP") {
        if !c.t("subject") && !inverted { c.set("subject", c.get("whNP")); }
        else if !c.t("object") && !(copular(&c) && !c.t("predicate")) { c.set("object", c.get("whNP")); }
        else if !c.t("predicate") { c.set("predicate", jo! { "np": c.get("whNP") }); }
    }
    if c.t("passive") {
        let items = obliques.items();
        let by = items.iter().position(|o| o.get("prep").st() == "by");
        let agent = by.map(|b| { let o = obliques.0.borrow_mut().remove(b); o.get("np") });
        c.set("surfaceSubject", c.get("subject"));
        if c.t("object") && !c.t("predicate") && makes_into(&verb_form(&c)) { c.set("predicate", jo! { "np": c.get("object") }); c.set("object", c.get("subject")); }
        else if c.t("object") { c.set("recipient", c.get("subject")); } else { c.set("object", c.get("subject")); }
        if !c.t("surfaceSubject") && c.t("link") { c.set("needsObject", true); }
        c.set("subject", agent.unwrap_or_else(|| V::O(jo! { "det": V::Null, "num": V::Null, "quant": V::Null, "adjs": Arr::new(), "head": V::Null, "pron": jo! { "gloss": "they", "person": "3PL" }, "possessor": V::Null, "plural": false, "and": V::Null, "proper": V::Null, "impersonal": true })));
        c.set("imperative", false);
    }
    if c.t("recipient") && !set_has(&e.s.speech_to, &main_verb(&c)) { obliques.0.borrow_mut().insert(0, V::O(jo! { "prep": "to", "np": c.get("recipient") })); c.set("recipient", V::Null); }
    if c.t("hortative") { c.set("mood", "HORT"); }
    if !c.t("mood") && c.t("imperative") { c.set("mood", if c.t("neg") { "PROH" } else { "IMP" }); }
    if !c.t("mood") && auxes.iter().any(|a| a == "would") { c.set("mood", "IRR"); }
    c
}
