//! Analysis, part four: clause splitting and relative clauses / appositions (translate.js 902-1500).
use crate::an_a::*;
use crate::an_clause::read_clause;
use crate::an_np::*;
use crate::data::eng;
use crate::lex::*;
use crate::types::*;
use crate::util::*;

pub fn strip_paren(g: &str) -> String { rl1(g, r"\s*\(.*\)$", "") }
fn conj_w(t: Option<&Tok>) -> bool { t.map(|t| is_conj(&t.w)).unwrap_or(false) }
fn is_dig4(w: &str) -> bool { test(r"^\d{4}$", w) }
fn pron_poss(w: &str) -> bool { eng().pronouns.get(w).map(|p| p.2 == "poss").unwrap_or(false) }
fn tok(w: &str) -> Tok { Tok::word(w) }

fn comp_verb(t: Option<&Tok>) -> bool {
    let Some(t) = t else { return false };
    verb_of(&t.w).map(|v| eng().s.comp_verbs.contains(&strip_paren(&v.gloss))).unwrap_or(false)
}

pub fn complement_at(tokens: &[Tok], i: usize, cur: &[Tok]) -> bool {
    let e = eng();
    let ii = i as isize;
    let mut last: Option<usize> = None;
    for p in (0..cur.len()).rev() {
        let prev = if p > 0 { cur[p - 1].w.as_str() } else { "" };
        let t = &cur[p];
        if verb_of(&t.w).is_some() && !aux(&t.w) && !e.s.dets.contains(prev) && !(is_noun(&t.w) && is_prep(prev)) { last = Some(p); break; }
    }
    let Some(p) = last else { return false };
    if !comp_verb(Some(&cur[p])) { return false; }
    let after = &cur[p + 1..];
    if after.iter().any(|t| verb_of(&t.w).is_some() || is_prep(&t.w)) { return false; }
    let that = tokens[i].w == "that";
    let tw_i = tokens[i].w.as_str();
    let told_wh = is_wh(tw_i) && tw_i != "which"
        && in_list(&strip_paren(&verb_of(&cur[p].w).unwrap().gloss), &["tell", "ask", "show", "teach", "remind", "warn"]) && after.len() <= 4
        && { let (np, j) = read_np(cur, p + 1, &mut vec![], true, false); np.is_some() && j == cur.len() };
    if !that && !after.is_empty() && !told_wh { return false; }
    if is_wh(tw_i) && tw_i != "which" {
        let rest = &tokens[i + 1..];
        let until = rest.iter().position(|t| at_boundary(Some(t)));
        let sl = match until { Some(u) => &rest[..u], None => rest };
        return sl.iter().any(|t| is_verbish(Some(t)));
    }
    let (np, j0) = read_np(tokens, if that { i + 1 } else { i }, &mut vec![], true, false);
    let mut j = j0 as isize;
    while let Some(t) = tk(tokens, j) {
        if (time_word(&t.w) || t.w == "not" || (test(r"ly$", &t.w) && ly_adverb(&t.w).is_some())) && is_verbish(tk(tokens, j + 1)) { j += 1 } else { break }
    }
    let v = tk(tokens, j);
    let (Some(_), Some(v)) = (np, v) else { return false };
    if aux(&v.w) { return true; }
    let pj = tk(tokens, j - 1);
    if !that && is_noun(&v.w) && pj.is_some() && ((adj_of(&pj.unwrap().w).is_some() && !is_noun(&pj.unwrap().w)) || pj.unwrap().proper || pj.unwrap().name) { return false; }
    let _ = ii;
    let Some(vv) = verb_of(&v.w) else { return false };
    that || !e.s.cause_verbs.contains(&verb_of(&cur[p].w).unwrap().gloss) || vv.tense != "PRS"
}

pub fn noun_command(toks: &[Tok], i: isize) -> bool {
    let e = eng();
    let w = tw(toks, i);
    let after = tw(toks, i + 1);
    if tk(toks, i).is_none() || w.is_empty() || verb_of(w).is_some() || is_pron(w) || time_word(w) || in_list(w, &["the", "a", "an"]) || converted_verb(w).is_none() { return false; }
    if let Some(n) = noun_of(w) { if e.s.time_nouns.contains(&n.gloss) && in_list(after, &["later", "ago", "earlier"]) { return false; } }
    if is_prep(after) {
        let (pp, j) = read_np(toks, (i + 2) as usize, &mut vec![], true, false);
        if pp.is_some() && is_verbish(tk(toks, j as isize)) { return false; }
    }
    tk(toks, i + 1).is_none() || is_prep(after) || is_pron(after) || adv_of(after).is_some() || time_word(after) || in_list(after, &["the", "a", "an", "this", "that", ".", "!"])
}

