//! Analysis, part three: readNP and its helpers (translate.js 1096-1108, 1499-1780).
use crate::an_a::*;
use crate::data::eng;
use crate::lex::*;
use crate::types::*;
use crate::util::*;

pub type Missing = Vec<String>;
pub fn add_missing(m: &mut Missing, w: &str) { if !m.iter().any(|x| x == w) { m.push(w.to_string()); } }

pub fn no_counts(toks: &[Tok], k: isize) -> bool {
    let Some(n) = tk(toks, k + 1) else { return false };
    if at_boundary(Some(n)) || is_pron(&n.w) || aux(&n.w) || in_list(&n.w, &["no", "yes"]) { return false; }
    let after = tw(toks, k + 2);
    if verb_of(&n.w).is_some() && !is_noun(&n.w) && !(test(r"(ing|ed|en)$", &n.w) && is_noun(after)) { return false; }
    !is_conj(&n.w)
}

pub fn quality_t(t: Option<&Tok>) -> bool {
    let Some(t) = t else { return false };
    test(r"^[a-z]+$", &t.w) && (adj_of(&t.w).is_some() || !english_word(&t.w)) && !is_conj(&t.w) && !is_det(&t.w)
}
pub fn noun_ahead(toks: &[Tok], k: isize) -> bool {
    let mut j = k;
    while let Some(t) = tk(toks, j) {
        if !(quality_t(Some(t)) || (in_list(&t.w, &["and", "or", "but"]) && quality_t(tk(toks, j + 1)))) || is_noun(&t.w) { break; }
        j += 1;
    }
    (tk(toks, j).is_some() && is_noun(tw(toks, j))) || (j > k && !english_word(tw(toks, j - 1)))
}
pub fn approx_at(toks: &[Tok], k: isize) -> usize {
    let num = |t: Option<&Tok>| t.map(|t| number_glosses(&t.w).is_some() || t.decimal).unwrap_or(false);
    let year = |k2: isize| {
        let t = tk(toks, k2);
        t.map(|t| test(r"^\d{4}$", &t.w) && !t.grouped).unwrap_or(false) && !is_noun(tw(toks, k2 + 1)) && number_glosses(tw(toks, k2 + 1)).is_none()
    };
    let w = tw(toks, k);
    if eng().approx.contains_key(w) && num(tk(toks, k + 1)) && !year(k + 1) { return 1; }
    if in_list(w, &["more", "less", "fewer"]) && tw(toks, k + 1) == "than" && num(tk(toks, k + 2)) { return 2; }
    0
}

fn ends_np(toks: &[Tok], k: isize) -> bool {
    // (where the phrase ends: a boundary, an auxiliary, a preposition, a conjunction, a verb)
    match tk(toks, k) { None => true, Some(t) => at_boundary(Some(t)) || t.after_comma || aux(&t.w) || is_prep(&t.w) || is_conj(&t.w) || (verb_of(&t.w).is_some() && !is_noun(&t.w)) }
}

fn ends_at(toks: &[Tok], k: isize) -> bool {
    match tk(toks, k) { None => true, Some(t) => at_boundary(Some(t)) || aux(&t.w) || is_prep(&t.w) || is_conj(&t.w) || is_verbish(Some(t)) }
}

fn ordinal_gloss(w: &str) -> Option<&'static String> { ordinal_of(w) }

