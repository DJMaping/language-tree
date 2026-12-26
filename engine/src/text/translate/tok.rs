//! Analysis, part two: tokenise() (translate.js lines 539-876).
use super::words::*;
use super::data::eng;
use super::lex::*;
use super::types::*;
use super::re::*;
use crate::fx::HashSet;

fn quality_w(w: &str) -> bool { adj_of(w).is_some() || adv_of(w).is_some() || ly_adverb(w).is_some() || is_quant(w) }
const ADV_KNOWN: &str = "commonly|also|locally|widely|popularly|often|sometimes|historically|formerly|officially|usually|generally";

thread_local! { static SENSE_PAT: std::cell::RefCell<Option<String>> = std::cell::RefCell::new(None); }
fn sense_re_pattern() -> String {
    let mut keys: Vec<&String> = eng().senses_list.iter().map(|(k, _)| k).collect();
    // (JS sort is stable: equal lengths keep the table's order)
    keys.sort_by(|a, b| b.chars().count().cmp(&a.chars().count()));
    let alt: Vec<String> = keys.iter().map(|k| k.split_whitespace().map(|p| regex::escape(p)).collect::<Vec<_>>().join(r"\s+")).collect();
    format!(r"(?<![\w-])({})(?![\w-])", alt.join("|"))
}