pub fn split_clauses(mut tokens: Vec<Tok>) -> Vec<Vec<Tok>> {
    let e = eng();
    let mut out: Vec<Vec<Tok>> = vec![];
    let mut cur: Vec<Tok> = vec![];
    let after_subject = |toks: &[Tok], k: usize| k > 0 && (in_list(&toks[k - 1].w, &["i", "you", "he", "she", "we", "they"]) || toks[k - 1].w == "it");
    let past_after_noun = |toks: &[Tok], k: usize| k > 0 && test(r"ed$", &toks[k].w) && (is_noun(&toks[k - 1].w) || toks[k - 1].proper) && !is_det(&toks[k - 1].w) && converted_verb(&toks[k].w).is_some();
    let past_opening = |toks: &[Tok], k: usize| (k == 0 || (k == 1 && is_conj(&toks[0].w))) && test(r"ed$", &toks[k].w) && toks.get(k + 1).map(|n| is_det(&n.w) || is_pron(&n.w)).unwrap_or(false);
    let det_through = |toks: &[Tok], k: usize| {
        let mut j = k as isize - 1;
        while j >= 0 && (toks[j as usize].proper || toks[j as usize].name || (adj_of(&toks[j as usize].w).is_some() && verb_of(&toks[j as usize].w).is_none())) { j -= 1; }
        let ends = toks.get(k + 1).map(|n| n.ends || in_list(&n.w, &[".", "!", "?", "of"])).unwrap_or(false);
        j < k as isize - 1 && j >= 0 && is_det(&toks[j as usize].w) && ends && !test(r"(?:s|ed)$", &toks[k].w)
    };
    let plural_after_qualities = |toks: &[Tok], k: usize| {
        if !test(r"[^s]s$", &toks[k].w) || !noun_of(&toks[k].w).map(|n| n.plural).unwrap_or(false) || aux(&toks[k].w) { return false; }
        let mut j = k as isize - 1;
        while j >= 0 && ((adj_of(&toks[j as usize].w).is_some() && verb_of(&toks[j as usize].w).is_none()) || e.adj_senses.contains_key(&toks[j as usize].w)) { j -= 1; }
        j < k as isize - 1 && j >= 0 && (is_det(&toks[j as usize].w) || (number_glosses(&toks[j as usize].w).is_some() && !is_dig4(&toks[j as usize].w)))
    };
    let has_verb = |toks: &[Tok], opening: bool| -> bool {
        toks.iter().enumerate().any(|(k, t)| {
            (verb_of(&t.w).is_some()
                && !(k > 0 && is_det(&toks[k - 1].w) && !aux(&t.w))
                && !(k > 0 && number_glosses(&toks[k - 1].w).is_some() && !is_dig4(&toks[k - 1].w) && is_noun(&t.w) && !aux(&t.w))
                && !plural_after_qualities(toks, k)
                && !(is_noun(&t.w) && !aux(&t.w) && det_through(toks, k)))
                || in_list(&t.w, &["will", "can", "must"])
                || ((after_subject(toks, k) || past_after_noun(toks, k) || past_opening(toks, k)) && converted_verb(&t.w).is_some())
        }) || (opening && toks.len() > 1 && noun_command(toks, 0))
    };
    let noun_seg = |seg: &[Tok]| -> bool {
        !seg.is_empty() && !is_prep(&seg[0].w) && !is_conj(&seg[0].w)
            && (is_det(&seg[0].w) || is_quant(&seg[0].w) || number_glosses(&seg[0].w).is_some() || adj_of(&seg[0].w).is_some() || is_noun(&seg[0].w) || seg[0].proper)
            && is_noun(&seg[seg.len() - 1].w)
            && seg.iter().enumerate().all(|(k, t)| {
                verb_of(&t.w).is_none() || (is_noun(&t.w) && k > 0 && !test(r"(ed|ing)$", &t.w)
                    && (is_det(&seg[k - 1].w) || adj_of(&seg[k - 1].w).is_some() || is_noun(&seg[k - 1].w))
                    && !(test(r"s$", &t.w) && noun_of(&seg[k - 1].w).map(|n| !n.plural).unwrap_or(false) && !e.adj_senses.contains_key(&seg[k - 1].w)))
            })
    };
    let thing_list = |seg: &[Tok]| -> bool {
        !has_verb(seg, false) || noun_seg(seg)
            || (seg.len() >= 2 && test(r"ing$", &seg[0].w) && !in_list(&seg[0].w, &["being", "having", "doing", "getting"])
                && (is_noun(&seg[1].w) || adj_of(&seg[1].w).is_some()) && is_noun(&seg[seg.len() - 1].w)
                && !seg[1..].iter().any(|t| is_verbish(Some(t)) && !is_noun(&t.w)))
    };
    let mut i = 0;
    while i < tokens.len() {
        let t = tokens[i].clone();
        if !cur.is_empty() && !is_conj(&t.w) && !in_list(&t.w, &[",", ":", ";", ".", "!", "?"]) && complement_at(&tokens, i, &cur) {
            out.push(std::mem::take(&mut cur));
            cur = vec![Tok { w: "that".into(), comp: true, ..Default::default() }];
            if t.w == "that" { i += 1; continue; }
        }
        let q_before = if cur.len() >= 2 { Some(&cur[cur.len() - 2]) } else { None };
        if t.w == "," && !cur.is_empty() && adj_of(&cur[cur.len() - 1].w).is_some() && !is_noun(&cur[cur.len() - 1].w) && !cur[cur.len() - 1].proper
            && tokens.get(i + 1).map(|n| !n.proper).unwrap_or(false)
            && q_before.map(|qb| is_det(&qb.w) || is_quant(&qb.w) || number_glosses(&qb.w).is_some() || (adj_of(&qb.w).is_some() && verb_of(&qb.w).is_none()) || pron_poss(&qb.w)).unwrap_or(false)
            && (adj_of(&tokens[i + 1].w).is_some() || (test(r"^[a-z]+$", &tokens[i + 1].w) && !english_word(&tokens[i + 1].w)))
            && !is_noun(&tokens[i + 1].w)
            && [tokens.get(i + 2), tokens.get(i + 3)].iter().any(|x| x.map(|x| is_noun(&x.w) && !verb_of(&x.w).map(|v| v.tense.contains("PST")).unwrap_or(false)).unwrap_or(false)) {
            i += 1; continue;
        }
        let pair = in_list(&t.w, &["and", "or"]) && out.is_empty() && cur.len() == 1 && is_noun(&cur[0].w) && is_noun(tw(&tokens, i as isize + 1)) && in_list(tw(&tokens, i as isize + 2), &["are", "were"]);
        let then_within = t.w == "then" && aux(cur.last().map(|c| c.w.as_str()).unwrap_or("")) && tokens.get(i + 1).map(|n| is_verbish(Some(n)) || in_list(&n.w, &["be", "been"])).unwrap_or(false);
        if t.w == ";" && has_verb(&cur, out.is_empty()) {
            let after = &tokens[i + 1..];
            let cut = after.iter().position(|x| in_list(&x.w, &[",", ";", ":"]));
            let seg = match cut { Some(c) => &after[..c], None => after };
            if after.first().map(|a| is_conj(&a.w)).unwrap_or(false) || has_verb(seg, false) { out.push(std::mem::take(&mut cur)); i += 1; continue; }
        }
        if (is_conj(&t.w) || in_list(&t.w, &[",", ":", ";"])) && !pair && !then_within && has_verb(&cur, out.is_empty()) {
            let rest: Vec<Tok> = tokens[i + 1..].to_vec();
            let lead = if is_conj(&t.w) && rest.first().map(|r| is_conj(&r.w) && is_prep(&r.w)).unwrap_or(false) { 1 } else { 0 };
            let until = rest.iter().enumerate().position(|(k, x)| k >= lead && (is_conj(&x.w) || in_list(&x.w, &[",", ":", ";"])));
            let next: Vec<Tok> = match until { Some(u) => rest[..u].to_vec(), None => rest.clone() };
            let rest1: Vec<&Tok> = next.iter().filter(|x| !is_conj(&x.w) && !in_list(&x.w, &[".", "!", "?"])).collect();
            let last_w = rest1.last().map(|x| x.w.as_str()).unwrap_or("");
            let prev_w = if rest1.len() >= 2 { rest1[rest1.len() - 2].w.as_str() } else { "" };
            let noun_pair = in_list(&t.w, &["and", "or"]) && rest1.len() >= 2 && is_noun(last_w) && (!test(r"s$", last_w) || in_list(last_w, &["species", "series"]))
                && noun_of(prev_w).map(|n| !n.plural).unwrap_or(false) && prev_w != "people"
                && rest1[..rest1.len() - 2].iter().all(|x| is_det(&x.w) || (quality_t(Some(x)) && verb_of(&x.w).is_none() && !is_noun(&x.w)));
            let rest1_owned: Vec<Tok> = rest1.iter().map(|x| (*x).clone()).collect();
            let list_next = t.w == "," && noun_seg(&rest1_owned) && until.map(|u| in_list(&rest[u].w, &["and", "or", ","])).unwrap_or(false)
                && (is_noun(cur.last().map(|c| c.w.as_str()).unwrap_or("")) || cur.last().map(|c| c.proper).unwrap_or(false));
            let mut li = cur.len() as isize - 1;
            while li >= 0 && (cur[li as usize].proper || cur[li as usize].name || in_list(&cur[li as usize].w, &[",", "and"])) { li -= 1; }
            let names_opened = t.w == "and" && next.first().map(|n| n.proper).unwrap_or(false) && li < cur.len() as isize - 3
                && (li < 0 || in_list(&cur[li as usize].w, &["after", "before", "until", "when", "while", "because", "since", "as", "if", "although", "though", "once"]))
                && cur[(li + 1) as usize..].iter().any(|x| in_list(&x.w, &[",", "and"])) && is_verbish(next.get(1));
            if names_opened { cur.push(t.clone()); i += 1; continue; }
            if is_conj(&t.w) && !in_list(&t.w, &["and", "or", "but"]) && rest.first().map(|r| r.proper).unwrap_or(false) {
                let mut k = 0;
                while k < rest.len() && (rest[k].proper || rest[k].name || in_list(&rest[k].w, &[",", "and"])) { k += 1; }
                if k > 2 && is_verbish(rest.get(k)) && !is_noun(&rest[k].w) { out.push(std::mem::take(&mut cur)); cur = vec![t.clone()]; i += 1; continue; }
            }
            let mut probe: Vec<Tok> = next.iter().filter(|x| !is_conj(&x.w)).cloned().collect();
            if let Some(u) = until { if is_conj(&rest[u].w) { probe.push(Tok { w: rest[u].w.clone(), ends: true, ..Default::default() }); } }
            if has_verb(&probe, false) && !(rest1.len() == 1 && is_noun(&rest1[0].w)) && !noun_pair && !list_next {
                out.push(std::mem::take(&mut cur));
                cur = if is_conj(&t.w) { vec![t.clone()] } else { vec![] };
                if t.w == "," && i + 1 < tokens.len() { tokens[i + 1].after_comma = true; }
                i += 1; continue;
            }
        }
        if t.w == "," && !cur.is_empty() && !has_verb(&cur, false) {
            let rest: Vec<Tok> = tokens[i + 1..].to_vec();
            let until = rest.iter().position(|x| is_conj(&x.w) || in_list(&x.w, &[",", ":", ";"]));
            let next: Vec<Tok> = match until { Some(u) => rest[..u].to_vec(), None => rest.clone() };
            let lastc = cur.last().unwrap().clone();
            let names = next.len() == 1 && next[0].name && (lastc.name || (is_noun(&lastc.w) && cur.iter().any(|t| t.w == "with"))) && until.map(|u| in_list(&rest[u].w, &["and", "or", ","])).unwrap_or(false);
            let list_after_opening = names && is_prep(&cur[0].w) && lastc.after_comma;
            if !next.is_empty() && !is_prep(&next[0].w) && thing_list(&next)
                && (is_noun(&next[next.len() - 1].w) || next[next.len() - 1].kinds.is_some() || names || in_list(&next[0].w, &["the", "a", "an", "my", "his", "her", "our", "their"]))
                && (is_noun(&lastc.w) || lastc.proper) && !time_word(&cur[0].w)
                && (!is_prep(&cur[0].w) || list_after_opening || (names && is_conj(&cur[0].w) && cur[1..].iter().all(|x| x.proper || x.name || x.w == "and"))) {
                cur.push(tok("and")); i += 1; continue;
            }
        }
        if t.w == "," && !cur.is_empty() && has_verb(&cur, false) && (is_noun(&cur[cur.len() - 1].w) || cur[cur.len() - 1].proper) {
            let rest: Vec<Tok> = tokens[i + 1..].to_vec();
            let until = rest.iter().position(|x| is_conj(&x.w) || in_list(&x.w, &[",", ":", ";", ".", "!", "?"]));
            let next: Vec<Tok> = match until { Some(u) => rest[..u].to_vec(), None => rest.clone() };
            if !next.is_empty() && thing_list(&next) && !is_prep(&next[0].w) && (is_noun(&next[next.len() - 1].w) || next[next.len() - 1].proper) && until.map(|u| in_list(&rest[u].w, &[",", "and", "or"])).unwrap_or(false) {
                cur.push(tok("and")); i += 1; continue;
            }
        }
        if !in_list(&t.w, &[",", ":", ";"]) { cur.push(t.clone()); }
        else if i + 1 < tokens.len() { tokens[i + 1].after_comma = true; }
        i += 1;
    }
    if !cur.is_empty() { out.push(cur); }
    out
}