pub fn read_np(toks: &[Tok], i0: usize, missing: &mut Missing, compound: bool, object_at: bool) -> (Option<Np>, usize) {
    let e = eng();
    let start = i0 as isize;
    let mut i = i0 as isize;
    let mut np = Np::default();
    let mut any = false;
    let mut year_like = false;
    let len = toks.len() as isize;
    let tkw = |k: isize| tw(toks, k).to_string();
    while i < len {
        let t = &toks[i as usize];
        let w = t.w.clone();
        let w = w.as_str();
        let proper = t.proper;
        if w == "while" && (np.proper.is_some() || np.head.is_some()) && np.det.is_none() { break; }
        if in_list(w, &["lie", "lies"]) && np.proper.is_some() && np.head.is_none() && is_prep(tw(toks, i + 1)) { break; }
        if t.after_comma && (t.name || t.proper) && (np.head.is_some() || np.num.is_some() || np.possessor.is_some() || np.dem.is_some() || np.pron.is_some()) { break; }
        if w == "the" || w == "a" || w == "an" {
            if np.head.is_some() || np.pron.is_some() || np.proper.is_some() || np.unknown.is_some() || np.figure.is_some() { break; }
            np.det = Some(if w == "the" { "def" } else { "indef" }.into()); any = true; i += 1; continue;
        }
        if in_list(w, &["this", "that", "these", "those"]) && np.head.is_none() {
            np.dem = Some(if w == "this" || w == "these" { "this" } else { "that" }.into());
            if w == "these" || w == "those" { np.plural = true; }
            any = true; i += 1; continue;
        }
        let next = tk(toks, i + 1);
        if let Some(og) = ordinal_gloss(w) {
            if np.head.is_none() && next.is_some() && (is_noun(&next.unwrap().w) || adj_of(&next.unwrap().w).is_some() || is_quant(&next.unwrap().w)) { np.adjs.push(og.clone()); any = true; i += 1; continue; }
            if (np.det.is_some() || np.possessor.is_some()) && np.head.is_none() { np.adjs.push(og.clone()); if let Some(r) = &t.rel { np.rel = Some(r.clone()); } any = true; i += 1; continue; }
        }
        if w == "only" && (np.det.is_some() || np.possessor.is_some()) && np.head.is_none() && next.is_some() && (is_noun(&next.unwrap().w) || adj_of(&next.unwrap().w).is_some() || is_quant(&next.unwrap().w) || !english_word(&next.unwrap().w)) {
            np.adjs.push(adj_of("single").unwrap_or_else(|| "single".into())); any = true; i += 1; continue;
        }
        if w == "final" && (np.det.is_some() || np.quant.is_some()) && np.head.is_none() && !(next.is_some() && !next.unwrap().name && (is_noun(&next.unwrap().w) || adj_of(&next.unwrap().w).is_some() || (verb_of(&next.unwrap().w).map(|v| v.tense == "PRS").unwrap_or(false) && !test(r"s$", &next.unwrap().w) && !aux(&next.unwrap().w)))) {
            np.adjs.push(adj_of("last").unwrap_or_else(|| "last".into())); np.head = Some("match (game)".into());
            if let Some(r) = &t.rel { np.rel = Some(r.clone()); }
            any = true; i += 1; continue;
        }
        if in_list(w, &["nothing", "something", "someone"]) && np.head.is_none() && np.pron.is_none() {
            if w == "someone" { if np.quant.is_none() { np.quant = Some("some".into()); } np.head = Some("person".into()); } else { np.head = Some(w.into()); }
            if let Some(r) = &t.rel { np.rel = Some(r.clone()); }
            any = true; i += 1; continue;
        }
        if in_list(w, &["top", "bottom"]) && np.head.is_none() && number_glosses(&tkw(i + 1)).is_some() && is_noun(w) {
            np.adjs.push(noun_of(w).unwrap().gloss); any = true; i += 1; continue;
        }
        let near = approx_at(toks, i);
        if near > 0 && np.head.is_none() && np.num.is_none() {
            np.approx = Some(e.approx.get(w).cloned().unwrap_or_else(|| if w == "more" { "more".into() } else { "less".into() }));
            i += near as isize - 1; any = true; i += 1; continue;
        }
        if t.ordinal && np.head.is_none() {
            match w { "1" => np.adjs.push("first".into()), "2" => np.adjs.push("second (ordinal)".into()), "3" => np.adjs.push("third".into()), _ => np.adjs.extend(number_glosses(w).unwrap_or_default()) }
            any = true; i += 1; continue;
        }
        let ng = number_glosses(w);
        if let (Some(ng), true) = (&ng, np.head.is_none()) {
            if t.grouped { np.grouped = true; }
            let np_parts = match &np.num_parts { Some(p) if in_list(&ng[0], &["hundred", "thousand", "million", "billion", "trillion"]) => { let mut v = p.clone(); v.extend(ng.iter().cloned()); v } _ => ng.clone() };
            np.num = Some(np_parts.join(" ")); np.num_parts = Some(np_parts);
            np.figure = if test(r"^\d+$", w) { w.parse::<f64>().ok() } else { None };
            any = true;
            year_like = np.det.as_deref() == Some("def") && np.figure.map(|f| f >= 1000.0 && f < 2100.0).unwrap_or(false) && !t.grouped && np.quant.is_none() && np.adjs.is_empty();
            if np.num.as_deref() != Some("one") && !year_like { np.plural = true; }
            if tw(toks, i + 1) == "of" && (is_det(tw(toks, i + 2)) || is_pron(tw(toks, i + 2))) {
                let (whole, j) = read_np(toks, (i + 2) as usize, missing, true, false);
                if let Some(wh) = whole {
                    np.possessor = Some(Box::new(wh)); i = j as isize - 1;
                    if is_verbish(tk(toks, j as isize)) { i = j as isize; break; }
                }
            }
            i += 1; continue;
        }
        if let Some(mo) = re(r"^month (\d+)$").captures(w) {
            if np.head.is_none() && np.pron.is_none() {
                np.head = Some("moon".into()); np.month = mo.get(1).parse().ok(); any = true;
                if np.num.is_some() { np.day = np.num_parts.clone(); np.num = None; np.num_parts = None; np.plural = false; }
                let nw = tkw(i + 1);
                if let Some(yr) = number_glosses(&nw) { if test(r"^\d+$", &nw) { np.year = Some(yr); i += 1; } }
                i += 1; continue;
            }
        }
        if is_quant(w) && np.head.is_none() && !(w == "no" && !any && !no_counts(toks, i)) {
            if w == "half" && (np.det.is_some() || !np.adjs.is_empty()) && np.quant.is_none() { np.head = Some("half".into()); any = true; i += 1; continue; }
            np.quant = quant_of(w).cloned(); any = true;
            if tw(toks, i + 1) == "of" { i += 1; np.quant_of = true; }
            i += 1; continue;
        }
        if let Some((gloss, person, kind)) = e.pronouns.get(w) {
            if np.head.is_none() && np.pron.is_none() {
                if kind == "poss" || (kind == "objposs" && next.is_some() && (is_noun(&next.unwrap().w) || adj_of(&next.unwrap().w).is_some())) {
                    np.possessor = Some(Box::new(Np { pron: Some(Pron { gloss: gloss.clone(), person: person.clone(), inclusive: false }), ..Default::default() })); any = true; i += 1; continue;
                }
                if any && !np.quant_of { break; }
                np.pron = Some(Pron { gloss: gloss.clone(), person: person.clone(), inclusive: false });
                any = true; i += 1;
                break;
            }
        }
        if w == "'s" && (np.head.is_some() || np.proper.is_some()) {
            let owner = np.clone();
            np.det = None; np.num = None; np.quant = None; np.adjs = vec![]; np.head = None; np.pron = None; np.possessor = Some(Box::new(owner)); np.plural = false; np.proper = None;
            i += 1; continue;
        }
        if t.name && np.figure.map(|f| f >= 1000.0 && f < 10000.0).unwrap_or(false) && !np.grouped && np.det.is_none() && np.head.is_none() && !in_list(w, &["afa", "bfa"]) && !is_unit(w.split(' ').next().unwrap_or("")) { break; }
        if t.name && np.head.is_none() && np.pron.is_none() && np.proper.is_none() {
            np.proper = Some(w.to_string()); any = true;
            if let Some(r) = &t.rel { np.rel = Some(r.clone()); }
            if let Some(a) = &t.appos { np.appos = Some(a.clone()); }
            if let Some(p) = &t.pp_aside { if np.pp.is_none() { np.pp = Some(p.clone()); } }
            if let Some(ks) = &t.kinds {
                let last = noun_of(ks.last().unwrap()).unwrap();
                for x in &ks[..ks.len() - 1] {
                    np.adjs.push(noun_of(x).map(|n| n.gloss).or_else(|| adj_of(x)).unwrap_or_else(|| verb_of(x).unwrap().gloss));
                }
                np.head = Some(last.gloss.clone()); if last.plural { np.plural = true; }
                loop {
                    let Some(n1) = tk(toks, i + 1) else { break };
                    if n1.proper || !is_noun(&n1.w) || is_pron(&n1.w) || aux(&n1.w) { break; }
                    if verb_of(&n1.w).is_some() && test(r"(s|ed)$", &n1.w) && !noun_of(&n1.w).unwrap().plural { break; }
                    if !ends_at(toks, i + 2) { break; }
                    i += 1;
                    let nn = noun_of(&toks[i as usize].w).unwrap();
                    np.adjs.push(np.head.clone().unwrap()); np.head = Some(nn.gloss); np.plural = nn.plural;
                }
            }
            i += 1; continue;
        }
        if (e.s.role_words.contains(w) || (test(r"(?:er|or|ist)$", w) && is_noun(w) && verb_of(w).is_none())) && next.map(|n| n.name).unwrap_or(false) && np.pron.is_none() && !(np.head.is_some() && np.proper.is_some()) {
            if let Some(h) = np.head.take() { np.adjs.push(h); }
            let n = noun_of(w);
            np.head = Some(n.as_ref().map(|n| n.gloss.clone()).unwrap_or_else(|| "player (sport)".into())); if n.as_ref().map(|n| n.plural).unwrap_or(false) { np.plural = true; }
            if np.proper.is_some() && np.possessor.is_none() { np.possessor = Some(Box::new(Np { proper: np.proper.clone(), ..Default::default() })); }
            i += 1;
            let ti = &toks[i as usize];
            np.proper = Some(ti.w.clone());
            if let Some(r) = &ti.rel { np.rel = Some(r.clone()); }
            if let Some(a) = &ti.appos { np.appos = Some(a.clone()); }
            if let Some(p) = &ti.pp_aside { if np.pp.is_none() { np.pp = Some(p.clone()); } }
            any = true; i += 1; continue;
        }
        let prev_w = tw(toks, i - 1);
        if i == start && (is_prep(prev_w) || (object_at && in_list(tw(toks, i + 1), &[",", "and", "or"]))) && verb_of(w).map(|v| v.tense == "PROG").unwrap_or(false) && !is_noun(w) && !is_noun(tw(toks, i + 1)) {
            if let Some(cn) = converted_noun(w) { np.head = Some(cn); any = true; i += 1; continue; }
        }
        if i == start && is_prep(prev_w) && !in_list(prev_w, &["to", "than", "as", "like"]) && !is_conj(prev_w) && verb_of(w).map(|v| v.tense == "PRS").unwrap_or(false) && !test(r"s$", w) && !is_noun(w) && adj_of(w).is_none() && !is_pron(w) && !aux(w)
            && (next.is_none() || at_boundary(next) || is_conj(&next.unwrap().w) || (verb_of(tw(toks, i + 1)).map(|v| v.tense == "PST").unwrap_or(false) && !is_noun(tw(toks, i + 1)))) {
            if let Some(cn) = converted_noun(w) { np.head = Some(cn); any = true; i += 1; continue; }
        }
        // the mean age, live commentary
        if let Some(sense) = e.adj_senses.get(w) {
            if np.head.is_none() && np.pron.is_none() && next.is_some() {
                let nx = &next.unwrap().w;
                if (is_noun(nx) || adj_of(nx).is_some() || (test(r"^[a-z]+$", nx) && !english_word(nx))) && !aux(nx) {
                    if let Some(c) = lex_get(sense).and_then(|v| v.iter().find(|c| c.pos == "adj")) { np.adjs.push(c.gloss.clone()); any = true; i += 1; continue; }
                }
            }
        }
        let noun_next = next.is_some() && (is_noun(&next.unwrap().w) || (adj_of(&next.unwrap().w).is_some() && !is_noun(&next.unwrap().w) && (is_noun(&tkw(i + 2)) || tk(toks, i + 2).map(|t| t.proper).unwrap_or(false))));
        let pv = if np.head.is_none() && np.pron.is_none() && (test(r"(ing|ed|en|wn)$", w) || ((np.det.is_some() || !np.adjs.is_empty()) && !aux(w) && verb_of(w).map(|v| v.tense == "PST" || v.tense == "PRF").unwrap_or(false)))
            && adj_of(w).is_none() && (!is_noun(w) || (test(r"ing$", w) && noun_next)) && !(np.proper.is_some() && np.det.is_none() && test(r"ed$", w)) { verb_of(w) } else { None };
        if let Some(pv) = &pv {
            if in_list(&pv.tense, &["PROG", "PST", "PRF"]) && noun_next && !verb_of(&tkw(i + 1)).map(|v| test(r"PST|PRF", &v.tense)).unwrap_or(false) && !aux(&tkw(i + 1)) {
                np.adjs.push(pv.gloss.clone()); any = true; i += 1; continue;
            }
        }
        if w == "very" && np.head.is_none() && adj_of(&tkw(i + 1)).is_some() { np.adjs.push("very".into()); any = true; i += 1; continue; }
        if np.head.is_none() && np.pron.is_none() && np.proper.is_none() && np.unknown.is_none() && test(r"ly$", w) && ly_adverb(w).is_some() && !is_noun(w) && adj_of(w).is_none() && next.is_some()
            && (adj_of(&next.unwrap().w).is_some() || verb_of(&next.unwrap().w).map(|v| in_list(&v.tense, &["PST", "PRF", "PROG"])).unwrap_or(false))
            && (noun_ahead(toks, i + 1) || is_noun(&tkw(i + 2))) {
            np.adjs.push(ly_adverb(w).unwrap()); any = true; i += 1; continue;
        }
        if in_list(w, &["and", "or", "but"]) && !np.adjs.is_empty() && np.head.is_none() && np.pron.is_none() && np.proper.is_none() && np.unknown.is_none() && quality_t(tk(toks, i + 1)) && noun_ahead(toks, i + 1) { i += 1; continue; }
        if adj_of(w).is_some() && np.head.is_none() && !(is_noun(w) && !(next.is_some() && (next.unwrap().name || is_noun(&next.unwrap().w) || adj_of(&next.unwrap().w).is_some()))) {
            if let Some(dg) = degree_in(w) { np.adjs.push(dg.degree); }
            np.adjs.push(adj_of(w).unwrap());
            if let Some(r) = &t.rel { if np.rel.is_none() { np.rel = Some(r.clone()); } }
            any = true; i += 1; continue;
        }
        let n = noun_of(w);
        let n2 = next.and_then(|x| noun_of(&x.w));
        let after2 = tk(toks, i + 2);
        if compound && n.is_some() && np.head.is_none() && np.proper.is_none() && !n.as_ref().unwrap().plural && test(r"ing$", &tkw(i + 1)) && n2.is_none() && converted_noun(&tkw(i + 1)).is_some() && ends_np(toks, i + 2) {
            np.adjs.push(n.unwrap().gloss); any = true; i += 1; continue;
        }
        if compound && n.is_some() && np.head.is_none() && np.proper.is_none() && !n.as_ref().unwrap().plural && test(r"ing$", &tkw(i + 1)) && verb_of(&tkw(i + 1)).map(|v| v.tense == "PROG").unwrap_or(false)
            && after2.is_some() && is_noun(&after2.unwrap().w) && ends_np(toks, i + 3) {
            np.adjs.push(n.unwrap().gloss); any = true; i += 1; continue;
        }
        if n.is_some() && np.head.is_none() && np.proper.is_none() && test(r"^[a-hj-z]$", &tkw(i + 1)) && next.map(|x| x.proper).unwrap_or(false) {
            let nn = n.as_ref().unwrap();
            if after2.is_some() && is_noun(&after2.unwrap().w) && !at_boundary(after2) { np.adjs.push(nn.gloss.clone()); }
            else { np.head = Some(nn.gloss.clone()); if nn.plural { np.plural = true; } }
            np.label = Some(tkw(i + 1).to_uppercase()); i += 1; any = true; i += 1; continue;
        }
        let in_pp = n2_plural(toks, i) && (aux(&tkw(i + 2)) || (is_prep(tw(toks, start - 1))
            && (at_boundary(after2) || ((is_subject_pron(&tkw(i + 2)) || tkw(i + 2) == "it") && is_verbish(tk(toks, i + 3))))));
        let run_ends = |k: isize| -> bool {
            let mut q = k;
            while let Some(tq) = tk(toks, q) {
                if tq.after_comma || !(is_noun(&tq.w) || (adj_of(&tq.w).is_some() && verb_of(&tq.w).is_none())) || is_pron(&tq.w) || aux(&tq.w) || tq.proper { break; }
                q += 1;
            }
            q > k + 1 && is_noun(tw(toks, q - 1)) && (tk(toks, q).is_none() || ends_np(toks, q) || tk(toks, q - 1).map(|t| t.rel.is_some()).unwrap_or(false))
                && !(k..q - 1).any(|z| noun_of(tw(toks, z)).map(|nn| nn.plural).unwrap_or(false) && adj_of(tw(toks, z)).is_none())
        };
        if compound && n.is_some() && np.head.is_none() && !n.as_ref().unwrap().plural && next.is_some() && test(r"^[a-z][a-z-]*[a-z]$", &tkw(i + 1)) && !english_word(&tkw(i + 1)) && is_noun(&tkw(i + 2)) && (ends_np(toks, i + 3) || tk(toks, i + 2).map(|t| t.rel.is_some()).unwrap_or(false)) {
            np.adjs.push(n.unwrap().gloss); any = true; i += 1; continue;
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
        if compound && n.is_some() && np.head.is_none() && tw(toks, i + 1) == "back" && (tk(toks, i + 2).is_none() || at_boundary(after2) || is_prep(&tkw(i + 2)) || is_conj(&tkw(i + 2))) {
            let nn = n.unwrap();
            np.head = Some(nn.gloss); if nn.plural { np.plural = true; }
            if let Some(r) = &t.rel { np.rel = Some(r.clone()); }
            i += 1; any = true; break;
        }
        if compound && n.is_some() && np.head.is_none() && !n.as_ref().unwrap().plural && n2.is_some() && !next.unwrap().after_comma && !is_pron(&next.unwrap().w)
            && !(verb_of(&next.unwrap().w).is_some() && (!is_noun(&next.unwrap().w) || (test(r"(s|ed)$", &next.unwrap().w) && !in_pp && !(object_at && i == start && test(r"s$", &next.unwrap().w)) && !(test(r"s$", &next.unwrap().w) && verb_later(i + 2)))))
            && (ends_np(toks, i + 2) || in_pp || (after2.is_some() && is_noun(&after2.unwrap().w) && !is_pron(&after2.unwrap().w) && !(verb_of(&after2.unwrap().w).is_some() && test(r"(s|ed)$", &after2.unwrap().w) && !noun_of(&after2.unwrap().w).map(|x| x.plural).unwrap_or(false)) && !n2.as_ref().unwrap().plural && ends_np(toks, i + 3)) || run_ends(i + 1)) {
            np.adjs.push(n.unwrap().gloss); any = true; i += 1; continue;
        }
        if n.is_some() && np.head.is_none() && np.proper.is_some()
            && (verb_of(w).is_none() || (((!np.adjs.is_empty() || np.det.is_some() || (test(r"(?:an|ese|ish)$", np.proper.as_ref().unwrap()) && !test(r"ing$", w))) && !test(r"(s|ed)$", w) && (is_verbish(next) || at_boundary(next) || next.map(|x| is_prep(&x.w)).unwrap_or(false) || next.map(|x| is_pron(&x.w)).unwrap_or(false)))
                || (!test(r"(s|ed)$", w) && verb_of(&tkw(i + 1)).map(|v| v.tense == "PST" || v.tense == "PRF").unwrap_or(false) && !is_noun(&tkw(i + 1))))) {
            let nn = n.unwrap();
            np.head = Some(nn.gloss); if nn.plural { np.plural = true; }
            if let Some(r) = &t.rel { np.rel = Some(r.clone()); }
            if let Some(a) = &t.appos { np.appos = Some(a.clone()); }
            if let Some(p) = &t.pp_aside { if np.pp.is_none() { np.pp = Some(p.clone()); } }
            any = true; i += 1; continue;
        }
        if n.is_some() && np.head.is_none() && np.proper.is_none() {
            let nn = n.unwrap();
            np.head = Some(nn.gloss.clone()); if nn.plural { np.plural = true; } any = true;
            if let Some(r) = &t.rel { np.rel = Some(r.clone()); }
            if let Some(a) = &t.appos { np.appos = Some(a.clone()); }
            if let Some(p) = &t.pp_aside { if np.pp.is_none() { np.pp = Some(p.clone()); } }
            if tw(toks, i + 1) == "of" && tk(toks, i + 2).is_some() {
                let w2 = tkw(i + 2);
                let v2 = verb_of(&w2);
                let cond = !(v2.is_some() && !is_noun(&w2) && !(test(r"(ed|ing|en)$", &w2) && is_noun(&tkw(i + 3))))
                    || (v2.as_ref().map(|v| v.tense == "PROG").unwrap_or(false) && converted_noun(&w2).is_some() && !is_noun(&tkw(i + 3)));
                if cond {
                    let (owner, j) = read_np(toks, (i + 2) as usize, missing, true, false);
                    if let Some(o) = owner {
                        if np.possessor.is_some() { if np.pp.is_none() { np.pp = Some(Box::new(Pp { prep: "of".into(), np: o })); } } else { np.possessor = Some(Box::new(o)); }
                        i = j as isize - 1;
                    }
                }
            }
            i += 1; continue;
        }
        if np.head.is_none() && np.pron.is_none() && !(np.unknown.as_ref().map(|u| test(r"[^s]s$", u)).unwrap_or(false)) && (np.det.is_some() || np.possessor.is_some() || !np.adjs.is_empty() || np.dem.is_some() || np.quant.is_some())
            && !(np.dem.is_some() && np.det.is_none() && np.possessor.is_none() && np.adjs.is_empty() && np.quant.is_none()) && !is_noun(w) && !aux(w) {
            if let Some(cn) = converted_noun(w) {
                np.head = Some(cn);
                if let Some(r) = &t.rel { np.rel = Some(r.clone()); }
                any = true; i += 1; continue;
            }
        }
        if t.score && any && np.head.is_none() && next.is_some() && is_noun(&next.unwrap().w) { np.score = Some(w.to_string()); i += 1; continue; }
        if t.score && any { break; }
        if proper && np.head.is_none() && np.pron.is_none() && np.proper.is_none() {
            np.proper = Some(t.w.clone()); np.head = None; any = true;
            if let Some(r) = &t.rel { np.rel = Some(r.clone()); }
            if let Some(a) = &t.appos { np.appos = Some(a.clone()); }
            if let Some(p) = &t.pp_aside { if np.pp.is_none() { np.pp = Some(p.clone()); } }
            i += 1; continue;
        }
        if np.head.is_none() && np.pron.is_none() && np.proper.is_none() && test(r"^[a-z][a-z-]*[a-z]$", w) && verb_of(w).is_none() && !is_prep(w) && !time_word(w) && !is_conj(w) && !is_wh(w) && !is_interj(w) && !in_list(w, &["not", "to"]) && !aux(w)
            && (any || next.is_none() || verb_of(&tkw(i + 1)).is_some() || is_prep(&tkw(i + 1)) || (i == start && is_prep(prev_w))
                || (i == start && prev_w == "and" && (next.is_none() || in_list(&tkw(i + 1), &[".", "!", "?"])))
                || (is_noun(&tkw(i + 1)) && verb_of(&tkw(i + 1)).is_none() && !test(r"ly$", w))) {
            add_missing(missing, w); any = true;
            let mut k = i + 1;
            while let Some(tk_) = tk(toks, k) {
                let ok = (test(r"^[a-z]+$", &tk_.w) && !is_noun(&tk_.w) && verb_of(&tk_.w).is_none() && !is_prep(&tk_.w) && !is_conj(&tk_.w) && !aux(&tk_.w) && !is_det(&tk_.w))
                    || (in_list(&tk_.w, &["and", "or", "but"]) && quality_t(tk(toks, k + 1)));
                if !ok { break; }
                k += 1;
            }
            if tk(toks, k).is_some() && is_noun(&tkw(k)) && k > i { np.adjs.push(w.to_string()); i += 1; continue; }
            if let Some(u) = np.unknown.take() { np.adjs.push(u); }
            np.head = None; np.unknown = Some(w.to_string());
            if let Some(r) = &t.rel { np.rel = Some(r.clone()); }
            i += 1; continue;
        }
        break;
    }
    if !any { return (None, i as usize); }
    if np.det.as_deref() == Some("def") && !np.adjs.is_empty() && np.head.is_none() && np.pron.is_none() && np.proper.is_none() && np.unknown.is_none() && e.s.people_adjs.contains(np.adjs.last().unwrap())
        && !(np.adjs.len() >= 2 && in_list(&np.adjs[np.adjs.len() - 2], &["most", "more"])) { np.head = Some("people".into()); np.plural = true; }
    if year_like && np.head.is_some() && np.pron.is_none() && np.proper.is_none() { np.year = np.num_parts.take(); np.num = None; np.figure = None; }
    if np.figure.map(|f| f >= 1000.0 || (f >= 100.0 && is_prep(tw(toks, start - 1)))).unwrap_or(false) && np.figure.map(|f| f < 10000.0).unwrap_or(false) && !np.grouped && np.head.is_none() && np.pron.is_none() && np.proper.is_none() && np.unknown.is_none() {
        np.year = np.num_parts.take(); np.num = None; np.head = Some("year".into()); np.plural = false;
    }
    let last_noun = |k: isize| is_noun(tw(toks, k)) && (tk(toks, k + 1).is_none() || in_list(tw(toks, k + 1), &[".", "!", "?", ",", "and", "or"]) || in_list(tw(toks, k + 1), &["is", "are", "was", "were"]));
    let cw = tw(toks, i);
    if in_list(cw, &["and", "or"]) && np.head.is_some() && test(r"ing$", &tkw(i + 1)) && verb_of(&tkw(i + 1)).map(|v| v.tense == "PROG").unwrap_or(false) && !is_noun(&tkw(i + 1)) && converted_noun(&tkw(i + 1)).is_some()
        && (aux(&tkw(i + 2)) || at_boundary(tk(toks, i + 2)) || is_prep(&tkw(i + 2))) {
        np.and = Some(Box::new(Np { head: converted_noun(&tkw(i + 1)), ..Default::default() }));
        if cw == "or" { np.and_link = Some("or".into()); }
        return (Some(np), (i + 2) as usize);
    }
    if in_list(cw, &["and", "or"]) && tk(toks, i + 1).is_some() && (verb_of(&tkw(i + 1)).is_none() || last_noun(i + 1) || (quality_t(tk(toks, i + 1)) && noun_ahead(toks, i + 1))) {
        let (other, j) = read_np(toks, (i + 1) as usize, missing, true, false);
        if let Some(o) = other {
            if cw == "and" || o.head.is_some() || o.pron.is_some() || o.proper.is_some() || o.unknown.is_some() || o.num.is_some() {
                np.and = Some(Box::new(o)); if cw == "or" { np.and_link = Some("or".into()); }
                return (Some(np), j);
            }
        }
    }
    (Some(np), i as usize)
}

fn n2_plural(toks: &[Tok], i: isize) -> bool { noun_of(tw(toks, i + 1)).map(|n| n.plural).unwrap_or(false) }
