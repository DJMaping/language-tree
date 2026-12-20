//! analyseEnglish (translate.js 2243-2430): English text -> sentences of clauses.
use super::clause::{makes_into, read_clause};
use super::data::eng;
use super::lex::*;
use super::np::*;
use super::re::*;
use super::rel::*;
use super::tok::tokenise;
use super::types::*;
use super::v::*;
use super::words::*;
use crate::jo;

const SPEAKER: &str = r"((?:the|a|an|his|her|my|their|our|your|its)\s+(?:[a-z]+\s+){0,2}[a-z]+|he|she|they|we|I|[A-Z][a-z]+(?:\s+[A-Z][a-z]+)?)(?=\s*[,.!?;]|\s*$)";
const EVIDENCE_FRAMES: [(&str, &str); 6] = [(r"^(they|people) say,? (that )?", "reported"), (r"^i hear(d)?,? (that )?", "reported"), (r"^i (was|am|'m) told,? (that )?", "reported"),
    (r"^it is said,? (that )?", "reported"), (r"^rumou?r has it,? (that )?", "reported"), (r"^it (seems|seemed|looks|looked),? (like |as if |that )?", "inferred")];

fn they_impersonal() -> Obj {
    jo! { "det": V::Null, "num": V::Null, "quant": V::Null, "adjs": Arr::new(), "head": V::Null, "pron": jo! { "gloss": "they", "person": "3PL" }, "possessor": V::Null, "plural": false, "and": V::Null, "proper": V::Null, "impersonal": true }
}
fn full_np(part: &[Tok]) -> Option<Obj> {
    let (np, j) = read_np(part, 0, &Miss::default(), true, false);
    let np = np?;
    let n = part.iter().filter(|t| !in_list(&t.w, &[".", "!", "?"])).count();
    let as_verb = |t: &Tok, i: usize| verb_of(&t.w).is_some() && !(is_noun(&t.w) && i > 0 && in_list(&part[i - 1].w, &["my", "your", "our", "his", "her", "their", "the", "a", "dear"]));
    if !np.t("pron") && j >= n && !part.iter().enumerate().any(|(i, t)| as_verb(t, i)) { Some(np) } else { None }
}
fn command_start(part: &[Tok]) -> bool { part.first().map(|p| verb_of(&p.w).is_some() || in_list(&p.w, &["do", "let", "let us", "never"])).unwrap_or(false) }
fn called_by(np: &Option<Obj>) -> bool {
    let Some(np) = np else { return false };
    np.get("possessor").get("pron").get("person").st() == "1SG" || np.arr("adjs").strs().iter().any(|a| a == "dear") || np.t("proper")
}
fn statement_start(part: &[Tok]) -> bool { part.iter().any(|t| verb_of(&t.w).is_some() || in_list(&t.w, &["am", "is", "are", "was", "were", "will"])) }
/// `const { appos, rel, ppAside, ...rest } = np`
fn again(np: &V) -> Obj { let o = np.obj().unwrap().spread(); for k in ["appos", "rel", "ppAside"] { o.del(k); } o }
fn irr_prf(form: &str) -> bool { eng().irr_verbs.get(form).map(|x| x.1 == "PRF").unwrap_or(false) }
fn splice_by(c: &Obj, pred: impl Fn(&V) -> bool) -> Option<V> {
    let obl = c.arr("obliques");
    let by = obl.items().iter().position(|o| pred(o))?;
    let o = obl.0.borrow_mut().remove(by);
    Some(o.get("np"))
}
fn mood_of(c: &Obj) -> V { match c.get("mood") { V::U => V::Null, v => v } }