pub fn tell_before(toks: &[Tok], h: usize) -> bool {
    let e = eng();
    let mut k = h as isize - 1;
    while k >= 0 && (is_det(&toks[k as usize].w) || (adj_of(&toks[k as usize].w).is_some() && verb_of(&toks[k as usize].w).is_none())) { k -= 1; }
    if k < 0 { return false; }
    verb_of(&toks[k as usize].w).map(|v| e.s.tell_verbs.contains(&strip_paren(&v.gloss))).unwrap_or(false)
}

fn in_np(prev: &str) -> bool {
    let e = eng();
    !prev.is_empty() && (is_det(prev) || is_prep(prev) || number_glosses(prev).is_some() || is_quant(prev) || (adj_of(prev).is_some() && !is_noun(prev)) || (verb_of(prev).is_some() && !aux(prev)))
        && { let _ = e; true }
}

pub fn relative_end(toks: &[Tok], s: usize, h: usize) -> isize {
    let stop = |t: &Tok| at_boundary(Some(t)) || (is_conj(&t.w) && !in_list(&t.w, &["and", "or"]) && !is_prep(&t.w));
    let mut v: isize = -1;
    let mut j = s;
    while j < toks.len() && !stop(&toks[j]) {
        if is_verbish(Some(&toks[j])) && !(is_noun(&toks[j].w) && j > s && in_np(&toks[j - 1].w)) { v = j as isize; break; }
        j += 1;
    }
    if v < 0 { return s as isize; }
    let v = v as usize;
    let mut j = v;
    while j < toks.len() && (aux(&toks[j].w) || toks[j].w == "not" || time_word(&toks[j].w) || adv_of(&toks[j].w).is_some()) { j += 1; }
    if j == v || (j < toks.len() && verb_of(&toks[j].w).is_some() && !is_noun(&toks[j].w)) { j += 1; }
    while tw(toks, j as isize) == "to" && verb_of(tw(toks, j as isize + 1)).is_some() { j += 2; }
    let mut from = h;
    while from > 0 && !at_boundary(Some(&toks[from - 1])) && !is_conj(&toks[from - 1].w) { from -= 1; }
    let main_before = toks[from..h].iter().any(|t| is_verbish(Some(t)));
    let mut end = toks.len();
    let mut k = j;
    while k < toks.len() {
        let t = &toks[k];
        if stop(t) { end = k; break; }
        if in_list(&t.w, &["and", "or", "but"]) && in_list(tw(toks, k as isize + 1), &["who", "which", "that"]) && is_verbish(tk(toks, k as isize + 2)) { return k as isize; }
        if is_conj(&t.w) {
            let after = &toks[k + 1..];
            let until = after.iter().position(|x| at_boundary(Some(x)));
            let seg = match until { Some(u) => &after[..u], None => after };
            if main_before && seg.iter().any(|x| is_verbish(Some(x))) { return k as isize; }
            if !main_before && in_list(&t.w, &["and", "or", "but"]) && is_verbish(tk(toks, k as isize + 1)) {
                k += 1;
                while k + 1 < toks.len() && (aux(&toks[k + 1].w) || toks[k + 1].w == "not") { k += 1; }
                if verb_of(tw(toks, k as isize + 1)).is_some() && aux(&toks[k].w) { k += 1; }
            }
            k += 1; continue;
        }
        let pv = if k > 0 { toks[k - 1].w.as_str() } else { "" };
        if !main_before && (aux(&t.w) || (verb_of(&t.w).is_some() && (!is_noun(&t.w) || !(in_np(pv) || in_list(pv, &["me", "him", "us", "them"]))))) { return k as isize; }
        k += 1;
    }
    if !main_before {
        let mut k = j + 1;
        while k < end {
            if converted_verb(&toks[k].w).is_some() && (is_noun(&toks[k - 1].w) || toks[k - 1].proper) && !in_np(&toks[k - 1].w) { return k as isize; }
            k += 1;
        }
    }
    end as isize
}

