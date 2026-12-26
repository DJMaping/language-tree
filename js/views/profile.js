/**
 * Profile sheet: one printable page per language (the scope list of 13 Oct
 * 2026, "language profile sheets: family, speakers, countries, sound
 * inventory, grammar sketch, 100 core words, sample text, place names").
 *
 * Everything on it comes from what the app already works out: the chart (its
 * family, dates, speakers, countries), the engine (sounds, grammar, words,
 * sentences), the scripts (its writing, every word drawn in it) and the
 * gazetteer (its countries' cities). Print opens it alone on a white page.
 */

import { esc } from '../views.js';
import { projectFor, configFor } from '../lang-project.js';
import { spellEntry } from '../engine/phonology/romanise.js';
import { SENTENCES, renderSentence, describeLanguage } from '../engine/text/sentence.js';
import { shownGloss } from '../engine/lexicon/relabel.js';
import { loadScripts, scriptOf, writePassage, wordSvg, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord } from '../engine/script/write.js';
import { languagePlaces } from './places.js';
import { sayButton } from '../speech.js';
import { translate, grammarNotes } from '../engine/text/translate.js';
import { wordsWithNames } from '../engine/text/places.js';
import { setLines } from './texts.js';

/** A written sentence broken into lines that fit the window: a long one set on one line runs far off a phone. */
function lined(stage, words, size) {
    const vertical = stage.direction === 'ttb', rtl = stage.direction === 'rtl';
    const run = vertical ? 320 : Math.max(240, Math.min(900, window.innerWidth - 60));
    return `<div class="pf-lines${vertical ? ' pf-columns' : rtl ? ' pf-rtl' : ''}">${setLines(stage, words, size, run).map((l) => l.s).join('')}</div>`;
}

let SCRIPTS = null;
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });

const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
/** The core words, Swadesh's hundred by the engine's own names for them (you (sg), man (human), road): what a sheet shows of a vocabulary. */
const CORE = ['I', 'you (sg)', 'we', 'this', 'that', 'who', 'what', 'not', 'all', 'many', 'one', 'two', 'big', 'long', 'small',
    'woman', 'man (male)', 'man (human)', 'fish', 'bird', 'dog', 'louse', 'tree', 'seed', 'leaf', 'root', 'bark', 'skin', 'meat', 'blood',
    'bone', 'fat', 'egg', 'horn', 'tail', 'feather', 'hair', 'head', 'ear', 'eye', 'nose', 'mouth', 'tooth', 'tongue', 'fingernail',
    'foot', 'knee', 'hand', 'belly', 'neck', 'breast', 'heart', 'liver', 'drink', 'eat', 'bite', 'see', 'hear', 'know', 'sleep',
    'die', 'kill', 'swim', 'fly', 'walk', 'come', 'lie (down)', 'sit', 'stand', 'give', 'say', 'sun', 'moon', 'star', 'water', 'rain',
    'stone', 'sand', 'earth', 'cloud', 'smoke', 'fire', 'ash', 'burn', 'road', 'mountain', 'red', 'green', 'yellow', 'white',
    'black', 'night', 'warm', 'cold', 'full', 'new', 'good', 'round', 'dry', 'name'];
const REASON = { rule: 'its rulers\'', colony: 'its colonisers\'', religion: 'its faith\'s', state: 'a fellow official language\'s', family: 'its mother\'s', neighbour: 'a neighbour\'s' };
const TYPE = { alphabet: 'an alphabet', abjad: 'an abjad (consonants only)', abugida: 'an abugida (consonants carrying vowels)', logographic: 'word-signs', logosyllabic: 'word-signs and syllables', hieroglyphic: 'hieroglyphs', syllabary: 'a syllabary', pictographic: 'pictures' };
const DIRECTION = { ltr: 'left to right', rtl: 'right to left', ttb: 'top to bottom', boustrophedon: 'as the ox ploughs' };

