//! Analysis, part five: readClause / readClauseBody / analyseEnglish (translate.js 1783-2434).
use crate::an_a::*;
use crate::an_np::*;
use crate::an_rel::*;
use crate::an_tok::tokenise;
use crate::data::eng;
use crate::lex::*;
use crate::types::*;
use crate::util::*;

fn rn(toks: &[Tok], i: isize, missing: &mut Missing) -> (Option<Np>, isize) {
    let (np, j) = read_np(toks, i.max(0) as usize, missing, true, false);
    (np, j as isize)
}
fn rn0(toks: &[Tok], i: isize) -> (Option<Np>, isize) { rn(toks, i, &mut vec![]) }
fn is_aux_w(w: &str) -> bool { in_list(w, &["do", "does", "did", "will", "shall", "can", "could", "should", "ought", "may", "must", "would", "am", "is", "are", "was", "were", "have", "has", "had"]) }
fn copular(c: &Clause) -> bool { c.verb.as_ref().map(|v| eng().s.copular.contains(v)).unwrap_or(false) }
fn bare_np(head: Option<String>, plural: bool) -> Np { Np { head, plural, ..Default::default() } }
fn they_impersonal() -> Np { Np { pron: Some(Pron { gloss: "they".into(), person: "3PL".into(), inclusive: false }), impersonal: true, ..Default::default() } }
fn opt_eq(a: &Option<String>, b: &str) -> bool { a.as_deref() == Some(b) }

pub fn read_clause(toks: &[Tok], missing: &mut Missing, sentence_question: bool) -> Clause {
    let float = toks.iter().find(|t| t.float.is_some()).and_then(|t| t.float.clone());
    let mut c = read_clause_body(toks, missing, sentence_question);
    if let Some(f) = float {
        let has_surface = c.surface_subject.is_some();
        let (target_quant_none, sub_head, sub_proper) = {
            let np = c.surface_subject.as_ref().or(c.subject.as_ref());
            match np { Some(np) => (np.quant.is_none(), np.head.clone(), np.proper.clone()), None => (false, None, None) }
        };
        if target_quant_none {
            if has_surface { c.surface_subject.as_mut().unwrap().quant = Some(f.clone()); } else { c.subject.as_mut().unwrap().quant = Some(f.clone()); }
            // (a passive's surface subject is the very object it was moved to)
            if has_surface {
                if let Some(o) = c.object.as_mut() { if o.head == sub_head && o.proper == sub_proper && o.quant.is_none() { o.quant = Some(f); } }
            }
        }
    }
    c
}