pub fn tokenise(sentence_in: &str) -> Vec<Tok> {
    let e = eng();
    let mut sentence = rf1(sentence_in, r"^\s*To ([a-z]+)\b([^,]{0,60}), (.+?)([.!?]?)\s*$", |c| {
        let v = c.get(1);
        if is_verb(v) && !is_noun(v) { format!("{} to {}{}{}", c.get(3), v, c.get(2), c.get(4)) } else { c.whole().to_string() }
    });
    sentence = rl1(&sentence, r"^\s*(?:First|Firstly), ", "In the beginning, ");
    sentence = rli1(&sentence, r"^\s*(?:First|Firstly) (?=(?:the|a|an|his|her|their|its|our|my|we|i|you|he|she|they|it)\b)", "In the beginning, ");
    sentence = rli1(&sentence, r"^\s*(?:Second|Secondly|Third|Thirdly),? (?=(?:the|a|an|his|her|their|its|our|my|we|i|you|he|she|they|it)\b)", "Then, ");
    sentence = sentence.replace("&nbsp;", " ").replace("&ndash;", "\u{2013}").replace("&mdash;", ", ").replace("&amp;", " and ");
    sentence = rl(&sentence, r"\[([^\]]+)\]\([^)]*\)", "$1");
    sentence = rl(&sentence, r"\s*\(?https?://\S+\)?", "");
    sentence = rfi(&sentence, r"\bwikipedia:(\S+)", |c| c.get(1).replace('_', " "));
    sentence = rl(&sentence, r"\s[-\u{2013}\u{2014}]\s", ", ");
    sentence = rli(&sentence, r"\s*\(\s*(?:(?:around|about|approximately|roughly|nearly|over|c\.|ca\.)\s*)?[\u{2212}-]?[\d,.]+\s*(?:sq\.?\s*|square\s+)?(?:mi\u{b2}|mi2|mi|km|km2|km\u{b2}|miles|kilometres|kilometers|metres|meters|ft|acres|in|inches|\u{b0}\s*[CF])\s*\)", "");
    sentence = rli(&sentence, r"\s*\(((?:excluding|including|except|besides|without)\s[^(),;]{1,70})\)", " $1");
    sentence = rli(&sentence, r"\s*\(((?:the|a|an|his|her|its|their|[a-z]+ing|[a-z]+ed)\s[^(),;]{1,70})\)", ", $1,");
    sentence = rl(&sentence, r",\s*(?=[.!?;:,])", "");
    sentence = rl(&sentence, r"\s*\((?=[A-Za-z0-9]*[A-Z0-9][a-z]*[A-Z0-9])[A-Z][A-Za-z0-9]{1,6}\)", "");
    sentence = rli(&sentence, r"\b(late|early|mid)-(\d)", "$1 $2");
    sentence = rl(&sentence, r"\b(in|by|until|from|since|during) (?:the )?mid (?=\d|the\b|[a-z]+(?:th|st|nd|rd) century)", "$1 the middle of ");
    sentence = rf(&sentence, r"\b([Ll]ast|[Nn]ext) (week|month|winter|summer|spring|autumn|night|century|decade|season|morning|evening)\b", |c| {
        if prev_word_in(c.before(), &["the", "this", "that", "its", "his", "her", "their", "our", "my", "your", "a", "an"]) { return c.whole().to_string(); }
        let w = c.get(1);
        let first = w.chars().next().unwrap();
        format!("{} the {} {}", if first.is_uppercase() { "In" } else { "in" }, if testi(r"^l", w) { "previous" } else { "next" }, c.get(2))
    });
    sentence = rf(&sentence, r"\bso ([a-z]+) that (?=(?:the|a|an|he|she|it|they|we|i|you|people|many|nobody|no|everyone|some|his|her|its|their|our|my)\b)", |c| {
        let a = c.get(1);
        if adj_of(a).is_some() || a == "much" || a == "many" { format!("very {a}, so ") } else { c.whole().to_string() }
    });
    sentence = rl(&sentence, r"\blied\b", "told lies");
    sentence = rl(&sentence, r", and (?:specifically|especially|particularly|notably|above all) ([^,]{1,40}), ", " and $1 ");
    sentence = rf(&sentence, r"\b(was|were) (?:not )?able to\b", |c| if c.whole().contains("not") { "could not".into() } else { "could".into() });
    sentence = rf(&sentence, r"\b(is|are|am) (?:not )?able to\b", |c| if c.whole().contains("not") { "cannot".into() } else { "can".into() });
    sentence = rf(&sentence, r"\b(as|than|from|like|is|was|are|were|and|or) (mine|yours|ours|theirs|hers)\b", |c| {
        let p = match c.get(2) { "mine" => "my", "yours" => "your", "ours" => "our", "theirs" => "their", _ => "her" };
        format!("{} {} one", c.get(1), p)
    });
    sentence = rl(&sentence, r"\b(is|are|was|were), ((?:at|in|on|by|for|during|after|before|from)\s[^,]{1,40}), ([a-z]+(?:ed|en))\b", "$1 $3 $2");

    sentence = rli1(&sentence, r"^\s*(?:Note|NB|N\.B\.)\s*:\s*", "");
    sentence = rl(&sentence, r", bounded by\b", ", bordered by");
    sentence = ordinal_words(&borders_each(&sentence));
    sentence = rf(&sentence, r"\b(north|south|east|west)\s+(?=\p{Lu}\p{Ll})", |c| format!("{}ern ", c.get(1)));
    sentence = mark_months(&sentence);
    sentence = rl(&sentence, r"\b(\d{1,2})\s+(to|and)\s+(\d{1,2})\s+(month_\d+)", "$1 $4 $2 $3 $4");
    sentence = rf(&sentence, r"\b(\d+)(?:st|nd|rd|th)(?:-|\b)(?!\s*(?:of\s+)?month_)", |c| format!("ordinalz{} ", letters(c.get(1))));
    sentence = rl(&sentence, r"\b(\d+)(st|nd|rd|th)\b", "$1");
    sentence = rl(&sentence, r"(\d),(?=\d{3}\b)", "$1\u{a7}");
    sentence = rf(&sentence, r"\b(\d+)\s*[\u{2013}-]\s*(\d+)\b", |c| format!("scorez{}z{}", letters(c.get(1)), letters(c.get(2))));
    sentence = rf(&sentence, r"\b(\d+)\.(\d+)\b", |c| format!("decimalz{}z{}", letters(c.get(1)), letters(c.get(2))));
    sentence = rf(&sentence, r"\b(\d{3}0|\d0)s\b", |c| format!("decadez{}", letters(c.get(1))));

    let mut s = format!(" {} ", sentence.to_lowercase());
    s = rl(&s, r"\b(it|he|she|that|what|where|who|there|here|how|this)[\u{2019}']s\b", "$1 is");
    s = rl(&s, r"\byou all\b", "yall");
    s = rl(&s, r"\b(all|both) of you\b", "yall");
    s = rl(&s, r"\byou two\b(?!\s+[a-z]+s\b)", "yall");
    s = rl(&s, r"\blet[\u{2019}']s\b", "let_us");
    s = rl(&s, r"\blet us\b", "let_us");
    s = rl(&s, r"\b([a-z]+)-most\b", "$1 most");
    s = rl(&s, r"\btoday[\u{2019}']s\b", "the modern");
    s = rl(&s, r"\b(?:quadrennial|biennial)\s+(?!(?:is|was|are|were|and|or|in|of)\b)(?=[a-z])", "regular ");
    s = rl(&s, r"\bannual\s+(?!(?:is|was|are|were|and|or|in|of)\b)(?=[a-z])", "year ");
    {
        let snap = s.clone();
        s = rf(&snap, r"([a-z]s)[\u{2019}'](?=\s+[a-z])", |c| if test(r"(^|\s)['\u{2018}][a-z]", c.s) { c.whole().to_string() } else { format!("{} 's", c.get(1)) });
    }
    s = rl(&s, r"[\u{2019}']s\b", " 's");
    s = rl(&s, r"n[\u{2019}']t\b", " not");
    s = rl(&s, r"\bwo not\b", "will not");
    s = rl(&s, r"[\u{2019}']ll\b", " will");
    s = rl(&s, r"[\u{2019}']re\b", " are");
    s = rl(&s, r"[\u{2019}']m\b", " am");
    s = rl(&s, r"[\u{2019}']ve\b", " have");
    s = rl(&s, r"[\u{2019}']d\b", " would");

    s = rf(&s, r"(\S+) used to ([a-z]+)", |c| {
        let (before, v) = (c.get(1), c.get(2));
        if is_verb(v) && !aux(v) && !in_list(before, &["is", "are", "was", "were", "be", "been", "am"]) { format!("{before} did {v}") } else { c.whole().to_string() }
    });
    for (pat, to) in crate::text::english::REWRITES { s = rl(&s, pat, to); }
    s = rf(&s, r"\b(too|so) ([a-z]+)", |c| if quality_w(c.get(2)) { format!("very {}", c.get(2)) } else { c.whole().to_string() });
    s = rl(&s, r"\bsuch (an?) ", "$1 very ");
    s = rl(&s, r"\bas soon as\b", "when");
    s = rf(&s, r"\bas far as\b(?= (?:the|a|an|his|her|its|their|our|my|\p{Lu}))", |c| if prev_word_in(c.before(), &["is", "are", "was", "were", "be", "been", "am"]) { c.whole().to_string() } else { "to".into() });
    s = rf(&s, r"\bas ([a-z]+) as\b", |c| if quality_w(c.get(1)) { format!("{} like", c.get(1)) } else { c.whole().to_string() });
    s = rl(&s, r"\bas well as\b", "and");
    s = rl(&s, r"\bresulted in\b", "caused");
    s = rl(&s, r"\bresulting in\b", "causing");
    s = rl(&s, r"\b(would|will|could|can|may|might|to|did|does|do) result in\b", "$1 cause");
    s = rl(&s, r"\bto date\b(?! (?:the|a|an|of|from)\b)", "until now");
    s = rl(&s, r"\balbeit\b", "although");
    s = rl(&s, r"\b(\d{3,4}), (?=\d{3,4}\b(?!,\d))", "$1 and ");
    s = rl(&s, r"\bthe seat of\b", "the centre of");
    s = rf(&s, r", as (it|they|he|she|we|this|there) (is|are|was|were|has|have|had|does|did|can|could|will|would|[a-z]+s)\b", |c| {
        let v = c.get(2);
        if aux(v) || verb_of(v).map(|x| x.tense == "PRS").unwrap_or(false) || (converted_verb(v).is_some() && verb_of(v).is_none()) { format!(", because {} {}", c.get(1), v) } else { c.whole().to_string() }
    });
    s = rl(&s, r"\bneither (.+?) nor ", "neither_nor $1 and ");
    s = rl(&s, r"\beither (?=.+?\bor\b)", "");
    if test(r"\b(?:has|have|had)\s+(?:not\s+|never\s+|always\s+)?(?:been|[a-z]+(?:ed|en|wn|ght|ung|ne))\b", &s) {
        s = rf(&s, r"\b(?:ever )?since (?=((?:i|you|he|she|it|we|they|(?:the|its|their|his|her|our|my|a|an)(?: [a-z]+){1,3})) ([a-z]+)\b)", |c| {
            let v = c.get(2);
            if aux(v) || (verb_of(v).map(|x| x.tense == "PST").unwrap_or(false) && !is_noun(v)) { "from the time when ".into() } else { c.whole().to_string() }
        });
    }
    s = rl(&s, r"\b(?:ever )?since (?=(?:the|its|their|his|her|our|my|your|a|an|this|these|those)\b|\d|month_)", "from ");
    s = rl(&s, r"\b(has|have|had) since ((?:been|become|[a-z]+ed|grown|risen|fallen|gone)\b[^,.;!?]*?)(?=\s*(?:[,.;!?]|\band\b|\bbut\b|\bthough\b|\balthough\b|$))", "$1 $2 since then");
    s = rl(&s, r"\b(has|have|had|is|are|was|were) generally (?=[a-z]+(?:ed|en)\b)", "$1 usually ");
    s = rl(&s, r"\b(\d[\d\u{a7}]*|decimalz[a-j]+z[a-j]+) cautions\b", "$1 yellow cards");
    s = rl(&s, r"\b(\d[\d\u{a7}]*) dismissals\b", "$1 red cards");
    s = rl(&s, r"\b(?:ever )?since then\b", "from that time");
    s = rf(&s, r"\b(?:ever )?since (?=([^,.;:!?]*))", |c| {
        let rest = c.get(1).to_lowercase();
        let ws: Vec<String> = re(r"[a-z]+").captures_all(&rest).iter().map(|m| m.whole().to_string()).collect();
        let finite = ws.iter().any(|w| aux(w) || (is_verb(w) && !is_noun(w) && adj_of(w).is_none() && verb_of(w).unwrap().tense != "PROG"));
        if !ws.is_empty() && !finite { "from ".into() } else { c.whole().to_string() }
    });
    s = rf(&s, r"\b(?:(is|are) )?(the (?:first|second|third|fourth|fifth|sixth|seventh|eighth|ninth|tenth|last|next|only)(?: [a-z'-]+){0,6}?) to (be )?([a-z]+)\b", |c| {
        let (cop, np, be, v) = (c.get(1), c.get(2), c.get(3), c.get(4));
        if np.split(' ').skip(2).any(|x| is_verb(x) && !is_noun(x)) { return c.whole().to_string(); }
        let lead = if !cop.is_empty() { format!("{cop} {np}") } else { np.to_string() };
        if !be.is_empty() { return format!("{lead} that {} {v}", if !cop.is_empty() { "has been" } else { "was" }); }
        match verb_of(v) {
            Some(x) if x.tense == "PRS" && !aux(v) => format!("{lead} that {}{}", if !cop.is_empty() { "has " } else { "" }, english_past(v)),
            _ => c.whole().to_string(),
        }
    });
    s = rl(&s, r"\band then\b", "then");
    s = rl(&s, r"\band (?=(?:although|though|when|if|because|while|after|before|until|unless)\b)", "");
    s = rl(&s, r"\b(the (?:first|second|third|last|only|next) time) (?=(?:the|a|an|his|her|their|its|our|my|he|she|they|we|i|you|it)\b)", "$1 when ");
    s = rl(&s, r"\bsquare (kilomet(?:re|er)s?|miles?|met(?:re|er)s?)\b", "sq $1");
    s = rl(&s, r",? (?:and )?(?:formerly|historically|once|originally|previously|initially) known as ", ", which was known as ");
    s = rf(&s, &format!(r" (?:(?:{ADV_KNOWN}) )?known as "), |c| {
        let b = c.before();
        let mut blocked = ends_word_in(b, &["is", "are", "was", "were", "be", "been", "being", "became", "become"]) || ends_word_in(b, &ADV_KNOWN.split('|').collect::<Vec<_>>());
        // (`\b,`: a comma right after a word character)
        if b.ends_with(',') && b[..b.len() - 1].chars().last().map(|c| c.is_ascii_alphanumeric() || c == '_').unwrap_or(false) { blocked = true; }
        if blocked { c.whole().to_string() } else { " that is called ".into() }
    });
    s = rl(&s, &format!(r", (?:{ADV_KNOWN}) known as "), ", known as ");
    s = rl(&s, &format!(r", and (?:(?:{ADV_KNOWN}) )?(?:that is called|known as) "), ", known as ");
    s = rl(&s, r", having been ", ", because had been ");
    s = rf(&s, r"having been\b", |c| {
        let b = c.before();
        let ok = b.ends_with(' ') && b[..b.len() - 1].chars().last().map(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '\u{a7}' || ch == ')').unwrap_or(false);
        if ok { "had been".into() } else { c.whole().to_string() }
    });
    {
        let snap = sentence.clone();
        s = rf(&s, r"\bwith ((?:each|every|one|the|all|both|two|three|four|its|their|his|her)(?: [a-z'-]+){1,3}?) ([a-z]+ing)\b", |c| {
            let (np, ing) = (c.get(1), c.get(2));
            let words: Vec<&str> = np.split(' ').collect();
            let last = words[words.len() - 1];
            if verb_of(ing).map(|v| v.tense != "PROG").unwrap_or(true) || words.iter().any(|x| aux(x) || is_conj(x) || is_prep(x)) || !is_noun(last) { return c.whole().to_string(); }
            let plural = test(r"^(all|both|two|three|four)$", words[0]) || noun_of(last).unwrap().plural;
            format!("while {} {} {}", np, if plural { "were" } else { "was" }, ing)
        });
        let full = s.clone();
        s = rf(&full, r"\bwith ([a-z][a-z'-]*) ([a-z]+ing)\b(?! [a-z]+s\b(?! (?:the|a|an)\b))", |c| {
            let (name, ing) = (c.get(1), c.get(2));
            let cap = format!("{}{}", cap_first(&name[..1]), &name[1..]);
            if test(&format!(r"\bwith {cap} {ing}\b"), &snap) && verb_of(ing).map(|v| v.tense == "PROG").unwrap_or(false) && !english_word(name) {
                let upto = &c.s[..c.start()];
                let has_is = test(r"\b(?:is|are|has|have)\b", upto);
                let has_was = test(r"\b(?:was|were|had)\b", upto);
                format!("while {} {} {}", name, if has_is && !has_was { "is" } else { "was" }, ing)
            } else { c.whole().to_string() }
        });
    }
    s = rl(&s, r"\bfollowing (?=(?:the|a|an|his|her|their|its|this|that|these|those)\b|\d)", "after ");
    s = rl(&s, r"\bthe following (day|week|month|year|season|summer|winter|spring|autumn)\b", "after a $1");
    s = rl(&s, r"\bthe following\b", "the next");
    s = rf(&s, r"\b(is|are|was|were) responsible for\b", |c| match c.get(1) { "is" => "leads", "are" => "lead", _ => "led" }.into());
    s = rl(&s, r"\b(is|are|was|were) ([a-z]+ly) (derived from|descended from|bounded by|reflected in)\b", "$1 $3 $2");
    s = rf(&s, r"\b(is|are|was|were) (derived from|descended from|bounded by|reflected in)\b", |c| {
        let (b, what) = (c.get(1), c.get(2));
        let verb: [&str; 4] = match what { "derived from" | "descended from" => ["comes", "come", "came", "from"], "bounded by" => ["touches", "touch", "touched", ""], _ => ["shows", "show", "showed", "in"] };
        format!("{}{}", match b { "is" => verb[0], "are" => verb[1], _ => verb[2] }, if !verb[3].is_empty() { format!(" {}", verb[3]) } else { String::new() })
    });
    s = rl(&s, r"\b(is|are|was|were) (first|last) ([a-z]+ed)\b", "$1 $3 $2");
    s = rf(&s, r"\bfirst ([a-z]+(?:ed|en))\b", |c| {
        if c.before().ends_with("the ") { return c.whole().to_string(); }
        let v = c.get(1);
        let next = re(r"^\s+([a-z]+)").captures(c.after()).map(|m| m.get(1).to_string());
        let nxt_noun = next.as_ref().map(|n| is_noun(n) && !is_prep(n)).unwrap_or(false);
        if is_verb(v) && !is_noun(v) && !nxt_noun { format!("{v} first") } else { c.whole().to_string() }
    });
    s = rl(&s, r"\bas (published|reported|announced|recorded|confirmed|stated|noted|defined) by ((?:the )?[a-z][a-z-]*(?: [a-z][a-z-]*)??)(?= on\b| in\b|[,.;]|$)", "as $2 $1 it");
    s = rf(&s, r"\b([a-z]+) ((?:still )?level) (?=(?:after|on|at|with)\b)", |c| {
        let n = c.get(1);
        match noun_of(n) {
            Some(ni) if !aux(n) && !in_list(n, &["were", "was", "are", "is", "finished", "remained", "stayed", "ended"]) => format!("{} that {} {} ", n, if ni.plural { "were" } else { "was" }, c.get(2)),
            _ => c.whole().to_string(),
        }
    });
    s = rl(&s, r"\ban estimated (?=\d)", "about ");
    s = rf(&s, r"\b(is|are|was|were) (?:located|situated)\b", |c| match c.get(1) { "is" => "lies", "are" => "lie", _ => "lay" }.into());
    let comp_word = if test(r"\b(?:was|were|had)\b", &s) { "had" } else { "have" };
    s = rl(&s, r", comprising\b", &format!(", which {comp_word}"));
    s = rf(&s, r"\b(is|are|was|were) (?:comprised|composed|made up) of\b", |c| match c.get(1) { "is" => "has", "are" => "have", _ => "had" }.into());
    s = rf(&s, r"\bconsist(s|ed|ing)? of\b", |c| match c.get(1) { "s" => "has", "ed" => "had", "ing" => "having", _ => "have" }.into());
    s = rf(&s, r"\bcompris(es|ed|ing|e)\b", |c| match c.get(1) { "es" => "has", "ed" => "had", "ing" => "having", _ => "have" }.into());
    s = rl(&s, r", ((?:(?:all|most|some|none|both|each|many|several|few|half|one|two|three|four|five|six|seven|eight|nine|ten|\d+) ){1,2})of (?:whom|which)\b", ", and $1of them");
    s = rl(&s, r", the (first|last|second|third) of (?:whom|which)\b", ", and the $1 of them");
    s = rl(&s, r", of (?:whom|which) ((?:all|most|some|none|both|each|many|several|few|half|one|two|three|four|five|six|seven|eight|nine|ten|\d+))\b", ", and $1 of them");
    s = rl(&s, r", ((?:decimalz[a-j]+z[a-j]+|\d+|much|more|less|part|parts|half)(?: (?:hundred|thousand|million|billion))?) of (?:whom|which)\b", ", and $1 of them");
    s = rl(&s, r", (which|who), ((?:before|after|in|during|by|on|at|from|under|with|for|since|until)\b[^,]{1,60}), ", ", $1 $2 ");
    s = rf(&s, r"\bworldwide\s+([a-z]+)", |c| { let w2 = c.get(1); if (is_noun(w2) || adj_of(w2).is_some()) && !is_verb(w2) { format!("global {w2}") } else { c.whole().to_string() } });
    let sense_pat = SENSE_PAT.with(|p| p.borrow_mut().get_or_insert_with(sense_re_pattern).clone());
    s = rf(&s, &sense_pat, |c| {
        let key = rl(c.whole(), r"\s+", " ");
        match e.senses.get(&key) { Some(v) => v.clone(), None => c.whole().to_string() }
    });
    s = rl(&s, r" {2,}", " ");
    let pw: Vec<&String> = e.preps_order.iter().filter(|x| !test(r"\s|without|except", x)).collect();
    let pw = pw.iter().map(|x| x.as_str()).collect::<Vec<_>>().join("|");
    s = rl(&s, &format!(r"\b(?:{pw}) (?:or|and) ({pw}) "), "$1 ");
    for p in phrases() { s = rl(&s, &format!(r"\b{}\b", p), &p.replace(char::is_whitespace, "_")); }
    s = rf(&s, r"\b(\d[\d,\u{a7}]*)-([a-z]+) ([a-z]+)-([a-z]+) ([a-z]+)(?![\w-])", |c| {
        let (n, x, x2, done, noun) = (c.get(1), c.get(2), c.get(3), c.get(4), c.get(5));
        let v = verb_of(done);
        if !is_noun(x) || !is_noun(x2) || v.is_none() || !["PST", "PRF"].contains(&v.as_ref().unwrap().tense.as_str()) || done.ends_with("ing") || done == "based" || !is_noun(noun) || (is_verb(noun) && !is_noun(noun)) { return c.whole().to_string(); }
        format!("{done} {noun} of {n} {}", english_plural(x))
    });
    s = rf(&s, r"\b(\d[\d,\u{a7}]*)-([a-z]+) ([a-z]+)(?![\w-])(?: ([a-z]+)(?![\w-]))?", |c| {
        let (n, x, y, z) = (c.get(1), c.get(2), c.get(3), c.get(4));
        if !is_noun(x) || !is_noun(y) || (is_verb(y) && !is_noun(y)) { return c.whole().to_string(); }
        if !z.is_empty() && is_noun(z) && !is_prep(z) {
            let third = re(r"^\s+([a-z]+)").captures(c.after()).map(|m| m.get(1).to_string());
            return match third { Some(t) if is_noun(&t) && !is_prep(&t) && !aux(&t) => c.whole().to_string(), _ => format!("{y} {z} of {n} {}", english_plural(x)) };
        }
        format!("{y} of {n} {}{}", english_plural(x), if !z.is_empty() { format!(" {z}") } else { String::new() })
    });
    s = rl(&s, r"\b(\d[\d\u{a7}]*)-([a-z]+)\b", "$1 $2");
    s = rl(&s, r"\b([a-z]+)-colou?red\b", "$1");
    let named: HashSet<String> = re(r"\p{Lu}\p{L}*(?:-\p{L}+)+").captures_all(&sentence).iter().map(|c| c.whole().to_lowercase()).collect();
    s = rf(&s, r"\b(pre|post)-([a-z]+) ([a-z]+)\b", |c| {
        let (when, what, noun) = (c.get(1), c.get(2), c.get(3));
        if !named.contains(&format!("{when}-{what}")) && is_noun(what) && is_noun(noun) && !is_verb(noun) { format!("{noun} {} {what}", if when == "pre" { "before" } else { "after" }) } else { c.whole().to_string() }
    });
    s = rl(&s, r"\bwell-known\b", "famous");
    s = rf(&s, r"\b([a-z]+ly)-([a-z]+)\b", |c| {
        let (adv, p) = (c.get(1), c.get(2));
        if ly_adverb(adv).is_some() && verb_of(p).map(|v| ["PST", "PRF"].contains(&v.tense.as_str())).unwrap_or(false) { format!("{adv} {p}") } else { c.whole().to_string() }
    });
    s = rf(&s, r"\b(?:well|ill)-([a-z]+)\b", |c| {
        let p = c.get(1);
        if verb_of(p).map(|v| ["PST", "PRF"].contains(&v.tense.as_str())).unwrap_or(false) && !p.ends_with("ing") { p.to_string() } else { c.whole().to_string() }
    });
    let degree_first: HashSet<&str> = ["self", "half", "ever", "much", "long", "short", "high", "low", "far", "fast", "hard", "new", "old", "full", "free", "so", "part", "over", "under", "out", "up", "down"].into_iter().collect();
    s = rf(&s, r"\b([a-z]+)-([a-z]+) ([a-z]+)(?![\w-])", |c| {
        let (x, done, noun) = (c.get(1), c.get(2), c.get(3));
        let v = verb_of(done);
        if named.contains(&format!("{x}-{done}")) || v.is_none() || !["PST", "PRF"].contains(&v.as_ref().unwrap().tense.as_str()) || done.ends_with("ing") || done == "based" || degree_first.contains(x) { return c.whole().to_string(); }
        if !is_noun(x) || (is_verb(x) && !is_noun(x)) || !is_noun(noun) || (is_verb(noun) && !is_noun(noun)) || is_prep(noun) || aux(noun) { return c.whole().to_string(); }
        format!("{done} {noun}")
    });
    let known = |p: &str, last: bool| p.chars().count() > 1 && english_word(p) && !(last && is_verb(p) && test(r"(s|ed|ing)$", p));
    let all_known = |ps: &[&str]| ps.iter().enumerate().all(|(k, p)| known(p, k == ps.len() - 1));
    s = rf(&s, r"[a-z]+(?:-[a-z]+)+", |c| {
        let m = c.whole();
        if named.contains(m) || english_word(m) { return m.to_string(); }
        let parts: Vec<&str> = m.split('-').collect();
        let next_word = re(r"^\s+([a-z]+)").captures(c.after()).map(|x| x.get(1).to_string());
        if parts.last().unwrap().ends_with("ing") {
            if let Some(nw) = &next_word { if is_noun(nw) && !is_verb(nw) && parts.iter().all(|p| english_word(p)) { return parts.join(" "); } }
        }
        if is_prep(parts.last().unwrap()) { return m.to_string(); }
        for k in (1..parts.len()).rev() {
            if is_number(&parts[..k].join("-")) && all_known(&parts[k..]) { return format!("{} {}", parts[..k].join("-"), parts[k..].join(" ")); }
        }
        if all_known(&parts) {
            parts.iter().map(|x| match e.senses.get(*x) { Some(v) if !v.is_empty() && !v.chars().any(char::is_whitespace) => v.clone(), _ => x.to_string() }).collect::<Vec<_>>().join(" ")
        } else { m.to_string() }
    });

    let raw: Vec<String> = re(r"[A-Za-z\u{c0}-\u{24f}'\u{2019}-]+|[.,!?;:]").captures_all(&sentence).iter().map(|c| rl1(c.whole(), r"['\u{2019}]s?$", "")).collect();
    let adverb_first = |t: &str, i: usize| i == 0 && raw.get(1).map(|x| x == ",").unwrap_or(false) && test(r"^\p{Lu}[a-z]{3,}(?:ically|ally|ously|ively|fully|lessly|ently|antly|arly|ably|ibly)$", t);
    let plain_english = |w: &str| { set_no_derive(true); let r = english_word(w); set_no_derive(false); r };
    let mut caps: HashSet<String> = HashSet::default();
    for (i, t) in raw.iter().enumerate() {
        if test(r"^\p{Lu}", t) && (i > 0 || !(plain_english(&t.to_lowercase()) || adverb_first(t, i))) { caps.insert(t.to_lowercase()); }
    }
    let is_name = |t: &str| caps.contains(t) || (t.contains('_') && t.split('_').all(|p| caps.contains(p)));
    let score_of = |t: &str| re(r"^scorez([a-j]+)z([a-j]+)$").captures(t).map(|m| format!("{}\u{2013}{}", unletters(m.get(1)), unletters(m.get(2))));
    let decimal_of = |t: &str| re(r"^decimalz([a-j]+)z([a-j]+)$").captures(t).map(|m| format!("{}.{}", unletters(m.get(1)), unletters(m.get(2))));
    let decade_of = |t: &str| re(r"^decadez([a-j]+)$").captures(t).map(|m| format!("{}s", unletters(m.get(1))));
    let ordinal_of_t = |t: &str| re(r"^ordinalz([a-j]+)$").captures(t).map(|m| unletters(m.get(1)));
    let mut toks: Vec<Tok> = vec![];
    for c in re(r"[a-z\u{c0}-\u{24f}_'-]+\d*|\d+(?:\u{a7}\d{3})*|[.,!?;:]").captures_all(&s) {
        let t = c.whole();
        let tok = if let Some(o) = ordinal_of_t(t) { Tok { w: o, ordinal: true, ..Default::default() } }
            else if let Some(sc) = score_of(t) { Tok { w: sc, proper: true, score: true, ..Default::default() } }
            else if let Some(d) = decimal_of(t) { Tok { w: d, proper: true, decimal: true, ..Default::default() } }
            else if let Some(d) = decade_of(t) { Tok { w: d, proper: true, decimal: true, ..Default::default() } }
            else if is_unit(t) { Tok { w: t.to_string(), proper: true, name: true, ..Default::default() } }
            else if t.contains('\u{a7}') { Tok { w: t.replace('\u{a7}', ""), grouped: true, ..Default::default() } }
            else if let Some(g) = read_gloss(t) { Tok { w: g.to_string(), ..Default::default() } }
            else {
                let nm = is_name(t);
                Tok { w: t.replace('_', " "), proper: nm, name: nm && !plain_english(&t.replace('_', " ")), ..Default::default() }
            };
        toks.push(tok);
    }
    let mut k = toks.len() as isize - 2;
    while k >= 0 {
        let ku = k as usize;
        if !(!toks[ku + 1].name || !e.s.name_leads.contains(&toks[ku].w) || toks[ku].name || !(toks[ku].proper || k == 0)) {
            toks[ku + 1].w = format!("{} {}", toks[ku].w, toks[ku + 1].w);
            toks.remove(ku);
        }
        k -= 1;
    }
    let mut k = toks.len() as isize - 2;
    while k > 0 {
        let ku = k as usize;
        if ku + 1 < toks.len() && !(!toks[ku].proper || toks[ku].name || !toks[ku - 1].name || !toks[ku + 1].name) {
            toks[ku - 1].w = format!("{} {} {}", toks[ku - 1].w, toks[ku].w, toks[ku + 1].w);
            toks.drain(ku..ku + 2);
        }
        k -= 1;
    }
    let mut k = toks.len() as isize - 1;
    while k > 0 {
        let ku = k as usize;
        if ku < toks.len() && toks[ku].name && toks[ku - 1].name {
            toks[ku - 1].w = format!("{} {}", toks[ku - 1].w, toks[ku].w);
            toks.remove(ku);
        }
        k -= 1;
    }
    let titled = |t: Option<&Tok>| -> bool {
        let Some(t) = t else { return false };
        t.proper && !t.name && !t.score && !t.decimal && test(r"^[a-z]+$", &t.w) && !is_unit(&t.w) && !is_det(&t.w) && !is_prep(&t.w) && !is_conj(&t.w) && !aux(&t.w) && !is_pron(&t.w) && t.w != "i"
    };
    let mut k = toks.len() as isize - 1;
    while k > 0 {
        let ku = k as usize;
        if ku < toks.len() && !(!toks[ku - 1].name || toks[ku - 1].kinds.is_some() || !titled(toks.get(ku))) {
            let mut j = ku;
            while titled(toks.get(j)) { j += 1; }
            let run: Vec<String> = toks[ku..j].iter().map(|t| t.w.clone()).collect();
            let lastw = run.last().unwrap().clone();
            if e.s.name_kinds.contains(&lastw) && is_noun(&lastw) && run.iter().all(|x| is_noun(x) || adj_of(x).is_some() || is_verb(x)) {
                toks[ku - 1].kinds = Some(run);
            } else {
                toks[ku - 1].w = format!("{} {}", toks[ku - 1].w, run.join(" "));
            }
            toks.drain(ku..j);
        }
        k -= 1;
    }
    let mut k = toks.len() as isize - 4;
    while k > 1 {
        let ku = k as usize;
        if ku + 2 < toks.len() {
            let head = &toks[ku];
            let skip = (!is_noun(&head.w) && head.w != "final") || head.proper || !in_list(&toks[ku + 1].w, &["the", "his", "her", "its", "their", "our", "my", "your"]) || !is_noun(&toks[ku + 2].w);
            if !skip {
                let aw = toks.get(ku + 3).map(|t| t.w.as_str()).unwrap_or("");
                let ok = in_list(aw, &["has", "had", "have", "was", "were", "is", "are", "would", "will", "could", "can", "might", "should", "must"])
                    || (verb_of(aw).map(|v| v.tense == "PST").unwrap_or(false) && !is_noun(aw));
                if ok {
                    let lo = ku.saturating_sub(4);
                    let lead: Vec<&str> = toks[lo..ku].iter().map(|t| t.w.as_str()).collect();
                    if lead.iter().any(|x| *x == "most" || *x == "only" || e.ordinals.contains_key(*x) || *x == "last" || test(r"[^e]est$", x)) {
                        toks.insert(ku + 1, Tok::word("that"));
                    }
                }
            }
        }
        k -= 1;
    }
    let mut k = toks.len() as isize - 2;
    while k > 0 {
        let ku = k as usize;
        if ku + 1 < toks.len() && in_list(&toks[ku].w, &["each", "all", "both"]) && is_verbish(toks.get(ku + 1)) && !is_det(&toks[ku + 1].w) {
            let before = &toks[ku - 1];
            if aux(&before.w) || is_subject_pron(&before.w) || noun_of(&before.w).map(|n| n.plural).unwrap_or(false) {
                toks[ku + 1].float = quant_of(&toks[ku].w).cloned();
                toks.remove(ku);
            }
        }
        k -= 1;
    }
    toks
}