pub fn read_relative(w: &str, body_in: &[Tok], head: &Tok, prep: Option<&str>, missing: &mut Missing) -> Option<Rel> {
    let e = eng();
    let mut body: Vec<Tok> = body_in.iter().filter(|t| !in_list(&t.w, &[".", "!", "?"])).cloned().collect();
    if body.is_empty() || !body.iter().any(|t| is_verbish(Some(t)) || converted_verb(&t.w).is_some()) { return None; }
    let plural = noun_of(&head.w).map(|n| n.plural).unwrap_or(false);
    let human: Option<bool> = if in_list(w, &["who", "whom", "whose"]) { Some(true) } else if w == "which" { Some(false) } else { None };
    let gap_pron = Tok::word(if plural { "they" } else if human == Some(true) { "he" } else { "it" });
    let mut trailing: Option<String> = None;
    if prep.is_none() && body.len() > 1 && is_prep(&body[body.len() - 1].w) { trailing = Some(body[body.len() - 1].w.clone()); body.pop(); }
    let time_head = noun_of(&head.w).map(|n| e.s.time_nouns.contains(&n.gloss)).unwrap_or(false);
    let p: Option<String> = prep.map(|s| s.to_string()).or(trailing).or_else(|| if w == "where" { Some("in".into()) } else if w == "when" || (w == "that" && time_head) { Some("at".into()) } else { None });
    if w == "when" && !time_head { return None; }
    if w == "whose" {
        let mut owned = vec![Tok::word(if plural { "their" } else { "his" })];
        owned.extend(body.iter().cloned());
        let (np, j) = read_np(&owned, 0, missing, true, false);
        let np = np?;
        let rest = &owned[j..];
        if rest.first().map(|r| is_verbish(Some(r)) || r.w == "not").unwrap_or(false) {
            return Some(Rel { gap: "possessor".into(), owned: Some("subject".into()), clause: read_clause(&owned, missing, false), word: w.into(), human: Some(true), ..Default::default() });
        }
        let mut c = read_clause(rest, missing, false);
        if c.verb.is_none() || c.object.is_some() || c.subject.is_none() { return None; }
        c.object = Some(np);
        return Some(Rel { gap: "possessor".into(), owned: Some("object".into()), clause: c, word: w.into(), human: Some(true), ..Default::default() });
    }
    let b0 = &body[0];
    let subject_gap = p.is_none() && (is_verbish(Some(b0)) || b0.w == "not" || ((adv_of(&b0.w).is_some() || time_word(&b0.w)) && is_verbish(body.get(1))));
    if subject_gap {
        let again = |k: usize| in_list(tw(&body, k as isize + 1), &["which", "who", "that"]) && is_verbish(tk(&body, k as isize + 2));
        let cut = body.iter().enumerate().position(|(k, t)| k > 0 && in_list(&t.w, &["and", "but", "or"]) && (is_verbish(body.get(k + 1)) || tw(&body, k as isize + 1) == "not" || again(k)));
        let first: Vec<Tok> = match cut { Some(c) if c > 0 => body[..c].to_vec(), _ => body.clone() };
        let mut cl_toks = vec![gap_pron.clone()];
        cl_toks.extend(first);
        let c = read_clause(&cl_toks, missing, false);
        c.verb.as_ref()?;
        let mut more = vec![];
        if let Some(cu) = cut {
            let skip = cu + if again(cu) { 2 } else { 1 };
            let mut mt = vec![gap_pron.clone()];
            mt.extend(body[skip.min(body.len())..].iter().cloned());
            let m = read_clause(&mt, missing, false);
            if m.verb.is_some() { let gap = if m.passive { "object" } else { "subject" }; more.push(RelMore { link: body[cu].w.clone(), clause: m, gap: gap.into() }); }
        }
        let gap = if c.passive { "object" } else { "subject" };
        return Some(Rel { gap: gap.into(), clause: c, word: w.into(), human, more, ..Default::default() });
    }
    let mut c = read_clause(&body, missing, false);
    if c.verb.is_none() || c.subject.is_none() || c.imperative { return None; }
    if let Some(p) = p { return Some(Rel { gap: "oblique".into(), prep: Some(p), clause: c, word: w.into(), human, ..Default::default() }); }
    if c.object.is_some() && c.predicate.is_none() && c.recipient.is_none() && !c.passive && makes_into(c.verb_form.as_deref().unwrap_or("")) {
        c.predicate = Some(Pred { np: c.object.take(), ..Default::default() });
        return Some(Rel { gap: "object".into(), clause: c, word: w.into(), human, ..Default::default() });
    }
    if c.object.is_some() || c.predicate.is_some() { return if w == "that" { None } else { Some(Rel { gap: "oblique".into(), prep: Some("to".into()), clause: c, word: w.into(), human, ..Default::default() }) }; }
    Some(Rel { gap: "object".into(), clause: c, word: w.into(), human, ..Default::default() })
}