/// `analyseEnglish(text)` -> `{ sentences, missing }`
pub fn analyse_english(text_in: &str) -> Obj {
    let e = eng();
    let missing = Miss::default();
    let sentences = Arr::new();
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
        let trimmed = crate::js::trim(&part).to_string();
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
                if rest.split(crate::js::is_js_space).any(|w| verb_of(&w.to_lowercase()).is_some() && !is_noun(&w.to_lowercase())) { format!("{rest} {cc}") }
                else { format!("{} {} {}", rest, if test(r"s$", crate::js::trim(rest)) { "are" } else { "is" }, cc) }
            };
            if comparative(c1) && comparative(c2) { format!("when {}, {}", said(rest1, c1), said(rest2, c2)) } else { c.whole().to_string() }
        });
        body = rli1(&body, r"[,]\s*(is|are|was|were|do|does|did|will|would|can|could|has|have|had|should|must)(n[\x{2019}']t| not)?\s+(it|he|she|they|you|we|i|there)\s*\?$", "?");
        if trimmed.ends_with('!') {
            body = rf1(&body, r"(?i)^what an? ([a-z]+)!$", |c| { let w = c.get(1).to_lowercase(); if adj_of(&w).is_some() || !is_noun(&w) { c.whole().to_string() } else { format!("a great {}!", c.get(1)) } });
            body = rli1(&body, r"^what (an?) ", "$1 very ");
            body = rf1(&body, r"(?i)^how ([a-z]+) (.+?) (is|are|was|were)!$", |c| format!("{} {} very {}!", c.get(2), c.get(3), c.get(1)));
        }
        for (pat, kind) in EVIDENCE_FRAMES {
            if let Some(m) = rei(pat).captures(&body) {
                if crate::js::len16(&body) > crate::js::len16(m.whole()) + 2 { evidence = Some(kind.into()); body = body[m.end()..].to_string(); break; }
            }
        }
        let mut toks = tokenise(&body);
        if let Some(cue) = toks.iter().find(|t| e.evidence_words.contains_key(&t.w)) {
            if evidence.is_none() { evidence = e.evidence_words.get(&cue.w).cloned(); }
            toks.retain(|t| !e.evidence_words.contains_key(&t.w));
        }
        toks = extract_appositions(extract_relatives(toks, &missing), &missing);
        let first_comma = toks.iter().position(|t| t.w == ",").map(|x| x as isize).unwrap_or(-1);
        if first_comma > 1 && tw(&toks, 0) == "having" && verb_of(tw(&toks, 1)).is_some() {
            let mut nt = vec![Tok { w: "after".into(), participle: true, ..Default::default() }]; nt.extend(toks[1..].iter().cloned()); toks = nt;
        } else if first_comma > 1 && test(r"ing$", tw(&toks, 0)) && verb_of(tw(&toks, 0)).map(|v| v.tense == "PROG").unwrap_or(false) && toks[(first_comma + 1) as usize..].iter().any(|t| is_verbish(Some(t))) {
            let mut nt = vec![Tok { w: "when".into(), participle: true, ..Default::default() }]; nt.extend(toks.iter().cloned()); toks = nt;
        }
        let nor = toks.iter().any(|t| t.w == "neither nor");
        if nor { toks.retain(|t| t.w != "neither nor"); }
        let mut vocative: Option<Obj> = None;
        let mut vocative_at: Option<&str> = None;
        let first = toks.iter().position(|t| t.w == ",").map(|x| x as isize).unwrap_or(-1);
        let last = toks.iter().rposition(|t| t.w == ",").map(|x| x as isize).unwrap_or(-1);
        let after: Vec<Tok> = toks[((first + 1) as usize).min(toks.len())..].to_vec();
        let verb_at = after.iter().position(|t| is_verbish(Some(t))).map(|x| x as isize).unwrap_or(-1);
        let join_at = after.iter().position(|t| t.w == "and" || t.w == "or" || t.w == ",").map(|x| x as isize).unwrap_or(-1);
        let list_goes_on = after.first().map(|t| t.name).unwrap_or(false) && join_at >= 0 && (verb_at < 0 || join_at < verb_at);
        let second = if first >= 0 { toks.iter().enumerate().position(|(i, t)| i as isize > first && t.w == ",").map(|x| x as isize).unwrap_or(-1) } else { -1 };
        let between = if second > first + 1 { full_np(&toks[(first + 1) as usize..second as usize]) } else { None };
        let t0 = tw(&toks, 0).to_string();
        if first > 0 && between.is_some() && (command_start(&toks) || (is_interj(&t0) && first == 1))
            && !verb_of(&t0).map(|v| in_list(&v.tense, &["PROG", "PST", "PRF"])).unwrap_or(false) && !is_prep(&t0)
            && (called_by(&between) || between.as_ref().unwrap().get("head").as_str().map(|h| e.s.addressed.contains(h)).unwrap_or(false) || command_start(&toks[(second + 1) as usize..])) {
            vocative = between; vocative_at = Some("second");
            let mut nt: Vec<Tok> = toks[..(first + 1) as usize].to_vec(); nt.extend(toks[(second + 1) as usize..].iter().cloned()); toks = nt;
        } else if first > 0 && !list_goes_on && (command_start(&toks[(first + 1) as usize..]) || (statement_start(&toks[(first + 1) as usize..]) && called_by(&full_np(&toks[..first as usize])))) && full_np(&toks[..first as usize]).is_some() {
            vocative = full_np(&toks[..first as usize]); vocative_at = Some("start"); toks = toks[(first + 1) as usize..].to_vec();
        } else if last > 0 && (command_start(&toks) || is_interj(&t0) || (t0 == "good" && in_list(tw(&toks, 1), &["morning", "evening", "night", "day", "afternoon"]))) && full_np(&toks[(last + 1) as usize..]).is_some() {
            vocative = full_np(&toks[(last + 1) as usize..]); vocative_at = Some("end"); toks = toks[..last as usize].to_vec();
        }
        let split = split_clauses(toks);
        let mut clauses: Vec<Obj> = split.iter().enumerate().map(|(k, t)| read_clause(t, &missing, question && k == 0)).collect();
        if nor && !clauses.is_empty() { clauses[0].set("neg", true); }
        let said1 = clauses.get(1).map(|c| c.get("surfaceSubject").or_else(|| c.get("subject"))).unwrap_or(V::U);
        if clauses.len() > 1 {
            let c0 = clauses[0].clone();
            let vf0 = c0.get("verbForm").st().to_string();
            if c0.t("imperative") && !c0.t("link") && in_list(c0.get("tense").st(), &["PST", "PRF"]) && said1.truthy() && !said1.get("impersonal").truthy()
                && (!c0.t("object") || in_list(c0.get("verb").st(), &["call", "name"]) || makes_into(&vf0)) && (test(r"ed$", &vf0) || irr_prf(&vf0)) {
                if c0.t("object") && !c0.t("recipient") && (c0.get("verb").as_str().map(|v| e.s.two_objects.contains(v)).unwrap_or(false) || makes_into(&vf0)) { c0.set("recipient", c0.get("object")); }
                let t1 = clauses[1].get("tense");
                let subj = splice_by(&c0, |o| o.get("prep").st() == "by").unwrap_or_else(|| V::O(they_impersonal()));
                c0.set("object", said1.clone()); c0.set("objectShared", true); c0.set("passive", true); c0.set("imperative", false); c0.set("mood", V::Null); c0.set("tense", t1); c0.set("subject", subj);
                if c0.t("recipient") { let thing = c0.get("recipient"); c0.set("recipient", V::Null); c0.set("predicate", jo! { "np": thing }); }
            }
        }
        if clauses.first().map(|c| c.t("participle")).unwrap_or(false) && clauses.get(1).map(|c| c.t("subject")).unwrap_or(false) {
            let c0 = clauses[0].clone();
            let t = if c0.get("tense").st() == "PROG" { clauses[1].get("tense") } else { c0.get("tense") };
            c0.set("subject", clauses[1].get("subject")); c0.set("subjectShared", true); c0.set("imperative", false); c0.set("mood", V::Null); c0.set("tense", t);
        }
        let mut k = clauses.len();
        while k > 1 {
            k -= 1;
            if clauses[k].t("comp") && !clauses[k - 1].t("said") { let ck = clauses[k].clone(); clauses[k - 1].set("said", ck); clauses.remove(k); }
        }
        if let Some(v) = &vocative { if v.t("plural") || v.t("and") { for c in &clauses { if c.t("imperative") && c.get("addressee").is_nullish() { c.set("addressee", "PL"); } } } }
        if let Some(ev) = &evidence { for c in &clauses { if !c.t("question") && !c.t("imperative") && !c.t("mood") { c.set("evidence", ev.as_str()); } } }
        for k in 1..clauses.len() {
            let c = clauses[k].clone();
            let prev = clauses[k - 1].clone();
            let prev_subject = prev.get("surfaceSubject").or_else(|| prev.get("subject"));
            if c.t("needsObject") && prev_subject.truthy() && !c.t("object") {
                c.set("object", again(&prev_subject)); c.set("objectShared", true); if c.get("surfaceSubject").is_nullish() { c.set("surfaceSubject", prev_subject.clone()); }
                continue;
            }
            let vf = c.get("verbForm").st().to_string();
            if c.t("imperative") && !c.t("link") && prev_subject.truthy() && !prev.t("imperative") && in_list(c.get("tense").st(), &["PROG", "PST", "PRF"]) {
                let by = c.arr("obliques").items().iter().position(|o| o.get("prep").st() == "by");
                let done = c.get("tense").st() != "PROG" && !c.t("object") && (irr_prf(&vf) || by.is_some() || (prev.t("passive") && test(r"ed$", &vf) && !prev_subject.get("impersonal").truthy()));
                c.set("imperative", false);
                if in_list(c.get("mood").st(), &["IMP", "PROH"]) { c.set("mood", mood_of(&prev)); }
                if done {
                    c.set("object", again(&prev_subject)); c.set("objectShared", true); c.set("passive", true); c.set("surfaceSubject", prev_subject.clone());
                    let s = splice_by(&c, |o| o.get("prep").st() == "by").unwrap_or_else(|| V::O(they_impersonal()));
                    c.set("subject", s);
                    c.set("tense", prev.get("tense"));
                } else {
                    c.set("subject", prev_subject.clone()); c.set("subjectShared", true);
                    if c.get("tense").st() == "PROG" { c.set("tense", prev.get("tense")); }
                }
                continue;
            }
            let mut main = k - 1;
            while main > 0 && clauses[main].get("link").as_str().map(|l| e.s.subordinate.contains(l)).unwrap_or(false) { main -= 1; }
            let m = clauses[main].clone();
            let main_subject = m.get("surfaceSubject").or_else(|| m.get("subject"));
            let fin = c.get("finite");
            if c.t("imperative") && !c.t("link") && (fin.st() == "aux" || (fin.st() == "s" && m.get("tense").st() == "PRS")) && main_subject.truthy() && !m.t("imperative") {
                c.set("imperative", false); c.set("subject", main_subject); c.set("subjectShared", true);
                if in_list(c.get("mood").st(), &["IMP", "PROH"]) { c.set("mood", mood_of(&m)); }
                continue;
            }
            if c.t("imperative") && c.t("link") && prev_subject.truthy() && !prev.t("imperative") && prev.t("passive") && !prev_subject.get("impersonal").truthy() && !c.t("object") && in_list(c.get("tense").st(), &["PST", "PRF"]) && participle_form(&vf)
                && !c.get("verb").as_str().map(|v| e.s.undone.contains(v)).unwrap_or(false) {
                let pm = mood_of(&prev);
                let again_s = again(&prev_subject);
                let t = prev.get("tense");
                let s = splice_by(&c, |o| { let n = o.get("np"); o.get("prep").st() == "by" && (n.get("det").truthy() || n.get("proper").truthy() || n.get("possessor").truthy() || n.get("pron").truthy() || n.get("num").truthy() || n.get("and").truthy()) })
                    .unwrap_or_else(|| V::O(they_impersonal()));
                c.set("imperative", false); c.set("mood", pm); c.set("passive", true); c.set("object", again_s); c.set("objectShared", true); c.set("surfaceSubject", prev_subject.clone()); c.set("tense", t); c.set("subject", s);
                continue;
            }
            if c.t("imperative") && c.t("link") && prev_subject.truthy() && !prev.t("imperative") {
                c.set("imperative", false); c.set("subject", prev_subject.clone()); c.set("subjectShared", true);
                if in_list(c.get("mood").st(), &["IMP", "PROH"]) { c.set("mood", mood_of(&prev)); }
                if c.get("tense").st() == "PRS" && prev.get("tense").st() != "PRS" && !c.t("finite") { c.set("tense", prev.get("tense")); }
            }
        }
        if question && !clauses.iter().any(|c| c.t("question") || c.t("wh")) { if let Some(l) = clauses.last() { l.set("question", true); } }
        let cl = Arr::from(clauses.into_iter().map(V::O).collect());
        sentences.push(jo! { "english": trimmed.as_str(), "question": question, "clauses": cl, "vocative": V::from(vocative), "vocativeAt": V::from(vocative_at), "evidence": V::from(evidence) });
    }
    jo! { "sentences": sentences, "missing": Arr::of_strs(&missing.items()) }
}