pub fn read_clause_body(toks: &[Tok], missing: &mut Missing, sentence_question: bool) -> Clause {
    let e = eng();
    let mut c = Clause::new();
    let mut i: isize = 0;
    let len = toks.len() as isize;
    let _ = len;
    let w_at = |k: isize| tw(toks, k).to_string();

    let link_here = |toks: &[Tok]| -> bool {
        if !is_prep(&toks[0].w) || toks[0].participle || (is_prep(tw(toks, 1)) && tw(toks, 1) != "of") { return true; }
        let (np, j) = rn0(toks, 1);
        let mut k = j;
        while tk(toks, k).is_some() && test(r"ly$", tw(toks, k)) && ly_adverb(tw(toks, k)).is_some() && !is_noun(tw(toks, k)) { k += 1; }
        if np.is_some() && is_verbish(tk(toks, k)) { return true; }
        let mut n = 1;
        while let Some(t) = tk(toks, n) { if t.proper || t.name || in_list(&t.w, &[",", "and"]) { n += 1 } else { break } }
        n > 3 && is_verbish(tk(toks, n)) && !is_noun(tw(toks, n))
    };
    if tk(toks, 1).is_some() && !is_conj(&toks[0].w) && (adv_of(&toks[0].w).is_some() || ly_adverb(&toks[0].w).is_some()) && !is_noun(&toks[0].w) && adj_of(&toks[0].w).is_none()
        && is_conj(&toks[1].w) && !is_prep(&toks[1].w) && !in_list(&toks[1].w, &["and", "or", "but"]) {
        c.adverbs.push(adv_of(&toks[0].w).or_else(|| ly_adverb(&toks[0].w)).unwrap());
        c.link = Some(toks[1].w.clone()); i = 2;
    } else if tk(toks, 0).is_some() && is_conj(&toks[0].w) && link_here(toks) && !(sentence_question && is_wh(&toks[0].w) && aux(tw(toks, 1))) {
        c.link = Some(toks[0].w.clone()); c.participle = toks[0].participle; i = 1;
    } else if tk(toks, 0).map(|t| t.comp).unwrap_or(false) {
        c.link = Some("that".into()); c.comp = true; i = 1;
    }
    while let Some(t) = tk(toks, i) {
        let Some(g) = interj_of(&t.w) else { break };
        if t.w == "no" && no_counts(toks, i) { break; }
        c.interjections.push(g.clone()); i += 1;
        if tw(toks, i) == "and" && interj_of(tw(toks, i + 1)).is_some() { i += 1; }
    }
    if tw(toks, i) == "let us" {
        c.hortative = true; i += 1;
        c.subject = Some(Np { pron: Some(Pron { gloss: "we".into(), person: "1PL".into(), inclusive: true }), ..Default::default() });
    } else if ((tw(toks, i) == "let" && !c.link.as_deref().map(|l| in_list(l, &["and", "but", "or", "then"])).unwrap_or(false)) || (tw(toks, i) == "may" && !sentence_question)) && tk(toks, i + 1).is_some() {
        let (np, j) = rn(toks, i + 1, missing);
        if np.is_some() && tk(toks, j).is_some() && verb_of(tw(toks, j)).is_some() {
            c.mood = Some(if tw(toks, i) == "let" { "JUSS" } else { "OPT" }.into()); c.subject = np; i = j;
        }
    }
    {
        let rest: Vec<Tok> = toks[(i.max(0) as usize).min(toks.len())..].iter().filter(|t| !in_list(&t.w, &[".", "!", "?", ","]) && !(interj_of(&t.w).is_some() && !is_noun(&t.w))).cloned().collect();
        let v0 = rest.first().and_then(|r| verb_of(&r.w));
        if !rest.is_empty() && c.link.is_none() && (v0.is_none() || test(r"\(v\)$", &v0.as_ref().unwrap().gloss)) && is_noun(&rest[0].w) {
            let (np, j) = rn0(&rest, 0);
            if let Some(np) = &np {
                if j >= rest.len() as isize && (np.head.is_some() || np.and.is_some()) {
                    for t in &toks[i as usize..] { if let Some(g) = interj_of(&t.w) { if !is_noun(&t.w) { c.interjections.push(g.clone()); } } }
                    c.subject = rn(&rest, 0, missing).0;
                    c.utterance = true;
                    return c;
                }
            }
        }
    }
    let mut auxes: Vec<String> = vec![];
    loop {
        let w = w_at(i);
        let w = w.as_str();
        if w.is_empty() || c.wh.is_some() { break; }
        if e.s.time_words.contains(w) && !(w == "there" && (is_aux_w(tw(toks, i + 1)) || e.s.there_verbs.contains(tw(toks, i + 1)))) { c.adverbs.push(w.into()); i += 1; continue; }
        if let Some(a) = adv_of(w) { c.adverbs.push(a); i += 1; continue; }
        if let Some(a) = ly_adverb(w) { if !is_noun(w) && adj_of(w).is_none() && verb_of(tw(toks, i + 1)).is_some() { c.adverbs.push(a); i += 1; continue; } }
        if is_prep(w) && (w != "to" || is_det(tw(toks, i + 1))) && tk(toks, i + 1).is_some() && approx_at(toks, i) == 0 {
            let (np, j) = rn(toks, i + 1, missing);
            if let Some(np) = np { c.obliques.push(Obl { prep: w.into(), np, join: None }); i = j; continue; }
        }
        let tl = e.s.time_lead.contains(w) || number_glosses(w).is_some()
            || (in_list(w, &["a", "an"]) && noun_of(tw(toks, i + 1)).map(|n| e.s.time_nouns.contains(&n.gloss)).unwrap_or(false) && in_list(tw(toks, i + 2), &["ago", "later", "earlier"]))
            || (noun_of(w).map(|n| e.s.time_nouns.contains(&n.gloss)).unwrap_or(false) && in_list(tw(toks, i + 1), &["ago", "later", "earlier"]));
        if tl {
            let (np, j) = rn(toks, i, missing);
            if let Some(np) = np {
                if np.head.as_ref().map(|h| e.s.time_nouns.contains(h)).unwrap_or(false) && tk(toks, j).is_some() && verb_of(tw(toks, j)).is_none() && !is_aux_w(tw(toks, j)) {
                    let ago = tw(toks, j) == "ago";
                    c.obliques.push(Obl { prep: if ago { "before" } else { "at" }.into(), np, join: None });
                    i = if ago { j + 1 } else { j }; continue;
                }
            }
        }
        break;
    }
    let ob = !c.obliques.is_empty();
    let where_first = (ob || in_list(tw(toks, i), &["outside", "inside", "nearby", "above", "below", "beyond", "behind", "here"]))
        && e.s.there_verbs.contains(tw(toks, i + if ob { 0 } else { 1 })) && is_det(tw(toks, i + if ob { 1 } else { 2 })) && c.subject.is_none() && !sentence_question;
    if where_first && !ob {
        let w0 = w_at(i);
        c.adverbs.push(adv_of(&w0).or_else(|| adj_of(&w0)).unwrap_or(w0)); i += 1;
    }
    if (tw(toks, i) == "there" || where_first) && e.s.there_verbs.contains(tw(toks, i + if where_first { 0 } else { 1 })) && !sentence_question {
        if where_first { i -= 1; }
        let (np, j) = rn(toks, i + 2, missing);
        if let Some(np) = np {
            if (np.head.is_some() || np.proper.is_some() || np.unknown.is_some()) && np.pron.is_none() {
                let v = verb_of(tw(toks, i + 1)).unwrap();
                c.subject = Some(np); c.verb = Some(v.gloss.clone()); c.verb_form = Some(w_at(i + 1)); c.tense = v.tense.clone();
                if !where_first { c.adverbs.push("there".into()); }
                c.there_verb = true; i = j;
            }
        }
    }
    if tw(toks, i) == "there" && is_aux_w(tw(toks, i + 1)) && !sentence_question {
        let cop = w_at(i + 1);
        let mut k = i + 2;
        let mut pre: Vec<String> = vec![];
        while tk(toks, k).is_some() && in_list(tw(toks, k), &["once", "still", "also", "always", "never", "often", "now", "then", "only", "already", "sometimes"]) && tk(toks, k + 1).is_some() && !aux(tw(toks, k + 1)) { pre.push(w_at(k)); k += 1; }
        let (np, j) = rn(toks, k, missing);
        if let Some(np) = np {
            for a in &pre { c.adverbs.push(adv_of(a).unwrap_or_else(|| a.clone())); }
            c.subject = Some(np); c.verb = Some("be".into()); c.existential = true;
            c.tense = if in_list(&cop, &["was", "were"]) { "PST" } else if cop == "will" { "FUT" } else { "PRS" }.into();
            i = j;
        }
    }
    let mut wh_np: Option<Np> = None;
    if c.verb.is_none() && tw(toks, i) == "how" && in_list(tw(toks, i + 1), &["many", "much"]) {
        let (np, j) = rn(toks, i + 1, missing);
        if let Some(mut np) = np { np.how_many = true; np.is_wh = true; c.wh = Some("how".into()); wh_np = Some(np); i = j; }
    }
    if c.verb.is_none() && c.wh.is_none() && in_list(tw(toks, i), &["whose", "which", "what"]) && tk(toks, i + 1).is_some() && (is_noun(tw(toks, i + 1)) || adj_of(tw(toks, i + 1)).is_some()) && !aux(tw(toks, i + 1)) {
        let (np, j) = rn(toks, i + 1, missing);
        if let Some(mut np) = np {
            if np.head.is_some() || np.proper.is_some() {
                if tw(toks, i) == "whose" { np.possessor = Some(Box::new(Np { head: Some("who".into()), rel_pronoun: true, ..Default::default() })); } else { np.wh_det = Some(w_at(i)); }
                c.wh = Some(e.wh.get(tw(toks, i)).cloned().unwrap_or_else(|| "who".into())); np.is_wh = true; wh_np = Some(np); i = j;
            }
        }
    }
    if c.verb.is_none() && c.wh.is_none() && tw(toks, i) == "how" && adj_of(tw(toks, i + 1)).is_some() && is_aux_w(tw(toks, i + 2)) {
        c.wh = Some("how".into()); c.wh_adj = adj_of(tw(toks, i + 1)); i += 2;
    }
    if c.verb.is_none() && c.wh.is_none() && tk(toks, i).is_some() && is_wh(tw(toks, i)) { c.wh = e.wh.get(tw(toks, i)).cloned(); i += 1; }
    let mut inverted = false;
    if c.verb.is_none() && tk(toks, i).is_some() && is_aux_w(tw(toks, i)) && (sentence_question || c.wh.is_some()) { auxes.push(w_at(i)); i += 1; c.question = c.wh.is_none(); inverted = true; }
    if tw(toks, i) == "not" { c.neg = true; i += 1; }
    while c.subject.is_none() && tk(toks, i).is_some() && test(r"ly$", tw(toks, i)) && !is_noun(tw(toks, i)) && (ly_adverb(tw(toks, i)).is_some() || !english_word(tw(toks, i)))
        && ((is_verbish(tk(toks, i + 1)) && !is_noun(tw(toks, i + 1))) || tk(toks, i + 1).map(|t| t.after_comma).unwrap_or(false) || tw(toks, i + 1) == "to") {
        if let Some(a) = ly_adverb(tw(toks, i)) { c.adverbs.push(a); } else { add_missing(missing, tw(toks, i)); }
        i += 1;
    }
    let verb_next = tk(toks, i + 1).is_some() && (verb_of(tw(toks, i + 1)).is_some() || is_aux_w(tw(toks, i + 1)) || {
        if !is_prep(tw(toks, i + 1)) || !is_noun(tw(toks, i)) { false } else {
            let (pp, j) = rn0(toks, i + 2);
            pp.is_some() && is_verbish(tk(toks, j))
        }
    });
    let command_noun = c.subject.is_none() && c.wh.is_none() && auxes.is_empty() && noun_command(toks, i);
    if c.subject.is_none() && c.wh.is_none() && auxes.is_empty() && test(r"ing$", tw(toks, i)) && verb_of(tw(toks, i)).map(|v| v.tense == "PROG").unwrap_or(false)
        && toks[(i as usize + 1).min(toks.len())..].iter().any(|t| in_list(&t.w, &["is", "was"])) && converted_noun(tw(toks, i)).is_some() {
        let mut subj = bare_np(converted_noun(tw(toks, i)), false);
        i += 1;
        if tk(toks, i).is_some() && !is_prep(tw(toks, i)) && !aux(tw(toks, i)) {
            let (what, j) = read_np(toks, i as usize, missing, false, false);
            if let Some(what) = what {
                if (what.head.is_some() || what.proper.is_some() || what.pron.is_some()) && in_list(tw(toks, j as isize), &["is", "was"]) { subj.possessor = Some(Box::new(what)); i = j as isize; }
            }
        }
        c.subject = Some(subj);
    }
    if c.subject.is_none() && c.wh.is_none() && auxes.is_empty() && tk(toks, i).is_some() && !is_noun(tw(toks, i)) && verb_of(tw(toks, i)).map(|v| v.tense == "PRS").unwrap_or(false)
        && in_list(tw(toks, i + 1), &["was", "is", "were", "are"]) && !test(r"s$", tw(toks, i)) && converted_noun(tw(toks, i)).is_some() && !sentence_question {
        c.subject = Some(bare_np(converted_noun(tw(toks, i)), false)); i += 1;
    }
    if c.subject.is_none() && c.wh.is_none() && auxes.is_empty() && tk(toks, i).is_some() && !is_noun(tw(toks, i)) && verb_of(tw(toks, i)).map(|v| v.tense == "PRS").unwrap_or(false)
        && is_prep(tw(toks, i + 1)) && converted_noun(tw(toks, i)).is_some() {
        let (pp, j) = rn0(toks, i + 2);
        if pp.is_some() && (aux(tw(toks, j)) || (verb_of(tw(toks, j)).map(|v| v.tense == "PST").unwrap_or(false) && !is_noun(tw(toks, j)) && test(r"[^s]s$", tw(toks, i)))) {
            c.subject = Some(bare_np(converted_noun(tw(toks, i)), test(r"[^s]s$", tw(toks, i)))); i += 1;
        }
    }
    let mut q_end = i + 1;
    while tk(toks, q_end).is_some() && adj_of(tw(toks, q_end)).is_some() && !is_noun(tw(toks, q_end)) { q_end += 1; }
    let ing_quality = c.subject.is_none() && (c.wh.is_none() || in_list(tw(toks, i - 1), &["where", "when"])) && auxes.is_empty() && test(r"ing$", tw(toks, i)) && verb_of(tw(toks, i)).map(|v| v.tense == "PROG").unwrap_or(false)
        && is_noun(tw(toks, q_end)) && toks[((q_end + 1).max(0) as usize).min(toks.len())..].iter().any(|t| is_verbish(Some(t)))
        && (!tk(toks, i).map(|t| t.after_comma).unwrap_or(false) || toks[((i + 2).max(0) as usize).min(toks.len())..].iter().any(|t| aux(&t.w)));
    let sense_quality = c.subject.is_none() && auxes.is_empty() && e.adj_senses.contains_key(tw(toks, i)) && toks[((i + 2).max(0) as usize).min(toks.len())..].iter().any(|t| aux(&t.w));
    let pair_subject = c.subject.is_none() && c.wh.is_none() && auxes.is_empty() && is_noun(tw(toks, i)) && in_list(tw(toks, i + 1), &["and", "or"]) && is_noun(tw(toks, i + 2)) && in_list(tw(toks, i + 3), &["are", "were"]);
    if c.subject.is_none() && !c.existential && (!command_noun || pair_subject) && tk(toks, i).is_some()
        && (verb_of(tw(toks, i)).is_none() || is_pron(tw(toks, i)) || (is_noun(tw(toks, i)) && verb_next) || ing_quality || sense_quality || pair_subject) {
        let (mut np, mut j) = rn(toks, i, missing);
        if np.is_some() && inverted && in_list(auxes.first().map(|s| s.as_str()).unwrap_or(""), &["do", "does", "did", "will", "would", "can", "could", "shall", "should", "may", "might", "must"])
            && !is_verbish(tk(toks, j)) && j - 1 > i && verb_of(tw(toks, j - 1)).map(|v| v.tense == "PRS").unwrap_or(false) {
            let (bare, j2) = read_np(toks, i as usize, &mut vec![], false, false);
            let j2 = j2 as isize;
            if bare.is_some() && j2 < j && verb_of(tw(toks, j2)).is_some() { np = bare; j = j2; }
        }
        if np.is_some() { c.subject = np; i = j; }
    }
    if c.subject.as_ref().map(|s| s.pron.is_none()).unwrap_or(false) && tk(toks, i).is_some() && is_prep(tw(toks, i)) {
        let mut pps: Vec<(String, Np, isize)> = vec![];
        let mut j = i;
        while tk(toks, j).is_some() && is_prep(tw(toks, j)) && !(tw(toks, j) == "to" && verb_of(tw(toks, j + 1)).is_some() && !is_noun(tw(toks, j + 1))) {
            let (pp, j2) = rn0(toks, j + 1);
            let Some(pp) = pp else { break };
            pps.push((w_at(j), pp, j + 1)); j = j2;
        }
        if !pps.is_empty() && (is_verbish(tk(toks, j)) || tw(toks, j) == "not") {
            for p in &pps { rn(toks, p.2, missing); }
            let mut chain: Option<Pp> = None;
            for (prep, np, _) in pps.iter().skip(1).rev().cloned().collect::<Vec<_>>() {
                let mut np = np;
                if let Some(ch) = chain.take() { if np.pp.is_none() { np.pp = Some(Box::new(ch)); } }
                chain = Some(Pp { prep, np });
            }
            let (p0, mut n0, _) = pps[0].clone();
            if let Some(ch) = chain { if n0.pp.is_none() { n0.pp = Some(Box::new(ch)); } }
            c.subject.as_mut().unwrap().pp = Some(Box::new(Pp { prep: p0, np: n0 }));
            i = j;
        }
    }
    let be_aux = |k: isize| in_list(tw(toks, k), &["be", "been", "being"]) && verb_of(tw(toks, k + 1)).is_some() && !is_aux_w(tw(toks, k + 1)) && !in_list(tw(toks, k + 1), &["be", "been", "being"]);
    let very_quality = |k: isize| tw(toks, k) == "very" && adj_of(tw(toks, k + 1)).is_some();
    let has_subject = c.subject.is_some();
    let aux_len = std::cell::Cell::new(auxes.len());
    let ly_between = |k: isize| -> bool {
        (aux_len.get() > 0 || (has_subject && (!is_noun(tw(toks, k + 1)) || verb_of(tw(toks, k + 1)).map(|v| v.tense == "PST").unwrap_or(false))))
            && ((ly_adverb(tw(toks, k)).is_some() && adj_of(tw(toks, k)).is_none())
                || (test(r"[a-z]{4}ly$", tw(toks, k)) && adj_of(tw(toks, k)).is_some() && adj_of(&chop(tw(toks, k), 2)).is_none() && aux_len.get() == 0))
            && !is_noun(tw(toks, k)) && verb_of(tw(toks, k + 1)).is_some()
    };
    let ly_unknown = |k: isize| test(r"^[a-z]+ly$", tw(toks, k)) && !english_word(tw(toks, k)) && is_verbish(tk(toks, k + 1));
    let has_thing = |k: isize| in_list(tw(toks, k), &["has", "have", "had"]) && test(r"ing$", tw(toks, k + 1)) && !in_list(tw(toks, k + 1), &["being", "been"]) && noun_ahead(toks, k + 2) && is_noun(tw(toks, k + 2));
    let going_to = |k: isize| tw(toks, k) == "going" && tw(toks, k + 1) == "to" && verb_of(tw(toks, k + 2)).is_some() && !is_det(tw(toks, k + 2));
    while tk(toks, i).is_some() && !has_thing(i) {
        let w = w_at(i);
        let w = w.as_str();
        if !(is_aux_w(w) || be_aux(i) || w == "not" || (e.s.time_words.contains(w) && !very_quality(i)) || adv_of(w).is_some() || ly_between(i) || ly_unknown(i) || going_to(i)) { break; }
        if ly_unknown(i) { add_missing(missing, w); }
        else if w == "not" { c.neg = true; }
        else if ly_between(i) { c.adverbs.push(ly_adverb(w).or_else(|| adj_of(w)).unwrap_or_default()); }
        else if e.s.time_words.contains(w) { c.adverbs.push(w.into()); }
        else if let Some(a) = adv_of(w) { c.adverbs.push(a); }
        else if w == "going" && tw(toks, i + 1) == "to" { auxes.push("will".into()); i += 1; }
        else { auxes.push(w.into()); }
        aux_len.set(auxes.len());
        i += 1;
    }
    let mut v: Option<VerbInfo> = if tk(toks, i).is_some() && !c.existential { verb_of(tw(toks, i)) } else { None };
    let copula = auxes.iter().any(|a| in_list(a, &["am", "is", "are", "was", "were"]));
    if v.is_none() && tk(toks, i).is_some() && !c.existential && !copula && (c.subject.is_some() || command_noun) && !is_prep(tw(toks, i)) && !time_word(tw(toks, i)) && !in_list(tw(toks, i), &["the", "a", "an", "well"]) {
        v = converted_verb(tw(toks, i)).map(|cv| VerbInfo { gloss: cv.gloss, tense: cv.tense });
    }
    let be_form = |a: &String| in_list(a, &["am", "is", "are", "was", "were", "be", "been", "being"]);
    if let Some(vv) = &v {
        if auxes.iter().any(be_form) && (vv.tense == "PST" || vv.tense == "PRF")
            && lex_get(tw(toks, i)).cloned().or_else(|| via_synonym(tw(toks, i))).unwrap_or_default().iter().any(|x| x.pos == "adj") && tw(toks, i + 1) != "by" { v = None; }
    }
    if let Some(vv) = &v {
        if copula && !auxes.iter().any(|a| in_list(a, &["will", "shall", "can", "could", "would", "should", "may", "might", "must", "do", "does", "did", "to"])) && vv.tense == "PRS" && adj_of(tw(toks, i)).is_some() && !test(r"(?:s|ing)$", tw(toks, i)) { v = None; }
    }
    if let Some(vv) = &v {
        c.verb = Some(vv.gloss.clone()); c.tense = vv.tense.clone(); c.verb_form = Some(w_at(i));
        if auxes.is_empty() && c.tense == "PRS" && e.s.same_past.contains(tw(toks, i)) && c.subject.as_ref().map(|s| !s.plural && s.and.is_none() && (s.pron.is_none() || in_list(&s.pron.as_ref().unwrap().gloss, &["he", "she", "it"]))).unwrap_or(false) { c.tense = "PST".into(); }
        i += 1;
        if test(r"^(get|gets|got|gotten|getting)$", tw(toks, i - 1)) && tk(toks, i).is_some() && adj_of(tw(toks, i)).is_some() && !is_noun(tw(toks, i + 1)) { c.verb = Some("become".into()); }
        else if test(r"^(get|gets|got|gotten|getting)$", tw(toks, i - 1)) && in_list(tw(toks, i), &["home", "there", "here", "back", "to"]) { c.verb = Some("arrive".into()); }
    }
    let has = |auxes: &Vec<String>, ws: &[&str]| auxes.iter().any(|a| ws.contains(&a.as_str()));
    if has(&auxes, &["will", "shall"]) { c.tense = "FUT".into(); }
    else if has(&auxes, &["did"]) { c.tense = "PST".into(); }
    else if has(&auxes, &["do", "does"]) { c.tense = "PRS".into(); }
    else if has(&auxes, &["have", "has"]) && v.as_ref().map(|v| v.tense == "PST" || v.tense == "PRF").unwrap_or(false) { c.tense = "PRF".into(); }
    if v.is_some() && auxes.iter().any(|a| in_list(a, &["have", "has", "had"])) && v.as_ref().unwrap().tense == "PRS" && is_noun(tw(toks, i - 1)) {
        v = None; c.verb = None; i -= 1; if !has(&auxes, &["will", "shall"]) { c.tense = "PRS".into(); }
    } else if has(&auxes, &["had"]) && v.is_some() { c.tense = "PST".into(); }
    else if has(&auxes, &["was", "were"]) && v.as_ref().map(|v| v.tense == "PROG").unwrap_or(false) { c.tense = "PST".into(); }
    else if has(&auxes, &["am", "is", "are"]) && v.as_ref().map(|v| v.tense == "PROG").unwrap_or(false) { c.tense = "PROG".into(); }
    else if v.as_ref().map(|v| v.tense == "PRF").unwrap_or(false) && !has(&auxes, &["have", "has"]) { c.tense = "PST".into(); }
    if v.is_some() && auxes.iter().any(be_form) && v.as_ref().map(|v| v.tense == "PST" || v.tense == "PRF").unwrap_or(false) && c.verb.as_deref() != Some("be born") {
        c.passive = true;
        c.tense = if has(&auxes, &["will", "shall"]) { "FUT" } else if has(&auxes, &["have", "has"]) { "PRF" } else if has(&auxes, &["had", "was", "were"]) { "PST" } else if has(&auxes, &["being"]) { "PROG" } else { "PRS" }.into();
    }
    if has(&auxes, &["can", "may"]) { c.modal = Some("can".into()); }
    if has(&auxes, &["could"]) { c.modal = Some("can".into()); if !has(&auxes, &["will"]) { c.tense = "PST".into(); } }
    if has(&auxes, &["must", "should", "ought"]) { c.modal = Some("must".into()); }
    if c.verb.is_none() {
        let cop = auxes.iter().find(|a| in_list(a, &["am", "is", "are", "was", "were"]));
        if let Some(cop) = cop { c.verb = Some("be".into()); c.tense = if in_list(cop, &["was", "were"]) { "PST" } else if c.tense == "FUT" { "FUT" } else { "PRS" }.into(); }
        else if auxes.iter().any(|a| in_list(a, &["have", "has", "had"])) { c.verb = Some("have".into()); c.tense = if auxes.iter().any(|a| a == "had") { "PST" } else if has(&auxes, &["will", "shall"]) { "FUT" } else { "PRS" }.into(); }
        else if auxes.iter().any(|a| in_list(a, &["do", "did", "does"])) { c.verb = Some("do".into()); }
    }
    if c.subject.is_none() && c.verb.is_some() && c.wh.is_none() && !c.question { c.imperative = true; }
    if c.imperative {
        let vf = c.verb_form.clone().unwrap_or_default();
        let finite = if auxes.iter().any(|a| in_list(a, &["am", "is", "are", "was", "were", "has", "had", "does", "did"])) { Some("aux") } else if test(r"[^su]s$", &vf) && c.obliques.is_empty() { Some("s") } else { None };
        if let Some(f) = finite { c.finite = Some(f.into()); }
    }
    if c.subject.as_ref().map(|s| s.and.is_some()).unwrap_or(false) && (auxes.iter().any(|a| in_list(a, &["is", "was", "has", "does"])) || test(r"[^s]s$", c.verb_form.as_deref().unwrap_or(""))) { c.subject.as_mut().unwrap().one_thing = true; }
    if tw(toks, i) == "to" && tk(toks, i + 1).is_some() && verb_of(tw(toks, i + 1)).is_some() { c.complement = Some(verb_of(tw(toks, i + 1)).unwrap().gloss); i += 2; }
    else if tw(toks, i) == "to" && c.verb.is_some() && !e.s.motion.contains(c.verb.as_ref().unwrap()) && !e.s.two_objects.contains(c.verb.as_ref().unwrap()) && converted_verb(tw(toks, i + 1)).is_some() && at_boundary(tk(toks, i + 2)) {
        c.complement = Some(converted_verb(tw(toks, i + 1)).unwrap().gloss); i += 2;
    } else if c.verb.is_some() && !copular(&c) && test(r"ing$", tw(toks, i)) && verb_of(tw(toks, i)).map(|v| v.tense == "PROG").unwrap_or(false) && c.complement.is_none()
        && !(c.verb.as_deref() == Some("have") && is_noun(tw(toks, i + 1))) && !(in_list(tw(toks, i + 1), &[",", "and", "or"]) && converted_noun(tw(toks, i)).is_some()) {
        c.complement = Some(verb_of(tw(toks, i)).unwrap().gloss); i += 1;
    } else if c.modal.is_some() && c.verb.is_some() { c.complement = c.verb.clone(); c.verb = c.modal.clone(); }
    let mut last_slot: Option<&str> = None;
    while i < toks.len() as isize {
        let w = w_at(i);
        let w = w.as_str();
        if in_list(w, &[".", "!", "?"]) { i += 1; continue; }
        if (w == "and" || w == "or") && last_slot.is_some() && c.object.is_some() && !is_prep(tw(toks, i + 1)) && !is_verbish(tk(toks, i + 1)) {
            let (n1, _) = rn0(toks, i + 1);
            if let Some(n1) = n1 { if n1.pron.is_none() { i += 1; continue; } }
        }
        if c.imperative && w == "yall" { c.addressee = Some("PL".into()); i += 1; continue; }
        if w == "not" && tw(toks, i + 1) == "to" && c.verb.is_some() && verb_of(tw(toks, i + 2)).is_some() && !(e.s.motion.contains(c.verb.as_ref().unwrap()) && is_noun(tw(toks, i + 2))) { c.neg_purpose = true; i += 1; continue; }
        if w == "not" { c.neg = true; i += 1; continue; }
        if (w == "and" || w == "or") && !c.obliques.is_empty() && is_prep(tw(toks, i + 1)) && !(tw(toks, i + 1) == "to" && verb_of(tw(toks, i + 2)).is_some() && !is_noun(tw(toks, i + 2))) {
            c.join_next = Some(w.into()); i += 1; continue;
        }
        if w == "very" && copular(&c) && c.predicate.is_none() && adj_of(tw(toks, i + 1)).is_some() { c.very_predicate = true; i += 1; continue; }
        if e.s.time_words.contains(w) { c.adverbs.push(w.into()); i += 1; continue; }
        if let Some(a) = adv_of(w) { c.adverbs.push(a); i += 1; continue; }
        if w == "well" && !is_noun(tw(toks, i + 1)) {
            if copular(&c) && c.predicate.is_none() { c.predicate = Some(Pred { adj: Some("healthy".into()), ..Default::default() }); } else { c.adverbs.push("good".into()); }
            i += 1; continue;
        }
        if w == "back" && !(tk(toks, i + 1).is_some() && (is_noun(tw(toks, i + 1)) || in_list(tw(toks, i + 1), &["the", "a", "my", "his", "her"]))) { c.adverbs.push("back (adv)".into()); i += 1; continue; }
        if let Some(la) = ly_adverb(w) {
            if !is_noun(w) && adj_of(w).is_none() {
                if copular(&c) && c.predicate.is_none() && !verb_of(tw(toks, i + 1)).map(|v| v.tense == "PST" || v.tense == "PRF").unwrap_or(false) { c.predicate = Some(Pred { adj: Some(la), ..Default::default() }); } else { c.adverbs.push(la); }
                i += 1; continue;
            }
        }
        if w == "to" && c.verb.is_some() && tk(toks, i + 1).is_some() && verb_of(tw(toks, i + 1)).is_some() && !(e.s.motion.contains(c.verb.as_ref().unwrap()) && is_noun(tw(toks, i + 1))) {
            let mut sub = read_clause(&toks[(i + 1) as usize..], missing, false);
            sub.imperative = false; sub.mood = None; sub.infinitive = true; sub.subject = c.subject.clone(); sub.subject_shared = true; sub.tense = "PRS".into();
            if c.neg_purpose { sub.neg = true; c.neg_purpose = false; }
            c.purpose = Some(Box::new(sub)); c.purpose_kind = Some(if copular(&c) { "complement" } else { "purpose" }.into());
            break;
        }
        if (is_prep(w) || w == "out of") && approx_at(toks, i) == 0 {
            let prep = if w == "out of" { "from" } else { w };
            let (np, j) = rn(toks, i + 1, missing);
            if let Some(np) = np {
                let join = c.join_next.take();
                c.obliques.push(Obl { prep: prep.into(), np, join }); last_slot = Some("oblique"); i = j; continue;
            }
            let a = adj_of(w).or_else(|| adv_of(w));
            if let Some(a) = a {
                if copular(&c) && c.predicate.is_none() { c.predicate = Some(Pred { adj: Some(a), ..Default::default() }); }
                else if at_boundary(tk(toks, i + 1)) { c.adverbs.push(a); }
            }
            i += 1; continue;
        }
        if toks[i as usize].score { c.scores.push(w.into()); i += 1; continue; }
        if let Some(g) = interj_of(w) { if !in_list(w, &["no", "yes", "hello", "hi"]) && !is_noun(w) && verb_of(w).is_none() { c.interjections.push(g.clone()); i += 1; continue; } }
        if in_list(w, &["left", "right"]) && c.verb.is_some() && (e.s.motion.contains(c.verb.as_ref().unwrap()) || in_list(c.verb.as_ref().unwrap(), &["turn", "look", "see"]))
            && (at_boundary(tk(toks, i + 1)) || is_conj(tw(toks, i + 1)) || (is_prep(tw(toks, i + 1)) && tw(toks, i + 1) != "of")) { c.adverbs.push(format!("{w} (side)")); i += 1; continue; }
        if c.verb.is_some() && ordinal_of(w).is_some() && (at_boundary(tk(toks, i + 1)) || is_conj(tw(toks, i + 1)) || is_prep(tw(toks, i + 1))) { c.adverbs.push(ordinal_of(w).unwrap().clone()); i += 1; continue; }
        if c.verb.is_some() && !copular(&c) && adj_of(w).is_some() && !is_noun(w) && number_glosses(w).is_none()
            && (at_boundary(tk(toks, i + 1)) || is_prep(tw(toks, i + 1)) || is_conj(tw(toks, i + 1)) || time_word(tw(toks, i + 1)))
            && !(in_list(tw(toks, i + 1), &["and", "or", "but"]) && quality_t(tk(toks, i + 2)) && noun_ahead(toks, i + 2)) {
            c.adverbs.push(adj_of(w).unwrap()); if let Some(dg) = degree_in(w) { c.adverbs.push(dg.degree); } i += 1; continue;
        }
        if copular(&c) && c.predicate.is_none() {
            let a = adj_of(w);
            if let Some(a) = a {
                if !(is_noun(w) && tk(toks, i + 1).is_some() && (is_noun(tw(toks, i + 1)) || adj_of(tw(toks, i + 1)).is_some()) && !is_prep(tw(toks, i + 1)))
                    && !(tk(toks, i + 1).map(|t| t.after_comma).unwrap_or(false) && noun_ahead(toks, i)) {
                    let mut pred = Pred { adj: Some(a), ..Default::default() };
                    if let Some(dg) = degree_in(w) { c.adverbs.push(dg.degree); }
                    i += 1;
                    loop {
                        if in_list(tw(toks, i), &["and", "or", "but"]) && adj_of(tw(toks, i + 1)).is_some() && !is_noun(tw(toks, i + 2)) { pred.more.push(PredMore { link: w_at(i), adj: adj_of(tw(toks, i + 1)).unwrap() }); i += 2; }
                        else if tk(toks, i).map(|t| t.after_comma).unwrap_or(false) && adj_of(tw(toks, i)).is_some() && !is_noun(tw(toks, i)) && !is_noun(tw(toks, i + 1)) && verb_of(tw(toks, i)).is_none() { pred.more.push(PredMore { link: "and".into(), adj: adj_of(tw(toks, i)).unwrap() }); i += 1; }
                        else { break; }
                    }
                    c.predicate = Some(pred);
                    continue;
                }
            }
        }
        let compound = c.object.is_some() || copular(&c) || !e.s.two_objects.contains(if c.modal.is_some() { c.complement.as_deref().unwrap_or("") } else { c.verb.as_deref().unwrap_or("") });
        let object_at = c.object.is_none() && !copular(&c) && c.verb.is_some() && !e.s.comp_verbs.contains(c.verb.as_ref().unwrap());
        let (np, j) = { let (n, j) = read_np(toks, i as usize, missing, compound, object_at); (n, j as isize) };
        let cause_key = if c.modal.is_some() { c.complement.clone() } else { c.verb.clone() };
        let c2 = if c.modal.is_some() { c.complement2.is_some() } else { c.complement.is_some() };
        if c.object.is_some() && !c2 && cause_key.as_ref().map(|k| e.s.cause_verbs.contains(k)).unwrap_or(false) && verb_of(w).map(|v| v.tense == "PRS").unwrap_or(false)
            && (!is_noun(w) || at_boundary(tk(toks, i + 1)) || is_conj(tw(toks, i + 1)) || (is_prep(tw(toks, i + 1)) && tw(toks, i + 1) != "of")) {
            let g = verb_of(w).unwrap().gloss;
            if c.modal.is_some() { c.complement2 = Some(g); } else { c.complement = Some(g); }
            i += 1; continue;
        }
        if let Some(n) = &np { if tw(toks, j) == "ago" { c.obliques.push(Obl { prep: "before".into(), np: n.clone(), join: None }); i = j + 1; continue; } }
        if let Some(n) = &np {
            if n.head.as_ref().map(|h| e.s.time_nouns.contains(h)).unwrap_or(false) && (n.quant.is_some() || n.dem.is_some() || n.num.is_some()) && !(copular(&c) && c.predicate.is_none()) {
                c.obliques.push(Obl { prep: "at".into(), np: n.clone(), join: None }); i = j; continue;
            }
        }
        if let Some(np) = np {
            let two_key = if c.modal.is_some() { c.complement.as_deref().unwrap_or("") } else { c.verb.as_deref().unwrap_or("") }.to_string();
            if copular(&c) && c.predicate.is_none() { c.predicate = Some(Pred { np: Some(np), ..Default::default() }); }
            else if c.object.is_none() { c.object = Some(np); last_slot = Some("object"); }
            else if np.pron.is_none() && in_list(tw(toks, i - 1), &["and", "or"]) && last_slot.is_some() {
                let andlink = tw(toks, i - 1) == "or";
                let mut tail: &mut Np = if last_slot == Some("oblique") { &mut c.obliques.last_mut().unwrap().np } else { c.object.as_mut().unwrap() };
                while tail.and.is_some() { tail = tail.and.as_mut().unwrap(); }
                tail.and = Some(Box::new(np)); if andlink { tail.and_link = Some("or".into()); }
            }
            else if c.recipient.is_none() && np.pron.is_none() && tk(toks, i).map(|t| t.after_comma).unwrap_or(false) && !e.s.two_objects.contains(&two_key) {
                let mut tail = c.object.as_mut().unwrap();
                while tail.and.is_some() { tail = tail.and.as_mut().unwrap(); }
                tail.and = Some(Box::new(np));
            }
            else if c.recipient.is_none() && c.predicate.is_none() && np.pron.is_none() && makes_into(c.verb_form.as_deref().unwrap_or("")) { c.predicate = Some(Pred { np: Some(np), ..Default::default() }); }
            else if c.recipient.is_none() && !(c.predicate.is_some() && !copular(&c)) { c.recipient = c.object.take(); c.object = Some(np); }
            else { c.obliques.push(Obl { prep: "with".into(), np, join: None }); }
            i = j;
            continue;
        }
        if copular(&c) && c.predicate.is_none() && test(r"^[a-z]", w) { add_missing(missing, w); c.predicate = Some(Pred { adj: Some(w.into()), ..Default::default() }); i += 1; continue; }
        if !test(r"^[.,!?]$", w) && test(r"^[a-z]", w) { add_missing(missing, w); }
        i += 1;
    }
    if let Some(wa) = c.wh_adj.clone() {
        if copular(&c) && c.predicate.is_none() { c.predicate = Some(Pred { adj: Some(wa), ..Default::default() }); } else { c.adverbs.insert(0, wa); }
    }
    if let Some(wn) = wh_np.take() {
        c.wh_np = true;
        if c.subject.is_none() && !inverted { c.subject = Some(wn); }
        else if c.object.is_none() && !(copular(&c) && c.predicate.is_none()) { c.object = Some(wn); }
        else if c.predicate.is_none() { c.predicate = Some(Pred { np: Some(wn), ..Default::default() }); }
    }
    if c.passive {
        let by = c.obliques.iter().position(|o| o.prep == "by");
        let agent = by.map(|b| c.obliques.remove(b).np);
        c.surface_subject = c.subject.clone();
        if c.object.is_some() && c.predicate.is_none() && makes_into(c.verb_form.as_deref().unwrap_or("")) {
            c.predicate = Some(Pred { np: c.object.take(), ..Default::default() }); c.object = c.subject.clone();
        } else if c.object.is_some() { c.recipient = c.subject.clone(); } else { c.object = c.subject.clone(); }
        if c.surface_subject.is_none() && c.link.is_some() { c.needs_object = true; }
        c.subject = Some(agent.unwrap_or_else(they_impersonal));
        c.imperative = false;
    }
    if c.recipient.is_some() && !e.s.speech_to.contains(if c.modal.is_some() { c.complement.as_deref().unwrap_or("") } else { c.verb.as_deref().unwrap_or("") }) {
        let r = c.recipient.take().unwrap();
        c.obliques.insert(0, Obl { prep: "to".into(), np: r, join: None });
    }
    if c.hortative { c.mood = Some("HORT".into()); }
    if c.mood.is_none() && c.imperative { c.mood = Some(if c.neg { "PROH" } else { "IMP" }.into()); }
    if c.mood.is_none() && auxes.iter().any(|a| a == "would") { c.mood = Some("IRR".into()); }
    c
}