pub fn makes_into(w: &str) -> bool {
    in_list(w, &["make", "makes", "made", "making", "call", "calls", "called", "calling", "name", "names", "named", "naming", "elect", "elects", "elected", "crown", "crowned", "consider", "considers", "considered",
        "judge", "judged", "deem", "deemed", "declare", "declared", "appoint", "appointed", "rank", "ranks", "ranked", "ranking", "placing"])
}

pub fn finite_in(toks: &[Tok], h: usize, whole: bool) -> bool {
    let e = eng();
    let mut from = if whole { 0 } else { h };
    while from > 0 && !at_boundary(Some(&toks[from - 1])) && !is_conj(&toks[from - 1].w) { from -= 1; }
    for k in from..h {
        let prevw = if k > 0 { toks[k - 1].w.as_str() } else { "" };
        let ok = aux(&toks[k].w) || (verb_of(&toks[k].w).map(|v| v.tense == "PST" || v.tense == "PRS").unwrap_or(false) && !is_noun(&toks[k].w) && !e.s.dets.contains(prevw)
            && !(k == 0 && test(r"[^s]s$", &toks[k].w) && is_prep(tw(toks, k as isize + 1))));
        if ok { return true; }
    }
    false
}

pub fn participle_form(w: &str) -> bool {
    let e = eng();
    let Some((lemma, tense)) = e.irr_verbs.get(w) else { return test(r"(ed|en|wn|lt)$", w) };
    if tense == "PRF" { return true; }
    if tense != "PST" || e.s.pure_past.contains(w) { return false; }
    !e.irr_verbs.values().any(|(l, t)| l == lemma && t == "PRF")
}

pub fn in_apposition(toks: &[Tok], h: usize) -> bool {
    let mut from = h;
    while from > 0 && !at_boundary(Some(&toks[from - 1])) && !is_conj(&toks[from - 1].w) { from -= 1; }
    if from < 2 { return false; }
    let before = &toks[from - 2];
    toks[from - 1].w == "," && toks.get(from).map(|t| is_det(&t.w)).unwrap_or(false) && (before.proper || (is_noun(&before.w) && verb_of(&before.w).is_none())) && finite_in(toks, from - 1, true)
}

pub fn aux_after(toks: &[Tok], s: usize) -> bool {
    const AUXES: [&str; 16] = ["is", "are", "was", "were", "has", "have", "had", "will", "can", "could", "would", "may", "might", "must", "should", "shall"];
    let mut k = s;
    while k < toks.len() && !at_boundary(Some(&toks[k])) && !(is_conj(&toks[k].w) && !(toks[k].w == "and" && is_det(tw(toks, k as isize + 1)))) {
        if AUXES.contains(&toks[k].w.as_str()) { return true; }
        k += 1;
    }
    tw(toks, k as isize) == "," && AUXES.contains(&tw(toks, k as isize + 1))
}

pub fn verb_after_phrase(toks: &[Tok], s: usize) -> bool {
    if !is_prep(tw(toks, s as isize)) { return false; }
    let (np, j) = read_np(toks, s + 1, &mut vec![], true, false);
    let jt = tk(toks, j as isize);
    let v = if np.is_some() && jt.is_some() && !at_boundary(jt) { verb_of(&jt.unwrap().w) } else { None };
    let Some(v) = v else { return false };
    if !in_list(&v.tense, &["PST", "PRS"]) || is_noun(&jt.unwrap().w) || aux(&jt.unwrap().w) { return false; }
    let next = tk(toks, j as isize + 1);
    next.is_none() || at_boundary(next) || (!is_prep(&next.unwrap().w) && !(adv_of(&next.unwrap().w).is_some() && is_prep(tw(toks, j as isize + 2))) && !is_conj(&next.unwrap().w))
}

fn name_end(toks: &[Tok], k0: isize) -> isize {
    let mut k = k0;
    let the = tw(toks, k) == "the" && tk(toks, k + 1).map(|t| t.proper).unwrap_or(false);
    if the { k += 1; }
    if !tk(toks, k).map(|t| t.proper).unwrap_or(false) { return -1; }
    while tk(toks, k).map(|t| t.proper).unwrap_or(false) { k += 1; }
    if the && is_noun(tw(toks, k)) && !is_prep(tw(toks, k)) { k += 1; }
    k
}

