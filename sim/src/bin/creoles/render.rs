//! `creoles render`: map.png (where each creole is spoken, with its two parents) and index.html.

use super::{f, read, s, OUT};
use ab_glyph::{FontRef, PxScale};
use anyhow::Result;
use image::{Rgb, RgbImage};
use imageproc::drawing::{draw_filled_circle_mut, draw_hollow_circle_mut, draw_line_segment_mut, draw_text_mut};
use serde_json::Value;
use std::collections::HashMap;

fn esc(x: &str) -> String { x.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }

pub fn run() -> Result<()> {
    let summary = read(&format!("{OUT}/summary.json"))?;
    let list = summary["creoles"].as_array().unwrap();
    let creoles: Vec<Value> = list.iter().map(|c| read(&format!("{OUT}/{}.json", s(c, "id")))).collect::<Result<_>>()?;
    // where a chart-named lexifier lives: the middle of the canon towns whose 1765 language it is
    let cl = read("data/sim/steered/city-languages.json")?;
    let mut home: HashMap<String, (f64, f64, f64)> = HashMap::new();
    for c in cl["cities"].as_array().unwrap() {
        if let Some(last) = c["centuries"].as_array().unwrap().iter().rev().find(|x| x["chart"].is_string()) {
            let e = home.entry(s(last, "chart").to_string()).or_default(); e.0 += f(c, "x"); e.1 += f(c, "y"); e.2 += 1.0;
        }
    }

    // ---------- map.png ----------
    let base = image::open("data/sim/steered/maps/1500_AFA.png")?.to_rgb8();
    let (w, h) = (base.width(), base.height());
    let legend_h = 60 + 34 * list.len() as u32;
    let mut img = RgbImage::from_pixel(w, h + legend_h, Rgb([250, 248, 242]));
    for (x, y, p) in base.enumerate_pixels() { img.put_pixel(x, y, *p); }
    let bytes = std::fs::read("C:/Windows/Fonts/segoeui.ttf").or_else(|_| std::fs::read("C:/Windows/Fonts/arial.ttf"))?;
    let font = FontRef::try_from_slice(&bytes)?;
    let sc = |v: f64| (v * 2.0) as f32;
    let red = Rgb([200, 30, 30]); let blue = Rgb([20, 70, 200]); let dark = Rgb([20, 20, 20]);
    draw_text_mut(&mut img, dark, 300, 6, PxScale::from(30.0), &font, "Proposed creoles and trade pidgins: where each is spoken, and its two parents (for DJ to approve)");
    for (k, c) in creoles.iter().enumerate() {
        let col = if s(c, "kind") == "colony" { red } else { blue };
        let (cx, cy) = (sc(f(c, "x")), sc(f(c, "y")));
        let lex = &c["parents"]["lexifier"];
        let lpos = if lex["x"].is_number() { Some((sc(f(lex, "x")), sc(f(lex, "y")))) } else { home.get(s(lex, "standIn")).map(|(x, y, n)| (sc(x / n), sc(y / n))) };
        if let Some((lx, ly)) = lpos {
            // the lexifier's home, a hollow ring, joined by a line to the creole
            draw_line_segment_mut(&mut img, (lx, ly), (cx, cy), col);
            draw_line_segment_mut(&mut img, (lx + 1.0, ly + 1.0), (cx + 1.0, cy + 1.0), col);
            draw_hollow_circle_mut(&mut img, (lx as i32, ly as i32), 9, col);
            draw_hollow_circle_mut(&mut img, (lx as i32, ly as i32), 10, col);
            draw_text_mut(&mut img, col, lx as i32 + 12, ly as i32 - 20, PxScale::from(20.0), &font, &format!("{}: {}", k + 1, s(lex, "proposalName")));
        }
        draw_filled_circle_mut(&mut img, (cx as i32, cy as i32), 9, col);
        draw_filled_circle_mut(&mut img, (cx as i32, cy as i32), 5, Rgb([255, 255, 255]));
        draw_text_mut(&mut img, dark, cx as i32 + 12, cy as i32 - 4 + (k as i32 % 3) * 14, PxScale::from(22.0), &font, &format!("{} {}", k + 1, s(c, "name")));
    }
    // legend
    let mut y = h as i32 + 12;
    draw_text_mut(&mut img, dark, 12, y, PxScale::from(24.0), &font, "Red = colony creole (a coast ruled from overseas). Blue = trade pidgin. Ring = where the lexifier (most words) is at home; dot = where the creole is spoken; the local language (substrate) is spoken at the dot.");
    y += 34;
    for (k, c) in creoles.iter().enumerate() {
        let col = if s(c, "kind") == "colony" { red } else { blue };
        let sum = &list[k];
        let line = format!("{}. {}  ({}-{} AFA, near {}):  {:.0}% {} [{}]  +  {:.0}% {} [{}]", k + 1, s(c, "name"), c["bornProposed"], c["diedProposed"], s(c, "near"),
            f(sum, "lexifierShare") * 100.0, s(&c["parents"]["lexifier"], "proposalName"), s(&c["parents"]["lexifier"], "people"),
            f(sum, "substrateShare") * 100.0, s(&c["parents"]["substrate"], "proposalName"), s(&c["parents"]["substrate"], "people"));
        draw_filled_circle_mut(&mut img, (20, y + 12), 7, col);
        draw_text_mut(&mut img, dark, 36, y, PxScale::from(24.0), &font, &line);
        y += 34;
    }
    img.save(format!("{OUT}/map.png"))?;

    // ---------- index.html ----------
    let mut o = String::new();
    o.push_str("<!doctype html><meta charset=utf-8><title>Proposed creoles</title><style>body{font:15px/1.45 Segoe UI,Arial,sans-serif;max-width:1100px;margin:20px auto;padding:0 14px;color:#222}h1,h2,h3{margin:.8em 0 .3em}table{border-collapse:collapse;margin:8px 0}td,th{border:1px solid #ccc;padding:3px 8px;text-align:left;vertical-align:top}th{background:#eee}.bar{display:inline-block;height:11px;background:#a33;vertical-align:middle}.bar2{display:inline-block;height:11px;background:#39a;vertical-align:middle}details{border:1px solid #bbb;border-radius:6px;margin:8px 0;padding:6px 10px}summary{cursor:pointer;font-weight:600}code,pre{background:#f3f3f3;font-size:13px}pre{padding:8px;overflow:auto}.prop{background:#fff4d6;border:1px solid #e0c060;padding:6px 10px;border-radius:6px}.w{columns:3}.w div{break-inside:avoid;font-size:13px}.sub{color:#1a5a99}.inv{color:#a55}</style>");
    o.push_str("<h1>Proposed creoles and trade pidgins</h1><p class=prop><b>Proposals only.</b> Nothing here is on the chart (data/languages.json is untouched). Made by <code>sim/src/bin/creoles.rs</code> from <code>data/sim/steered/creole-proposals.json</code>; every date is a placeholder. The sim's own languages have no words, so each parent is stood for by the word engine's 1765 language of the nearest canon town of its people (shown below); the engine was only read.</p>");
    o.push_str("<img src=map.png style='max-width:100%;border:1px solid #999'>");
    o.push_str("<h2>How a creole is made here, and the sources</h2><ul>\
<li><b>Lexifier gives most words, substrate shapes sounds and grammar.</b> Bickerton, <i>Roots of Language</i> (1981), the language bioprogram: a new language built from a lexifier's words with a simple, SVO, preverbal-marker grammar. Mufwene, <i>The founder principle in creole genesis</i> (Diachronica 13, 1996): the features of the people there first, and in most numbers, weigh most. McWhorter, <i>The world's simplest grammars are creole grammars</i> (Linguistic Typology 5, 2001), and <i>Defining creole as a synchronic phenomenon</i> (2000): the creole prototype lacks inflectional affixation, lexical or morphosyntactic tone, and non-compositional derivation.</li>\
<li><b>Share of words.</b> Haitian Creole is about 90% French by DeGraff's own estimate (MIT profile, 2011; an estimate, not a count). Here the lexifier gives 80-93% of the 210 core and everyday words, the substrate keeping what it keeps on Earth: local plants, animals, foods and crafts, almost never pronouns, numerals or function words. A colony's substrate share starts near 5% and rises 2 points per century of contact; a trade pidgin's near 10% and 4 points.</li>\
<li><b>APiCS</b> (Atlas of Pidgin and Creole Language Structures, Michaelis et al. 2013, apics-online.info): 76 languages, 130 features; lexifiers English 26, Portuguese 14, French 9, Spanish 6, Dutch 3, Malay 3, Bantu 3, Arabic 2, other 10; about 61% of them are coded exclusively SVO (10 more SVO alongside other orders). All 16 proposals are SVO, deliberately more uniform than Earth's, because the prototype is what is being proposed; DJ can loosen it. I found no APiCS word-share or tone percentage to compare against, so only the SVO figure and DeGraff's 90% are checked.</li>\
<li><b>Sounds</b> keep what both parents share and shrink to the commonest unmarked consonants (13-22), 4-6 vowels, no length, nasality or tone, no consonant clusters (a vowel is inserted), only nasals, liquids and s closing a syllable. <b>Grammar</b>: no inflection; preverbal particles grown from lexifier words: 'finish' > completive, 'go' > future, 'stay' > progressive, 'not' > negation; plural by 'they' after the noun; definite marker from 'that'; adjective, demonstrative and possessor order from the substrate; prepositions from the lexifier; no copula before adjectives.</li></ul>");
    o.push_str("<h2>The 16 at a glance</h2><table><tr><th>#<th>Creole<th>Kind<th>Lexifier (stand-in)<th>Substrate (stand-in)<th>Words from lexifier<th>from substrate<th>Consonants lex &rarr; creole<th>Vowels</tr>");
    for (k, c) in creoles.iter().enumerate() {
        let sm = &list[k]; let ls = f(sm, "lexifierShare");
        o.push_str(&format!("<tr><td>{}<td><a href='#{}'>{}</a><td>{}<td>{} ({})<td>{}{} ({})<td>{:.0}% <span class=bar style='width:{:.0}px'></span><td>{:.0}% <span class=bar2 style='width:{:.0}px'></span><td>{} &rarr; {}<td>{} &rarr; {}</tr>",
            k + 1, s(c, "id"), esc(s(c, "name")), if s(c, "kind") == "colony" { "colony creole" } else { "trade pidgin" }, esc(s(sm, "lexifier")), esc(s(sm, "lexifierStandIn")),
            esc(s(sm, "substrate")), if sm["substrateInvented"].as_bool() == Some(true) { " <i>(words invented)</i>" } else { "" }, esc(s(sm, "substrateStandIn")),
            ls * 100.0, ls * 80.0, (1.0 - ls) * 100.0, (1.0 - ls) * 80.0, sm["lexConsonants"], sm["consonants"], c["inventory"]["lexifierSize"]["vowels"], sm["vowels"]));
    }
    o.push_str("</table>");
    for (k, c) in creoles.iter().enumerate() {
        let sm = &list[k];
        o.push_str(&format!("<details id='{}'><summary>{}. {} &mdash; {} AFA to {}, near {}</summary>", s(c, "id"), k + 1, esc(s(c, "name")), c["bornProposed"], c["diedProposed"], esc(s(c, "near"))));
        o.push_str(&format!("<p><b>Parents.</b> Lexifier: {} (the {} people), stood for by <b>{}</b>. Substrate: {} (the {} people), stood for by <b>{}</b>{}.</p>",
            esc(s(&c["parents"]["lexifier"], "proposalName")), esc(s(&c["parents"]["lexifier"], "people")), esc(s(sm, "lexifierStandIn")),
            esc(s(&c["parents"]["substrate"], "proposalName")), esc(s(&c["parents"]["substrate"], "people")), esc(s(sm, "substrateStandIn")),
            if sm["substrateInvented"].as_bool() == Some(true) { " (no chart relative: its words here are invented on those sounds)" } else { "" }));
        let inv = &c["inventory"];
        let j = |a: &Value, key: &str| a.as_array().unwrap().iter().map(|x| format!("{}{}", s(x, "ipa"), if x["inLexifier"].as_bool() == Some(true) && x["inSubstrate"].as_bool() == Some(true) { "*" } else { "" })).collect::<Vec<_>>().join(" ");
        let _ = key_unused();
        o.push_str(&format!("<p><b>Sounds.</b> Consonants: {} &nbsp; Vowels: {} &nbsp; (* in both parents) &nbsp; Closing consonants: {}. Syllable (C)V(C).</p>",
            j(&inv["consonants"], "c"), inv["vowels"].as_array().unwrap().iter().map(|x| s(x, "ipa").to_string()).collect::<Vec<_>>().join(" "), inv["codas"].as_array().unwrap().iter().map(|x| x.as_str().unwrap_or("")).collect::<Vec<_>>().join(" ")));
        let g = &c["grammar"];
        o.push_str("<p><b>Grammar sketch.</b></p><ul>");
        for key in ["wordOrder", "inflection", "tone", "plural", "definiteness", "adjective", "possessor", "adpositions", "copula", "questions", "serialVerbs"] { if let Some(t) = g[key].as_str() { o.push_str(&format!("<li><b>{}</b>: {}", key, esc(t))); } }
        for t in g["tma"].as_array().unwrap() { o.push_str(&format!("<li><b>{}</b> <code>{}</code> /{}/ &lt; {} &mdash; {}", s(t, "tag"), esc(s(t, "form")), esc(s(t, "ipa")), esc(s(t, "grownFrom")), esc(s(t, "meaning")))); }
        o.push_str(&format!("<li><b>pronouns</b>: {}</ul>", g["pronouns"].as_array().unwrap().iter().map(|x| format!("{} <code>{}</code>", esc(s(x, "gloss")), esc(s(x, "form")))).collect::<Vec<_>>().join(", ")));
        o.push_str("<p><b>Five sentences.</b></p><table><tr><th>English<th>Creole<th>Gloss<th>Note</tr>");
        for st in c["sentences"].as_array().unwrap() { o.push_str(&format!("<tr><td>{}<td><b>{}</b><td>{}<td>{}</tr>", esc(s(st, "english")), esc(s(st, "creole")), esc(s(st, "gloss")), esc(s(st, "note")))); }
        o.push_str("</table>");
        let st = &c["stats"];
        o.push_str(&format!("<p><b>Words.</b> {} words: {} from the lexifier ({:.0}%), {} from the substrate ({:.0}%). Open-syllable words {:.0}%.</p><details><summary>all {} words, each with its source word and steps</summary><div class=w>", st["words"], st["fromLexifier"], f(st, "lexifierShare") * 100.0, st["fromSubstrate"], f(st, "substrateShare") * 100.0, f(st, "openSyllableWordShare") * 100.0, st["words"]));
        for wd in c["words"].as_array().unwrap() {
            let fr = &wd["from"]; let cls = if s(wd, "source") == "lexifier" { "" } else { "sub" };
            o.push_str(&format!("<div class='{}'><b>{}</b> {} /{}/ &lt; {} {} <code>{}</code>{}</div>", cls, esc(s(wd, "gloss")), esc(s(wd, "spelling")), esc(s(wd, "ipa")), esc(s(fr, "name")), if s(wd, "source") == "substrate-invented" { "(invented)" } else { "" }, esc(s(fr, "ipa")),
                { let sp: Vec<String> = wd["steps"].as_array().unwrap().iter().map(|x| x.as_str().unwrap_or("").to_string()).collect(); if sp.is_empty() { String::new() } else { format!(" ({})", esc(&sp.join("; "))) } }));
        }
        o.push_str("</div></details>");
        o.push_str(&format!("<details><summary>chart entry (paste into data/languages.json when approved)</summary><pre>{}</pre></details></details>", esc(&serde_json::to_string_pretty(&c["chartEntry"])?)));
    }
    std::fs::write(format!("{OUT}/index.html"), o)?;
    eprintln!("wrote map.png and index.html");
    Ok(())
}
fn key_unused() {}