// ---------------------------------------------------------------------------

const SPEAKER: &str = r"((?:the|a|an|his|her|my|their|our|your|its)\s+(?:[a-z]+\s+){0,2}[a-z]+|he|she|they|we|I|[A-Z][a-z]+(?:\s+[A-Z][a-z]+)?)(?=\s*[,.!?;]|\s*$)";

fn evidence_frames() -> [(&'static str, &'static str); 6] {
    [(r"^(they|people) say,? (that )?", "reported"), (r"^i hear(d)?,? (that )?", "reported"), (r"^i (was|am|'m) told,? (that )?", "reported"),
        (r"^it is said,? (that )?", "reported"), (r"^rumou?r has it,? (that )?", "reported"), (r"^it (seems|seemed|looks|looked),? (like |as if |that )?", "inferred")]
}

fn full_np(part: &[Tok]) -> Option<Np> {
    let (np, j) = rn0(part, 0);
    let np = np?;
    let n = part.iter().filter(|t| !in_list(&t.w, &[".", "!", "?"])).count() as isize;
    let as_verb = |t: &Tok, i: usize| verb_of(&t.w).is_some() && !(is_noun(&t.w) && i > 0 && in_list(&part[i - 1].w, &["my", "your", "our", "his", "her", "their", "the", "a", "dear"]));
    if np.pron.is_none() && j >= n && !part.iter().enumerate().any(|(i, t)| as_verb(t, i)) { Some(np) } else { None }
}
fn command_start(part: &[Tok]) -> bool { part.first().map(|p| verb_of(&p.w).is_some() || in_list(&p.w, &["do", "let", "let us", "never"])).unwrap_or(false) }
fn called_by(np: &Option<Np>) -> bool { np.as_ref().map(|np| np.possessor.as_ref().and_then(|p| p.pron.as_ref()).map(|p| p.person == "1SG").unwrap_or(false) || np.adjs.iter().any(|a| a == "dear") || np.proper.is_some()).unwrap_or(false) }
fn statement_start(part: &[Tok]) -> bool { part.iter().any(|t| verb_of(&t.w).is_some() || in_list(&t.w, &["am", "is", "are", "was", "were", "will"])) }