pub fn extract_relatives(mut toks: Vec<Tok>, missing: &mut Missing) -> Vec<Tok> {
    let e = eng();
    let mut r: usize = 1;
    while r < toks.len() {
        let ri = r as isize;
        let w = toks[r].w.clone();
        let w = w.as_str();
        let zero = in_list(w, &["i", "you", "he", "she", "we", "they"]) && is_verbish(toks.get(r + 1))
            && !(is_prep(toks.first().map(|t| t.w.as_str()).unwrap_or("")) && !toks[1..r].iter().any(|t| (is_verbish(Some(t)) && !is_noun(&t.w)) || t.w == ","));
        let vw = verb_of(w);
        let rel_word = e.s.rel_words.contains(w);
        let participle = !zero && !rel_word && toks[r - 1].w == "," && vw.as_ref().map(|v| in_list(&v.tense, &["PST", "PRF"])).unwrap_or(false) && !aux(w);
        let naming = !zero && !participle && in_list(w, &["called", "named", "nicknamed"]) && name_end(&toks, ri + 1) > 0 && is_noun(&toks[r - 1].w) && !is_pron(&toks[r - 1].w) && !toks[r - 1].proper
            && (finite_in(&toks, r - 1, false) || is_verbish(tk(&toks, name_end(&toks, ri + 1))) || aux_after(&toks, name_end(&toks, ri + 1) as usize));
        let reduced = naming || (!zero && !participle && !rel_word && vw.as_ref().map(|v| in_list(&v.tense, &["PST", "PRF"])).unwrap_or(false) && participle_form(w) && !aux(w)
            && (is_prep(tw(&toks, ri + 1)) || in_list(tw(&toks, ri + 1), &["is", "are", "was", "were"]) || (in_list(tw(&toks, ri + 1), &["only", "later", "first", "then"]) && is_prep(tw(&toks, ri + 2))))
            && (toks[r - 1].proper || (is_noun(&toks[r - 1].w) && !is_pron(&toks[r - 1].w)))
            && (finite_in(&toks, r - 1, false) || aux_after(&toks, r + 1) || in_apposition(&toks, r - 1) || (!toks[r - 1].proper && verb_after_phrase(&toks, r + 1))));
        let ing_reduced = !zero && !participle && !reduced && test(r"ing$", w) && vw.as_ref().map(|v| v.tense == "PROG").unwrap_or(false) && !aux(tw(&toks, ri - 2))
            && is_noun(&toks[r - 1].w) && !is_pron(&toks[r - 1].w) && !toks[r - 1].proper && !aux(tw(&toks, ri + 1))
            && (((is_det(tw(&toks, ri + 1)) || tk(&toks, ri + 1).map(|t| t.proper).unwrap_or(false)
                || (adj_of(tw(&toks, ri + 1)).is_some() && !is_noun(tw(&toks, ri + 1)) && is_noun(tw(&toks, ri + 2)))) && aux_after(&toks, r + 1))
                || (is_prep(tw(&toks, ri + 1)) && tw(&toks, ri + 1) != "of" && !noun_of(&toks[r - 1].w).map(|n| e.s.time_nouns.contains(&n.gloss)).unwrap_or(false) && toks[r - 1].w != "penalty" && finite_in(&toks, r - 1, false)));
        if (!rel_word && !zero && !participle && !reduced && !ing_reduced) || (toks[r].proper && !zero) { r += 1; continue; }
        // a second one on the same noun, after "and"
        if in_list(w, &["who", "which", "that"]) && in_list(&toks[r - 1].w, &["and", "but", "or"]) && r >= 2 && toks[r - 2].rel.is_some() {
            let owner = toks[r - 2].clone();
            let mut end = relative_end(&toks, r + 1, r - 2);
            if end < 0 { end = toks.len() as isize; }
            let mut lacking: Missing = vec![];
            let rel2 = read_relative(w, &toks[r + 1..end as usize], &owner, None, &mut lacking);
            if let Some(rel2) = rel2 {
                if in_list(&rel2.gap, &["subject", "object"]) {
                    for m in &lacking { add_missing(missing, m); }
                    let mut nr = (**owner.rel.as_ref().unwrap()).clone();
                    nr.more.push(RelMore { link: toks[r - 1].w.clone(), clause: rel2.clause, gap: rel2.gap });
                    toks[r - 2] = Tok { rel: Some(Box::new(nr)), ..owner };
                    toks.drain(r - 1..end as usize);
                    r = r - 2;
                    r += 1; continue;
                }
            }
        }
        let prep: Option<String> = if !zero && is_prep(&toks[r - 1].w) && in_list(w, &["which", "whom"]) { Some(toks[r - 1].w.clone()) } else { None };
        let comma = !zero && (if prep.is_some() { tw(&toks, ri - 2) == "," } else { toks[r - 1].w == "," });
        let h_i = ri - 1 - (prep.is_some() as isize) - (comma as isize);
        if h_i < 0 { r += 1; continue; }
        let h = h_i as usize;
        let head = toks[h].clone();
        let hw = head.w.as_str();
        let standing = ((e.ordinals.contains_key(hw) || in_list(hw, &["last", "only", "same"]) || degree_of(hw).map(|d| d.degree == "most").unwrap_or(false)
            || adj_of(hw).map(|a| e.s.people_adjs.contains(&a)).unwrap_or(false)) && tw(&toks, h_i - 1) == "the") || hw == "final";
        let unknown_noun = test(r"^[a-z][a-z-]*$", hw) && !english_word(hw) && h > 0
            && (is_det(&toks[h - 1].w) || adj_of(&toks[h - 1].w).is_some() || is_noun(&toks[h - 1].w) || (test(r"^[a-z]+$", &toks[h - 1].w) && !english_word(&toks[h - 1].w)));
        let doing_head = test(r"ing$", hw) && converted_noun(hw).is_some() && h > 0 && (is_det(&toks[h - 1].w) || is_noun(&toks[h - 1].w) || adj_of(&toks[h - 1].w).is_some());
        let some_head = in_list(hw, &["someone", "something", "nothing"]);
        if !(head.proper || standing || unknown_noun || doing_head || some_head || (is_noun(hw) && !is_pron(hw) && !time_word(hw) && number_glosses(hw).is_none())) { r += 1; continue; }
        if (w == "that" || zero) && (e.s.content_nouns.contains(hw) || tell_before(&toks, h)) { r += 1; continue; }
        let is_stop_tok = |t: &Tok, k: usize, toks: &[Tok]| -> bool {
            at_boundary(Some(t)) || is_conj(&t.w) || (is_verbish(Some(t)) && !is_prep(&t.w) && (!is_noun(&t.w) || aux(&t.w))
                && !(in_list(&toks[k - 1].w, &["the", "a", "an", "its", "their", "his", "her", "our", "my", "your"]) && verb_of(&t.w).map(|v| in_list(&v.tense, &["PST", "PRF", "PROG"])).unwrap_or(false) && !aux(&t.w)))
        };
        let mut stop: isize = if naming { name_end(&toks, ri + 1) }
            else if reduced || ing_reduced { toks.iter().enumerate().position(|(k, t)| k > r && is_stop_tok(t, k, &toks)).map(|x| x as isize).unwrap_or(-1) }
            else if comma { toks.iter().enumerate().position(|(k, t)| k > r && at_boundary(Some(t))).map(|x| x as isize).unwrap_or(-1) }
            else { relative_end(&toks, if zero { r } else { r + 1 }, h) };
        if stop < 0 { stop = toks.len() as isize; }
        if reduced && tw(&toks, stop) == "and" && toks[r..stop as usize].iter().any(|t| t.w == "by") && is_det(tw(&toks, stop + 1)) {
            let (pair, j2) = read_np(&toks, (stop + 1) as usize, &mut vec![], true, false);
            if pair.is_some() && aux(tw(&toks, j2 as isize)) { stop = j2 as isize; }
        }
        if (comma || ((reduced || ing_reduced || participle) && tw(&toks, ri - 1) == ",")) && tw(&toks, stop) == "," && tk(&toks, stop + 1).is_some() && !is_verbish(tk(&toks, stop + 1)) {
            let mut k = stop;
            while tw(&toks, k) == "," && tk(&toks, k + 1).is_some() && !is_verbish(tk(&toks, k + 1)) {
                let n = toks.iter().enumerate().position(|(k2, t)| k2 as isize > k && at_boundary(Some(t)));
                match n { Some(n) => k = n as isize, None => break }
            }
            let span: Vec<Tok> = toks[(stop + 1) as usize..(k.max(stop + 1)) as usize].to_vec();
            let things = span.iter().enumerate().all(|(q, t)| (!is_conj(&t.w) || in_list(&t.w, &["and", "or"])) && !(is_prep(&t.w) && (q == 0 || span[q - 1].w == ",")) && !in_list(&t.w, &["who", "whom", "whose", "which", "that"]));
            let to_end = comma && in_list(w, &["which", "who", "whom", "whose"]) && (tk(&toks, k).is_none() || in_list(tw(&toks, k), &[".", "!", "?"]));
            if ((tw(&toks, k) == "," && is_verbish(tk(&toks, k + 1))) || to_end) && things && span.iter().any(|t| t.w == "and") && !span.iter().any(|t| is_verbish(Some(t)) && !is_noun(&t.w) && !t.proper) {
                let mut q = k - 1;
                while q >= stop {
                    if toks[q as usize].w == "," {
                        if in_list(tw(&toks, q + 1), &["and", "or"]) { toks.remove(q as usize); k -= 1; } else { toks[q as usize] = tok("and"); }
                    }
                    q -= 1;
                }
                stop = k;
            }
        }
        let mut lacking: Missing = vec![];
        let at_end = (tk(&toks, stop).is_none() || in_list(tw(&toks, stop), &[".", "!", "?", ";"])) && finite_in(&toks, h, true);
        if participle && !((tw(&toks, stop) == "," && is_verbish(tk(&toks, stop + 1))) || at_end) { r += 1; continue; }
        let ing_aux = |toks: &[Tok]| -> &'static str {
            let found = toks[(stop as usize).min(toks.len())..].iter().find(|t| aux(&t.w)).map(|t| t.w.clone())
                .or_else(|| toks[..r].iter().rev().find(|t| aux(&t.w)).map(|t| t.w.clone()));
            if matches!(found.as_deref(), Some("was") | Some("were") | Some("had")) { "was" } else { "is" }
        };
        let state_aux = |toks: &[Tok]| -> &'static str { if e.s.state_participles.contains(w) { ing_aux(toks) } else { "was" } };
        let stop_u = stop as usize;
        let rel: Option<Rel> = if ing_reduced {
            let mut b = vec![tok(ing_aux(&toks))]; b.extend(toks[r..stop_u].iter().cloned());
            read_relative("which", &b, &head, None, &mut lacking)
        } else if participle || reduced {
            let mut b = vec![tok(state_aux(&toks))]; b.extend(toks[r..stop_u].iter().cloned());
            read_relative("which", &b, &head, None, &mut lacking)
        } else {
            let from = if zero { r } else { r + 1 };
            read_relative(if zero { "that" } else { w }, &toks[from.min(stop_u)..stop_u], &head, prep.as_deref(), &mut lacking)
        };
        let Some(mut rel) = rel else { r += 1; continue };
        if zero {
            let mut from = h;
            let mut to = stop_u;
            while from > 0 && !at_boundary(Some(&toks[from - 1])) && !is_conj(&toks[from - 1].w) { from -= 1; }
            while to < toks.len() && !at_boundary(Some(&toks[to])) && !is_conj(&toks[to].w) { to += 1; }
            let any = toks[from..=h].iter().chain(toks[stop_u.min(toks.len())..to].iter()).any(|t| is_verbish(Some(t)));
            if !any { r += 1; continue; }
            if noun_of(&head.w).map(|n| e.s.time_nouns.contains(&n.gloss)).unwrap_or(false) && tw(&toks, h_i - 1) != "the" { r += 1; continue; }
        }
        for m in &lacking { add_missing(missing, m); }
        rel.restrictive = !comma;
        if head.rel.is_some() && (participle || naming) && in_list(&rel.gap, &["subject", "object"]) {
            let mut nr = (**head.rel.as_ref().unwrap()).clone();
            nr.more.push(RelMore { link: "and".into(), clause: rel.clause.clone(), gap: rel.gap.clone() });
            toks[h] = Tok { rel: Some(Box::new(nr)), ..head.clone() };
        } else { toks[h] = Tok { rel: Some(Box::new(rel)), ..head.clone() }; }
        let to = if comma && tw(&toks, stop) == "," { stop_u + 1 } else { stop_u };
        toks.drain(h + 1..to.min(toks.len()));
        r = h;
        r += 1;
    }
    toks
}