export function render(el, ctx) {
    const { model, presentYear, state, familyOf } = ctx;
    const langs = model.languages
        .filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated)
        .sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= (model.byId.get('ukhdari') ? 'ukhdari' : langs.find((l) => l.died == null && !l.diverged)?.id);
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="pf-lang" list="pf-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="pf-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <button class="btn" id="pf-print">Print</button>
        <button class="btn" id="pf-wiki" title="The sheet as a draft wiki article (wikitext), to paste and edit; nothing is sent to the wiki">Copy as wikitext</button>
        <span class="hint">One page on the language: where it is spoken, how it is written and sounds, its grammar, its core words and its places.</span>
      </div>
      <div id="pf-sheet" class="pf-sheet"><div class="hint">Deriving…</div></div>`;
    el.querySelector('#pf-lang').addEventListener('change', (e) => {
        const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase());
        if (l) { state.lang = l.id; render(el, ctx); }
    });
    el.querySelector('#pf-print').addEventListener('click', () => printSheet(el.querySelector('#pf-sheet'), lang?.name ?? ''));
    el.querySelector('#pf-wiki').addEventListener('click', (e) => {
        if (!lang) return;
        let text = '';
        try { text = sheetWikitext(lang, model, presentYear, familyOf); } catch (err) { e.target.textContent = `Could not: ${err.message}`; return; }
        navigator.clipboard?.writeText(text).then(() => { e.target.textContent = 'Copied'; }).catch(() => {});
    });
    if (!lang) return;
    if (!SCRIPTS) { loadScripts().then((d) => { if (d) { SCRIPTS = d; if (el.isConnected) render(el, ctx); } }); return; }

    setTimeout(() => {
        const sheet = el.querySelector('#pf-sheet');
        try { sheet.innerHTML = sheetHtml(lang, model, presentYear, familyOf); } catch (err) { sheet.innerHTML = `<div class="views-empty">Could not derive this language: ${esc(err.message)}</div>`; console.error(err); return; }
        const places = sheet.querySelector('#pf-places');
        if (places) languagePlaces(places, lang.id, ctx, 10);
    }, 20);
}

function sheetHtml(lang, model, presentYear, familyOf) {
    const project = projectFor(model, lang.id, presentYear);
    const st = project.stateOf(lang.id);
    const year = Math.min(presentYear ?? 1765, model.diedOf?.(lang) ?? lang.died ?? presentYear ?? 1765);
    const sc = scriptOf(SCRIPTS, lang.id, year, (x) => model.byId.get(x)?.parentId, st);
    const live = st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);

    // who it is: its family and line, its dates, its speakers and countries
    const line = [];
    for (let n = lang; n; n = n.parentId ? model.byId.get(n.parentId) : null) line.unshift(n.name);
    const sp = lang.speakers;
    const countries = (lang.areas || []).map((a) => `${esc(a.state)}${a.role && a.role !== 'official' ? ` <span class="hint">(${esc(a.role)})</span>` : ''}`);
    const who = `<div class="pf-head"><h2>${esc(lang.name)}</h2>
      <div>${esc(familyOf(lang.id) ?? '')} · ${esc(line.join(' › '))}</div>
      <div>${lang.died == null ? `spoken since ${yr(lang.born)}` : `${yr(lang.born)} to ${yr(lang.died)}`}${sp ? ` · ${sp.l1 != null ? `${sp.l1} million first-language speakers` : ''}${sp.l2 ? `, ${sp.l2} million second` : ''} (${sp.year})` : ''}</div>
      ${countries.length ? `<div>${(lang.areas || []).some((a) => a.role === 'official') ? 'Official in' : 'Spoken in'} ${countries.join(', ')}</div>` : ''}</div>`;

    // how it is written: the script, its kind and direction, and its signs
    let writing = `<p class="hint">Not written in ${yr(year)}: no script had reached it.</p>`;
    let inScript = () => '';
    if (sc) {
        const s = sc.stage;
        const via = model.byId.get(sc.via)?.name ?? sc.via;
        const signs = s.signs.filter((x) => x.path && (x.value?.sound || x.value?.syllable || x.value?.word) && !x.value?.archaic).slice(0, s.logographic ? 36 : 48);
        writing = `<p>Written in the <b>${esc(s.name)}</b>${sc.since != null ? ` since ${yr(sc.since)}` : ''}${sc.reason && sc.reason !== 'own' ? `, ${esc(REASON[sc.reason] ?? sc.reason)} script (${esc(via)})` : ''}: ${esc(TYPE[s.type] ?? s.type)}, ${esc(DIRECTION[s.direction] ?? s.direction)}.</p>
          <div class="pf-signs">${signs.map((x) => `<span class="pf-sign"><svg viewBox="0 0 100 100" width="26" height="26"><path d="${x.path}"/></svg><small>${esc(x.value.sound ?? x.value.syllable ?? shownGloss(x.value.word))}</small></span>`).join('')}</div>`;
        inScript = (e) => {
            try {
                const w = writeWord(s, e.form, e.gloss, st.phonotactics, { domain: e.domain });
                return w.length ? `<span class="pf-w">${wordSvg(s, w, 16)}</span>` : '';
            } catch { return ''; }
        };
    }

    // how it sounds, and how it is built
    const cons = st.inventory.consonants.map((c) => c.ipa).join(' ');
    const vows = [...new Set(st.inventory.vowels.map((v) => v.ipa))].join(' ');
    let description = '';
    try { description = describeLanguage(st); } catch { /* left out */ }
    const cat = st.paradigm?.categories || {};
    const syn = st.syntax || {};
    const grammar = [
        syn.order && `word order ${syn.order}${syn.freedom === 'free' ? ' (free)' : ''}`,
        cat.cases?.length ? `${cat.cases.length === 1 ? 'one case' : `${cat.cases.length} cases`} (${cat.cases.join(', ')})` : 'no cases',
        cat.genders?.length ? `${cat.genders.length} genders` : null,
        cat.classifiers?.use && cat.classifiers.use !== 'none' ? `counting words (${cat.classifiers.use})` : null,
        syn.adposition && `${syn.adposition}s`,
        syn.adjective && (syn.adjective === 'NAdj' ? 'adjectives after the noun' : 'adjectives before the noun'),
        cat.type && `${cat.type}`,
    ].filter(Boolean);

    // its core words, each written in its script
    const byGloss = new Map();
    for (const e of live) if (!byGloss.has(e.gloss) || (e.core && !byGloss.get(e.gloss).core)) byGloss.set(e.gloss, e);
    const core = CORE.map((g) => byGloss.get(g)).filter(Boolean);

    // a few sentences, written too
    const sentences = SENTENCES.slice(0, 4).map((s) => { try { return renderSentence(st, s); } catch { return null; } }).filter(Boolean).map((r) => {
        let written = '';
        if (sc) { try { const w = writePassage(sc.stage, st, r.words); if (w.length) written = lined(sc.stage, w, 22); } catch { /* left out */ } }
        return `<div class="pf-sent">${written}<b>${esc(r.spelling)}</b> <span class="ipa">/${esc(r.ipa)}/</span> ${sayButton(r.ipa, 'Hear it', st)}<br><span class="hint">${esc(r.english)}</span></div>`;
    });

    // a few phrases a visitor needs (views/phrasebook.js has the rest), each translated as it now stands
    const phrases = ['Hello.', 'Thank you.', 'What is your name?', 'Where is the market?', 'Goodbye.'].map((english) => {
        let x = null;
        try { x = translate(st, english).sentences[0]; } catch { return ''; }
        if (!x) return '';
        let written = '';
        if (sc) { try { const w = writePassage(sc.stage, st, wordsWithNames(st, x.words)); if (w.length) written = lined(sc.stage, w, 18); } catch { /* left out */ } }
        return `<div class="pf-sent">${written}<b>${esc(x.spelling)}</b> ${sayButton(`${x.ipa}${x.spelling.endsWith('?') ? '?' : ''}`, 'Hear it', st)} <span class="hint">${esc(english)}</span></div>`;
    });

    return `${who}
      <div class="pf-cols">
        <section><h3>Writing</h3>${writing}</section>
        <section><h3>Sounds</h3><p>${esc(description)}.</p>
          <p><b>Consonants</b> <span class="ipa">${esc(cons)}</span></p><p><b>Vowels</b> <span class="ipa">${esc(vows)}</span></p>
          <p><b>Syllables</b> ${esc(st.phonotactics?.syllable ?? '')}${st.phonotactics?.stress?.label ? ` · stress ${esc(st.phonotactics.stress.label)}` : ''}</p>
          <h3>Grammar</h3><p>${esc(grammar.join('; '))}.</p></section>
      </div>
      <h3>Core words <span class="hint">${core.length} of Swadesh's hundred</span></h3>
      <div class="pf-core">${core.map((e) => `<div>${inScript(e)}<b>${esc(spellEntry(st, e))}</b> <span class="hint">${esc(shownGloss(e.gloss))}</span></div>`).join('')}</div>
      <h3>Sentences</h3>${sentences.join('')}
      <h3>Phrases</h3>${phrases.join('')}
      <h3>Places</h3><div id="pf-places"><div class="hint">Reading the gazetteer…</div></div>`;
}

/**
 * The sheet as a draft wiki article, in the wiki's own style (British
 * spelling, no long dashes): a lead, its classification, sounds, grammar,
 * twenty everyday words and a sample sentence. The language's own words are
 * in <i>...</i>, as its apostrophes would read as wiki italics. A draft to
 * paste and edit; the app sends nothing to the wiki.
 */
function sheetWikitext(lang, model, presentYear, familyOf) {
    const st = projectFor(model, lang.id, presentYear).stateOf(lang.id);
    const year = Math.min(presentYear ?? 1765, lang.died ?? presentYear ?? 1765);
    const sc = SCRIPTS ? scriptOf(SCRIPTS, lang.id, year, (x) => model.byId.get(x)?.parentId, st) : null;
    const live = st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
    const line = [];
    for (let n = lang; n; n = n.parentId ? model.byId.get(n.parentId) : null) line.unshift(n.name);
    const official = (lang.areas || []).filter((a) => !a.role || a.role === 'official').map((a) => `[[${a.state}]]`);
    const others = (lang.areas || []).filter((a) => a.role && a.role !== 'official').map((a) => `[[${a.state}]]`);
    const list = (xs) => (xs.length > 1 ? `${xs.slice(0, -1).join(', ')} and ${xs[xs.length - 1]}` : xs[0] ?? '');
    const sp = lang.speakers;
    const family = familyOf(lang.id);
    const W = [];
    let lead = `'''${lang.name}''' is a language${family ? ` of the ${family} family` : ''}`;
    if (official.length) lead += `, official in ${list(official)}`;
    if (others.length) lead += `${official.length ? ' and' : ','} spoken in ${list(others)}`;
    lead += lang.died == null ? '.' : `, spoken from ${yr(lang.born)} to ${yr(lang.died)}.`;
    if (sp?.l1 != null) lead += ` It had about ${sp.l1} million first-language speakers${sp.l2 ? ` and ${sp.l2} million second-language speakers` : ''} in ${sp.year}.`;
    if (sc) lead += ` It is written in the ${sc.stage.name}${sc.since != null ? ` (since ${yr(sc.since)})` : ''}, ${TYPE[sc.stage.type] ?? sc.stage.type}, ${DIRECTION[sc.stage.direction] ?? sc.stage.direction}.`;
    W.push(lead, '');
    W.push('== Classification ==', `${line.join(' → ')}`, '');
    let description = '';
    try { description = describeLanguage(st); } catch { /* left out */ }
    W.push('== Phonology ==');
    if (description) W.push(`${description}.`, '');
    W.push('{| class="wikitable"', `! Consonants`, `| ${st.inventory.consonants.map((c) => c.ipa).join(' ')}`, '|-', '! Vowels', `| ${[...new Set(st.inventory.vowels.map((v) => v.ipa))].join(' ')}`, '|}');
    if (st.phonotactics?.syllable) W.push(`Syllables are ${st.phonotactics.syllable}${st.phonotactics?.stress?.label ? `, with ${st.phonotactics.stress.label} stress` : ''}.`);
    W.push('');
    let notes = [];
    try { notes = grammarNotes(st); } catch { /* none */ }
    if (notes.length) W.push('== Grammar ==', ...notes.map((n) => `* ${n[0].toUpperCase()}${n.slice(1)}.`), '');
    const byGloss = new Map();
    for (const e of live) if (!byGloss.has(e.gloss) || (e.core && !byGloss.get(e.gloss).core)) byGloss.set(e.gloss, e);
    const words = ['water', 'fire', 'sun', 'moon', 'man (human)', 'woman', 'child', 'mother', 'father', 'house', 'tree', 'stone', 'one', 'two', 'three', 'eat', 'drink', 'see', 'good', 'big']
        .map((g) => byGloss.get(g)).filter(Boolean);
    W.push('== Vocabulary ==', '{| class="wikitable"', `! English !! ${lang.name} !! Pronunciation`);
    for (const e of words) W.push('|-', `| ${shownGloss(e.gloss).replace(/\s*\(.*\)$/, '')} || <i>${spellEntry(st, e)}</i> || /${e.form.map((p) => p.ipa).join('')}/`);
    W.push('|}', '');
    const sample = SENTENCES.slice(0, 2).map((x) => { try { return renderSentence(st, x); } catch { return null; } }).filter(Boolean);
    if (sample.length) {
        W.push('== Sample text ==');
        for (const r of sample) W.push(`: <i>${r.spelling}</i>`, `: /${r.ipa}/`, `: "${r.english}"`, '');
    }
    // the wiki's rule: no long dashes
    return W.join('\n').replace(/—/g, ', ');
}

/** The sheet alone on a white page, and the print dialog. */
function printSheet(sheet, name) {
    const w = window.open('', '_blank');
    if (!w) return;
    w.document.write(`<!doctype html><meta charset="utf-8"><title>${esc(name)}</title>
      <style>
        body{font:11px Georgia,serif;margin:1.4em;color:#111}h2{font-size:22px;margin:0 0 2px}h3{font-size:13px;margin:12px 0 4px;border-bottom:1px solid #bbb}
        .hint{color:#666;font-family:sans-serif;font-size:10px}.ipa{font-family:'Charis SIL','Doulos SIL',serif}
        .pf-cols{display:grid;grid-template-columns:1fr 1fr;gap:18px}.pf-signs{display:flex;flex-wrap:wrap;gap:4px}
        .pf-sign{display:inline-flex;flex-direction:column;align-items:center;width:34px}.pf-sign small{font-size:9px}
        .pf-core{display:grid;grid-template-columns:repeat(4,1fr);gap:2px 10px}.pf-w{display:inline-block;margin-right:4px;vertical-align:middle}
        .pf-sent{margin:4px 0}.pf-lines svg{display:block;max-width:100%;height:auto}.pf-rtl svg{margin-left:auto}.pf-columns{display:flex;flex-direction:row-reverse;justify-content:flex-end;gap:6px}table{border-collapse:collapse;width:100%}td,th{border-bottom:1px solid #ddd;padding:2px 4px;text-align:left}
        svg{color:#111;fill:currentColor}button{display:none}
      </style>${sheet.innerHTML}`);
    w.document.close();
    w.focus();
    w.print();
}