pub fn analyse_english(text_in: &str) -> Analysis {
    let e = eng();
    let mut missing: Missing = vec![];
    let mut sentences: Vec<Sentence> = vec![];
    let mut text = rl(text_in, r"\[([^\]]+)\]\([^)]*\)", "$1");
    text = rl(&text, r"\s*\(?https?://\S+\)?", "");
    text = rl(&text, &format!(r#"([,!?])(["\x{{201d}}])\s*(said|asked|replied|answered|cried|shouted|whispered|exclaimed|added)\s+{SPEAKER}"#), "$1$2 $4 $3");
    text = rl(&text, &format!(r"(,)\s+(said)\s+{SPEAKER}"), "$1 $3 $2");
    text = rl(&text, r#",(["\x{201d}])\s*(?=(?:he|she|they|we|I|(?:the|a|an|his|her|my|their|our|your)\s+(?:[a-z]+\s+){0,2}[a-z]+|[A-Z][a-z]+(?:\s+[A-Z][a-z]+)?)\s+(?:said|asked|replied|answered|cried|shouted|whispered|exclaimed|added)\b)"#, ".$1 ");
    let mut parts: Vec<String> = vec![];
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let line = rl1(line, r"^\s*=+\s*(.*?)\s*=+\s*$", "$1");
        for c in re(r"(?:[^.!?]|\.(?=\d))+[.!?]?").captures_all(&line) { parts.push(c.whole().to_string()); }
    }
    for part in parts {
        let trimmed = part.trim().to_string();
        if trimmed.is_empty() { continue; }
        let question = trimmed.ends_with('?');
        let mut evidence: Option<String> = None;
        let mut body = trimmed.clone();
        body = rli1(&body, r"^(?:oh|o),?\s+(?=[a-z][^,]*,)", "");
        body = rli(&body, r"\b(am|is|are|was|were|be|been) like\b", "$1 similar to");
        body = rfi(&body, r"\b(am|is|are|was|were) gone\b", |c| {
            let be = c.get(1).to_lowercase();
            let r = match be.as_str() { "am" => "have", "is" => "has", "are" => "have", "was" => "had", _ => "had" };
            format!("{r} gone")
        });
        body = rli(&body, r"\bforever and ever\b", "forever");
        body = rfi(&body, r"\b(am|is|are|was|were) (mine|yours|ours|theirs|hers)\b", |c| {
            let to = match c.get(2).to_lowercase().as_str() { "mine" => "me", "yours" => "you", "ours" => "us", "theirs" => "them", _ => "her" };
            let be = match c.get(1).to_lowercase().as_str() { "am" => "belong", "is" => "belongs", "are" => "belong", "was" => "belonged", _ => "belonged" };
            format!("{be} to {to}")
        });
        body = rli(&body, r"\bmore than (?:words|i) can (?:say|tell)\b", "very much");
        body = rli(&body, r"\b(come|comes|came|coming|go|goes|went|going|run|runs|ran|walk|walks|walked|fly|flies|flew|sail|sails|sailed|return|returns|returned|hurry|hurried|ride|rode) home\b", "$1 to home");
        body = rli(&body, r"\b(me|him|her|us|them|you|it) home\b", "$1 to home");
        body = rf1(&body, r"\b([A-Za-z]+) would rather ([a-z][^.!?,;]*?)(?: than ([a-z][^.!?,;]*?))?(?=[.!?,;]|$)", |c| {
            let who = c.get(1);
            let many = in_list(&who.to_lowercase(), &["i", "you", "we", "they"]) || (test(r"s$", who) && noun_of(&who.to_lowercase()).map(|n| n.plural).unwrap_or(false));
            let b = c.get(3);
            format!("{} {} to {}{}", who, if many { "prefer" } else { "prefers" }, c.get(2), if !b.is_empty() { format!(" and {} not want to {}", if many { "do" } else { "does" }, b) } else { String::new() })
        });
        body = rf1(&body, r"(?i)^the (more|less|[a-z]+er) ([^,]+), the (more|less|[a-z]+er) ([^.!?]+)", |c| {
            let (c1, rest1, c2, rest2) = (c.get(1), c.get(2), c.get(3), c.get(4));
            let comparative = |w: &str| in_list(&w.to_lowercase(), &["more", "less"]) || degree_of(&w.to_lowercase()).is_some();
            let said = |rest: &str, cc: &str| {
                if rest.split_whitespace().any(|w| verb_of(&w.to_lowercase()).is_some() && !is_noun(&w.to_lowercase())) { format!("{rest} {cc}") }
                else { format!("{} {} {}", rest, if test(r"s$", rest.trim()) { "are" } else { "is" }, cc) }
            };
            if comparative(c1) && comparative(c2) { format!("when {}, {}", said(rest1, c1), said(rest2, c2)) } else { c.whole().to_string() }
        });
        body = rli1(&body, r"[,]\s*(is|are|was|were|do|does|did|will|would|can|could|has|have|had|should|must)(n[\x{2019}']t| not)?\s+(it|he|she|they|you|we|i|there)\s*\?$", "?");
        if trimmed.ends_with('!') {
            body = rf1(&body, r"(?i)^what an? ([a-z]+)!$", |c| { let w = c.get(1).to_lowercase(); if adj_of(&w).is_some() || !is_noun(&w) { c.whole().to_string() } else { format!("a great {}!", c.get(1)) } });
            body = rli1(&body, r"^what (an?) ", "$1 very ");
            body = rf1(&body, r"(?i)^how ([a-z]+) (.+?) (is|are|was|were)!$", |c| format!("{} {} very {}!", c.get(2), c.get(3), c.get(1)));
        }
        for (pat, kind) in evidence_frames() {
            if let Some(m) = rei(pat).captures(&body) {
                if body.chars().count() > m.whole().chars().count() + 2 { evidence = Some(kind.into()); body = body[m.end()..].to_string(); break; }
            }
        }
        let mut toks = tokenise(&body);
        if let Some(cue) = toks.iter().find(|t| e.evidence_words.contains_key(&t.w)) {
            if evidence.is_none() { evidence = e.evidence_words.get(&cue.w).cloned(); }
            toks.retain(|t| !e.evidence_words.contains_key(&t.w));
        }
        toks = extract_appositions(extract_relatives(toks, &mut missing), &mut missing);
        let first_comma = toks.iter().position(|t| t.w == ",").map(|x| x as isize).unwrap_or(-1);
        if first_comma > 1 && tw(&toks, 0) == "having" && verb_of(tw(&toks, 1)).is_some() {
            let mut nt = vec![Tok { w: "after".into(), participle: true, ..Default::default() }]; nt.extend(toks[1..].iter().cloned()); toks = nt;
        } else if first_comma > 1 && test(r"ing$", tw(&toks, 0)) && verb_of(tw(&toks, 0)).map(|v| v.tense == "PROG").unwrap_or(false) && toks[(first_comma + 1) as usize..].iter().any(|t| is_verbish(Some(t))) {
            let mut nt = vec![Tok { w: "when".into(), participle: true, ..Default::default() }]; nt.extend(toks.iter().cloned()); toks = nt;
        }
        let nor = toks.iter().any(|t| t.w == "neither nor");
        if nor { toks.retain(|t| t.w != "neither nor"); }
        let mut vocative: Option<Np> = None;
        let mut vocative_at: Option<String> = None;
        let first = toks.iter().position(|t| t.w == ",").map(|x| x as isize).unwrap_or(-1);
        let last = toks.iter().rposition(|t| t.w == ",").map(|x| x as isize).unwrap_or(-1);
        let after: Vec<Tok> = toks[(first + 1) as usize..].to_vec();
        let verb_at = after.iter().position(|t| is_verbish(Some(t))).map(|x| x as isize).unwrap_or(-1);
        let join_at = after.iter().position(|t| t.w == "and" || t.w == "or" || t.w == ",").map(|x| x as isize).unwrap_or(-1);
        let list_goes_on = after.first().map(|t| t.name).unwrap_or(false) && join_at >= 0 && (verb_at < 0 || join_at < verb_at);
        let second = if first >= 0 { toks.iter().enumerate().position(|(i, t)| i as isize > first && t.w == ",").map(|x| x as isize).unwrap_or(-1) } else { -1 };
        let between = if second > first + 1 { full_np(&toks[(first + 1) as usize..second as usize]) } else { None };
        let t0 = tw(&toks, 0).to_string();
        if first > 0 && between.is_some() && (command_start(&toks) || (interj_of(&t0).is_some() && first == 1))
            && !verb_of(&t0).map(|v| in_list(&v.tense, &["PROG", "PST", "PRF"])).unwrap_or(false) && !is_prep(&t0)
            && (called_by(&between) || between.as_ref().unwrap().head.as_ref().map(|h| e.s.addressed.contains(h)).unwrap_or(false) || command_start(&toks[(second + 1) as usize..])) {
            vocative = between; vocative_at = Some("second".into());
            let mut nt: Vec<Tok> = toks[..(first + 1) as usize].to_vec(); nt.extend(toks[(second + 1) as usize..].iter().cloned()); toks = nt;
        } else if first > 0 && !list_goes_on && (command_start(&toks[(first + 1) as usize..]) || (statement_start(&toks[(first + 1) as usize..]) && called_by(&full_np(&toks[..first as usize])))) && full_np(&toks[..first as usize]).is_some() {
            vocative = full_np(&toks[..first as usize]); vocative_at = Some("start".into()); toks = toks[(first + 1) as usize..].to_vec();
        } else if last > 0 && (command_start(&toks) || interj_of(&t0).is_some() || (t0 == "good" && in_list(tw(&toks, 1), &["morning", "evening", "night", "day", "afternoon"]))) && full_np(&toks[(last + 1) as usize..]).is_some() {
            vocative = full_np(&toks[(last + 1) as usize..]); vocative_at = Some("end".into()); toks = toks[..last as usize].to_vec();
        }
        let split = split_clauses(toks);
        let mut clauses: Vec<Clause> = split.iter().enumerate().map(|(k, t)| read_clause(t, &mut missing, question && k == 0)).collect();
        if nor && !clauses.is_empty() { clauses[0].neg = true; }
        let said1: Option<Np> = clauses.get(1).and_then(|c| c.surface_subject.clone().or_else(|| c.subject.clone()));
        if clauses.len() > 1 && clauses[0].imperative && clauses[0].link.is_none() && in_list(&clauses[0].tense, &["PST", "PRF"]) && said1.as_ref().map(|s| !s.impersonal).unwrap_or(false)
            && (clauses[0].object.is_none() || in_list(clauses[0].verb.as_deref().unwrap_or(""), &["call", "name"]) || makes_into(clauses[0].verb_form.as_deref().unwrap_or("")))
            && (test(r"ed$", clauses[0].verb_form.as_deref().unwrap_or("")) || e.irr_verbs.get(clauses[0].verb_form.as_deref().unwrap_or("")).map(|x| x.1 == "PRF").unwrap_or(false)) {
            let t1 = clauses[1].tense.clone();
            let c0 = &mut clauses[0];
            if c0.object.is_some() && c0.recipient.is_none() && (e.s.two_objects.contains(c0.verb.as_deref().unwrap_or("")) || makes_into(c0.verb_form.as_deref().unwrap_or(""))) { c0.recipient = c0.object.clone(); }
            let by = c0.obliques.iter().position(|o| o.prep == "by");
            c0.object = said1.clone(); c0.object_shared = true; c0.passive = true; c0.imperative = false; c0.mood = None; c0.tense = t1;
            c0.subject = Some(match by { Some(b) => c0.obliques.remove(b).np, None => they_impersonal() });
            if c0.recipient.is_some() { let thing = c0.recipient.take(); c0.predicate = Some(Pred { np: thing, ..Default::default() }); }
        }
        if clauses.first().map(|c| c.participle).unwrap_or(false) && clauses.get(1).map(|c| c.subject.is_some()).unwrap_or(false) {
            let (s1, t1) = (clauses[1].subject.clone(), clauses[1].tense.clone());
            let c0 = &mut clauses[0];
            c0.subject = s1; c0.subject_shared = true; c0.imperative = false; c0.mood = None;
            c0.tense = if c0.tense == "PROG" { t1 } else { c0.tense.clone() };
        }
        let mut k = clauses.len();
        while k > 1 {
            k -= 1;
            if clauses[k].comp && clauses[k - 1].said.is_none() { let cl = clauses.remove(k); clauses[k - 1].said = Some(Box::new(cl)); }
        }
        if let Some(v) = &vocative { if v.plural || v.and.is_some() { for c in clauses.iter_mut() { if c.imperative && c.addressee.is_none() { c.addressee = Some("PL".into()); } } } }
        if let Some(ev) = &evidence { for c in clauses.iter_mut() { if !c.question && !c.imperative && c.mood.is_none() { c.evidence = Some(ev.clone()); } } }
        let again = |np: &Np| { let mut n = np.clone(); n.appos = None; n.rel = None; n };
        for k in 1..clauses.len() {
            let prev = clauses[k - 1].clone();
            let prev_subject: Option<Np> = prev.surface_subject.clone().or_else(|| prev.subject.clone());
            {
                let c = &mut clauses[k];
                if c.needs_object && prev_subject.is_some() && c.object.is_none() {
                    c.object = Some(again(prev_subject.as_ref().unwrap())); c.object_shared = true;
                    if c.surface_subject.is_none() { c.surface_subject = prev_subject.clone(); }
                    continue;
                }
                if c.imperative && c.link.is_none() && prev_subject.is_some() && !prev.imperative && in_list(&c.tense, &["PROG", "PST", "PRF"]) {
                    let by = c.obliques.iter().position(|o| o.prep == "by");
                    let vf = c.verb_form.clone().unwrap_or_default();
                    let done = c.tense != "PROG" && c.object.is_none() && (e.irr_verbs.get(&vf).map(|x| x.1 == "PRF").unwrap_or(false) || by.is_some() || (prev.passive && test(r"ed$", &vf) && !prev_subject.as_ref().unwrap().impersonal));
                    c.imperative = false;
                    if matches!(c.mood.as_deref(), Some("IMP") | Some("PROH")) { c.mood = prev.mood.clone(); }
                    if done {
                        c.object = Some(again(prev_subject.as_ref().unwrap())); c.object_shared = true; c.passive = true; c.surface_subject = prev_subject.clone();
                        c.subject = Some(match by { Some(b) => c.obliques.remove(b).np, None => they_impersonal() });
                        c.tense = prev.tense.clone();
                    } else {
                        c.subject = prev_subject.clone(); c.subject_shared = true;
                        if c.tense == "PROG" { c.tense = prev.tense.clone(); }
                    }
                    continue;
                }
            }
            let mut main = k - 1;
            while main > 0 && clauses[main].link.as_ref().map(|l| e.s.subordinate.contains(l)).unwrap_or(false) { main -= 1; }
            let main_subject: Option<Np> = clauses[main].surface_subject.clone().or_else(|| clauses[main].subject.clone());
            let (main_tense, main_mood, main_imp) = (clauses[main].tense.clone(), clauses[main].mood.clone(), clauses[main].imperative);
            let c = &mut clauses[k];
            if c.imperative && c.link.is_none() && (c.finite.as_deref() == Some("aux") || (c.finite.as_deref() == Some("s") && main_tense == "PRS")) && main_subject.is_some() && !main_imp {
                c.imperative = false; c.subject = main_subject.clone(); c.subject_shared = true;
                if matches!(c.mood.as_deref(), Some("IMP") | Some("PROH")) { c.mood = main_mood; }
                continue;
            }
            if c.imperative && c.link.is_some() && prev_subject.is_some() && !prev.imperative && prev.passive && !prev_subject.as_ref().unwrap().impersonal && c.object.is_none()
                && in_list(&c.tense, &["PST", "PRF"]) && participle_form(c.verb_form.as_deref().unwrap_or("")) && !e.s.undone.contains(c.verb.as_deref().unwrap_or("")) {
                let by = c.obliques.iter().position(|o| o.prep == "by" && (o.np.det.is_some() || o.np.proper.is_some() || o.np.possessor.is_some() || o.np.pron.is_some() || o.np.num.is_some() || o.np.and.is_some()));
                c.imperative = false; c.mood = prev.mood.clone(); c.passive = true; c.object = Some(again(prev_subject.as_ref().unwrap())); c.object_shared = true;
                c.surface_subject = prev_subject.clone(); c.tense = prev.tense.clone();
                c.subject = Some(match by { Some(b) => c.obliques.remove(b).np, None => they_impersonal() });
                continue;
            }
            if c.imperative && c.link.is_some() && prev_subject.is_some() && !prev.imperative {
                c.imperative = false; c.subject = prev_subject.clone(); c.subject_shared = true;
                if matches!(c.mood.as_deref(), Some("IMP") | Some("PROH")) { c.mood = prev.mood.clone(); }
                if c.tense == "PRS" && prev.tense != "PRS" && c.finite.is_none() { c.tense = prev.tense.clone(); }
            }
        }
        if question && !clauses.iter().any(|c| c.question || c.wh.is_some()) { if let Some(l) = clauses.last_mut() { l.question = true; } }
        sentences.push(Sentence { english: trimmed, question, clauses, vocative, vocative_at, evidence });
    }
    let _ = opt_eq;
    Analysis { sentences, missing }
}