pub fn extract_appositions(mut toks: Vec<Tok>, missing: &mut Missing) -> Vec<Tok> {
    let mut k: usize = 1;
    while k + 2 < toks.len() {
        if toks[k].w != "," { k += 1; continue; }
        let head = toks[k - 1].clone();
        if !(head.proper || (is_noun(&head.w) && !is_pron(&head.w))) { k += 1; continue; }
        let mut lacking: Missing = vec![];
        let ki = k as isize;
        if is_prep(tw(&toks, ki + 1)) && tw(&toks, ki + 1) != "of" {
            let (pp0, mut j2) = read_np(&toks, k + 2, &mut lacking, true, false);
            let mut pp = pp0;
            if pp.is_some() && tw(&toks, j2 as isize) == "," && tk(&toks, j2 as isize + 1).map(|t| t.name).unwrap_or(false) && tw(&toks, j2 as isize + 2) == "," && is_verbish(tk(&toks, j2 as isize + 3)) {
                pp.as_mut().unwrap().appos = Some(Box::new(Np { proper: Some(toks[j2 + 1].w.clone()), ..Default::default() }));
                j2 += 2;
            }
            if let Some(ppn) = &pp {
                if (ppn.head.is_some() || ppn.proper.is_some()) && tw(&toks, j2 as isize) == "," && is_verbish(tk(&toks, j2 as isize + 1)) && !test(r"ing$", tw(&toks, j2 as isize + 1)) && !toks[..k].iter().any(|t| is_verbish(Some(t))) {
                    toks[k - 1] = Tok { pp_aside: Some(Box::new(Pp { prep: toks[k + 1].w.clone(), np: pp.clone().unwrap() })), ..head.clone() };
                    toks.drain(k..(j2 + 1).min(toks.len()));
                    for m in &lacking { add_missing(missing, m); }
                    k += 1; continue;
                }
            }
        }
        if adj_of(tw(&toks, ki + 1)).is_some() && verb_of(tw(&toks, ki + 1)).is_none() && !toks[..k].iter().any(|t| is_verbish(Some(t))) {
            let mut q = k + 1;
            let mut qualities: Vec<Tok> = vec![];
            let quality1 = |t: Option<&Tok>| t.map(|t| adj_of(&t.w).is_some() && verb_of(&t.w).is_none()).unwrap_or(false);
            while q < toks.len() && (quality1(toks.get(q)) || (in_list(&toks[q].w, &["and", "or", "but"]) && !qualities.is_empty()) || (toks[q].w == "," && !qualities.is_empty() && quality1(toks.get(q + 1)))) {
                if quality1(toks.get(q)) { qualities.push(toks[q].clone()); }
                q += 1;
            }
            if tw(&toks, q as isize) == "," && is_verbish(tk(&toks, q as isize + 1)) {
                toks.drain(k..(q + 1).min(toks.len()));
                let n = qualities.len();
                for (z, qt) in qualities.into_iter().enumerate() { toks.insert(k - 1 + z, qt); }
                k = k + n - 1;
                k += 1; continue;
            }
        }
        let or_name = if tw(&toks, ki + 1) == "or" && is_det(tw(&toks, ki + 2)) { 1 } else { 0 };
        let once = if or_name == 0 && in_list(tw(&toks, ki + 1), &["formerly", "previously", "once", "originally", "now"]) && is_det(tw(&toks, ki + 2)) { 1 } else { 0 };
        let (np0, mut j) = read_np(&toks, k + 1 + or_name + once, &mut lacking, true, false);
        let mut np = np0;
        if let Some(n) = np.as_mut() {
            if once == 1 && toks[k + 1].w != "now" { n.adjs.insert(0, adj_of("former").unwrap_or_else(|| "former".into())); }
        }
        if np.is_some() && !head.proper && noun_of(&head.w).map(|n| n.plural).unwrap_or(false) {
            // (a list said again: only after a plural noun)
            while tw(&toks, j as isize) == "," && tk(&toks, j as isize + 1).is_some() && !is_verbish(tk(&toks, j as isize + 1)) {
                let (more, j2) = read_np(&toks, j + 1, &mut lacking, true, false);
                let Some(more) = more else { break };
                if !(more.head.is_some() || more.proper.is_some()) { break; }
                let mut tail = np.as_mut().unwrap();
                while tail.and.is_some() { tail = tail.and.as_mut().unwrap(); }
                tail.and = Some(Box::new(more));
                j = j2;
            }
        }
        let mut pps: Vec<Pp> = vec![];
        if let Some(n) = &np {
            if head.proper && (n.det.is_some() || n.possessor.is_some()) && !toks[k + 1..j.min(toks.len())].iter().any(|t| test(r"ing$", &t.w) && verb_of(&t.w).map(|v| v.tense == "PROG").unwrap_or(false)) {
                let mut jj = j;
                while jj < toks.len() && is_prep(&toks[jj].w) && toks[jj].w != "to" {
                    let (pp, j3) = read_np(&toks, jj + 1, &mut lacking, true, false);
                    let Some(pp) = pp else { break };
                    pps.push(Pp { prep: toks[jj].w.clone(), np: pp });
                    jj = j3;
                }
                if !pps.is_empty() && (jj >= toks.len() || in_list(&toks[jj].w, &[".", "!", "?"])) { j = jj; } else { pps.clear(); }
            }
        }
        let last = (j >= toks.len() || in_list(&toks[j].w, &[".", "!", "?"])) && toks[..k].iter().any(|t| is_verbish(Some(t)));
        let list_opened = {
            let mut found = false;
            let mut q = k as isize - 1;
            while q >= 0 && toks[q as usize].w != "," { if in_list(&toks[q as usize].w, &["with", "like", "include", "includes", "included"]) { found = true; break; } q -= 1; }
            found
        };
        if let Some(n) = &np {
            if list_opened && (head.proper || (is_noun(&head.w) && k >= 2 && toks[k - 2].proper)) && n.proper.is_some() && n.det.is_none() && n.and.is_some() { k += 1; continue; }
        }
        let Some(mut n) = np else { k += 1; continue };
        if n.pron.is_some() || !(n.head.is_some() || n.proper.is_some()) || !(n.det.is_some() || n.proper.is_some() || n.possessor.is_some() || n.label.is_some())
            || (last && n.det.is_none() && n.possessor.is_none() && n.and.is_some()) || !((tw(&toks, j as isize) == "," && is_verbish(tk(&toks, j as isize + 1))) || last) { k += 1; continue; }
        if !pps.is_empty() {
            let mut tail = &mut n;
            while tail.and.is_some() { tail = tail.and.as_mut().unwrap(); }
            let mut it = pps.into_iter();
            let first = it.next().unwrap();
            // (each later one hangs on the one before: pps[q-1].np.pp ??= pps[q])
            let rest: Vec<Pp> = it.collect();
            let mut chain = first;
            // build the chain from the end
            let mut built: Option<Pp> = None;
            for mut p in rest.into_iter().rev() { if let Some(b) = built.take() { if p.np.pp.is_none() { p.np.pp = Some(Box::new(b)); } } built = Some(p); }
            if let Some(b) = built { if chain.np.pp.is_none() { chain.np.pp = Some(Box::new(b)); } }
            tail.pp = Some(Box::new(chain));
        }
        toks[k - 1] = Tok { appos: Some(Box::new(n)), ..head.clone() };
        let upto = if last { j } else { j + 1 };
        toks.drain(k..upto.min(toks.len()));
        for m in &lacking { add_missing(missing, m); }
        k += 1;
    }
    toks
}
