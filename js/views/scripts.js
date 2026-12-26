/**
 * Scripts: the writing systems as a tree over time (data/scripts.json,
 * scripts/build-scripts.js). A stage's signs with what each stands for and
 * where it came from; one sign followed from its picture down every branch;
 * and a word written in the script.
 */

import { esc } from '../views.js';
import { projectFor, stateAtYear } from '../lang-project.js';
import { writeWord, wordSvg } from '../engine/script/write.js';
import { translate, analyseEnglish } from '../engine/text/translate.js';
import { writePassage, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { wordsWithNames } from '../engine/text/places.js';
import { hydrate } from '../engine/script/strokes.js';
import { renderEditor } from './glyph-editor.js';
import { renderHands } from './script-hands.js';
import { renderSwitches } from './script-switches.js';
import { renderSpecimens } from './script-specimens.js';
import { writingSvg, playWriting } from './watch-writing.js';

let data = null;
const lab = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const svg = (sign, size = 54) => `<svg class="sc-glyph" viewBox="0 0 100 100" width="${size}" height="${size}"><path d="${sign.path}"/></svg>`;
const valueOf = (s) => s.value?.sound ?? s.value?.syllable ?? s.value?.word ?? '';

export async function render(el, ctx) {
    const { model, state } = ctx;
    if (!data) {
        const res = await fetch('data/scripts.json', { cache: 'no-store' });
        if (!res.ok) { el.innerHTML = '<div class="views-empty">data/scripts.json is missing: run npm run scripts.</div>'; return; }
        data = await res.json();
        for (const st of data.stages) if (st.logographic) hydrate(st);
        // a word-sign's note is kept where the sign was made; the later stages read it from there
        const stageOf = new Map(data.stages.map((st) => [st.id, st]));
        for (const st of data.stages) {
            if (!st.logographic) continue;
            for (const sg of st.signs) {
                if (sg.origin) continue;
                let cur = sg, at = st;
                while (cur && !cur.origin && cur.from) { at = stageOf.get(at.parent); cur = at?.signs.find((x) => x.id === cur.from); }
                if (cur?.origin) sg.origin = cur.origin;
            }
        }
        // the built notes say "undefined" for a sound sign, which has no picture to name (engine/script/adopt.js)
        for (const st of data.stages) for (const sg of st.signs) if (sg.origin) sg.origin = sg.origin.replace('(undefined, ', '(');
    }
    const stages = data.stages;
    const byId = new Map(stages.map((s) => [s.id, s]));
    const name = (id) => model.byId.get(id)?.name ?? id;
    state.stage ??= stages[stages.length - 1].id;
    state.tab ??= 'signs';
    const stage = byId.get(state.stage) || stages[0];
    const lineage = (stageId, signId) => { const out = []; let s = byId.get(stageId), id = signId; while (s && id) { const sign = s.signs.find((x) => x.id === id); if (!sign) break; out.unshift({ stage: s, sign }); id = sign.from; s = byId.get(s.parent); } return out; };
    const tips = stages.filter((s) => !stages.some((x) => x.parent === s.id) && s.users.some((u) => u.until == null));   // (a script given up, as Nemila, is no face of 1765)
    const users = stage.users.map((u) => `${name(u.lang)} ${u.until == null ? 'from ' : ''}${lab(u.from)}${u.until == null ? '' : ` to ${lab(u.until)}`}`).join(', ');

    el.innerHTML = `
      <div class="views-controls">
        <label>Script <select id="sc-stage">${stages.map((s) => `<option value="${s.id}"${s.id === stage.id ? ' selected' : ''}>${esc(s.name)} (${lab(s.year)})</option>`).join('')}</select></label>
        <button class="views-tab${state.tab === 'signs' ? ' on' : ''}" data-tab="signs">Signs</button>
        <button class="views-tab${state.tab === 'time' ? ' on' : ''}" data-tab="time">One sign through time</button>
        <button class="views-tab${state.tab === 'write' ? ' on' : ''}" data-tab="write">Write</button>
        <button class="views-tab${state.tab === 'type' ? ' on' : ''}" data-tab="type">Type</button>
        <button class="views-tab${state.tab === 'chart' ? ' on' : ''}" data-tab="chart">Alphabet chart</button>
        <button class="views-tab${state.tab === 'edit' ? ' on' : ''}" data-tab="edit" title="draw a sign yourself, or trace one from a drawing">Draw</button>
        ${stage.logographic ? '' : `<button class="views-tab${state.tab === 'hands' ? ' on' : ''}" data-tab="hands" title="pick this script's hand from four">Hands</button>`}
        <button class="views-tab${state.tab === 'switches' ? ' on' : ''}" data-tab="switches" title="the script history's proposed switches, to veto">Switches</button>
        <button class="views-tab${state.tab === 'specimens' ? ' on' : ''}" data-tab="specimens" title="every face printed in 1765 on one page, the same words in each">Specimens</button>
        <span class="hint" id="sc-stamp">scripts built ${esc(data.generatedAt.slice(0, 16).replace('T', ' '))}</span>
      </div>
      <h3 class="ty-head">${esc(stage.name)} <span class="hint">${lab(stage.year)} · ${esc(stage.type)} · ${esc(dirLabel(stage.direction))} · ${esc(data.ductus[stage.ductus]?.label ?? stage.ductus)} · ${esc(users)}</span></h3>
      ${state.savedNote ? `<div class="hint sc-saved">${esc(state.savedNote)}</div>` : ''}
      ${stage.note ? `<div class="hint">${esc(stage.note)}</div>` : ''}
      <div class="hint">${stage.changes.map((c) => `<b>${esc(c.kind)}</b>: ${esc(c.note)} <i>(${esc(c.analogue)})</i>`).join(' · ')}</div>
      <div id="sc-body"></div>`;
    el.querySelector('#sc-stage').addEventListener('change', (e) => { state.stage = e.target.value; state.sign = null; render(el, ctx); });
    el.querySelectorAll('[data-tab]').forEach((b) => b.addEventListener('click', () => { state.tab = b.dataset.tab; render(el, ctx); }));
    const body = el.querySelector('#sc-body');

    if (state.tab === 'signs') {
        const cell = (s) => `<button class="sc-cell${state.sign === s.id ? ' on' : ''}${s.own ? ' sc-own' : ''}" data-sign="${esc(s.id)}" title="${esc([s.origin ?? (s.concept ? `a picture of ${s.concept}${s.word ? `, ${s.word}` : ''}` : ''), s.own === 'hand' ? 'in the hand you picked' : s.own ? 'drawn by you' : ''].filter(Boolean).join('; '))}">${s.upperPath ? `<span class="sc-pair">${svg({ path: s.upperPath }, 44)}${svg(s, 44)}</span>` : svg(s)}<small>${esc(valueOf(s))}${s.value?.word && s.value?.syllable ? ` · ${esc(s.value.word)}` : ''}</small></button>`;
        body.innerHTML = `<div class="hint">Click a sign to follow it through time, or double-click it to draw it yourself. Hover for where it came from.${stage.signs.some((x) => x.own) || Object.values(stage.marks || {}).some((m) => m.own) || (stage.numerals || []).some((n) => n.own) ? ' A corner tick marks what you drew or put in a hand of your own.' : ''} Double-click a vowel mark or a numeral to draw it too.${stage.bicameral ? ' Two shapes are the capital and the small letter.' : ''}${stage.separator && stage.separator !== 'none' ? ` Words are parted by a ${esc(stage.separator)}.` : ''}</div>
          <div class="sc-grid">${stage.signs.map(cell).join('')}</div>
          ${stage.marks ? `<h4 class="ty-head">Vowel marks <span class="hint">the built-in vowel ${esc(stage.inherent ?? '')} has none</span></h4><div class="sc-grid">${Object.entries(stage.marks).map(([v, m]) => `<span class="sc-cell${m.own ? ' sc-own' : ''}" data-mark="${esc(v)}" title="${esc(m.at)}${m.from ? ', the vowel letter made small' : ''}${m.own ? '; drawn by you' : ''}; double-click to draw it">${svg(m, 44)}<small>${esc(v)}</small></span>`).join('')}</div>` : ''}
          ${(stage.numerals || []).length ? `<h4 class="ty-head">Numerals</h4><div class="sc-grid">${stage.numerals.map((n) => `<span class="sc-cell${n.own ? ' sc-own' : ''}" data-num="${n.value}" title="${esc(n.origin)}${n.own ? '; drawn by you' : ''}; double-click to draw it">${svg(n, 44)}<small>${n.value}</small></span>`).join('')}</div>` : ''}
          ${(stage.dropped || []).length ? `<div class="hint">Fell out of use here: ${esc(stage.dropped.map((d) => d.was ?? d.concept).filter(Boolean).join(' '))}</div>` : ''}`;
        body.querySelectorAll('[data-sign]').forEach((b) => {
            let wait = null;
            // one click follows the sign, two draw it (the first click waits a moment for a second)
            b.addEventListener('click', () => { clearTimeout(wait); wait = setTimeout(() => { state.sign = b.dataset.sign; state.tab = 'time'; render(el, ctx); }, 260); });
            b.addEventListener('dblclick', () => { clearTimeout(wait); state.sign = b.dataset.sign; state.edKind = 'sign'; state.tab = 'edit'; render(el, ctx); });
        });
        body.querySelectorAll('[data-mark]').forEach((b) => b.addEventListener('dblclick', () => { state.edKind = 'mark'; state.edMark = b.dataset.mark; state.tab = 'edit'; render(el, ctx); }));
        body.querySelectorAll('[data-num]').forEach((b) => b.addEventListener('dblclick', () => { state.edKind = 'numeral'; state.edNum = +b.dataset.num; state.tab = 'edit'; render(el, ctx); }));
        return;
    }
    // after a save the scripts and fonts are read again
    const onSaved = (log) => {
        data = null; fontsIndex = null;
        for (const f of fontFaces.values()) document.fonts.delete(f);
        fontFaces.clear(); fontsLoaded.clear(); fontsVersion = Date.now();
        const lines = String(log || '').split(/\r?\n/).filter((l) => /^(Own|Lock|Locked)\b|^The fonts were not/.test(l));
        state.savedNote = `Saved. ${lines.join(' ')}`;
        // the dictionary, the name forge, the translator and the language panels read the scripts again
        window.dispatchEvent(new Event(SCRIPTS_CHANGED));
        render(el, ctx);
    };
    if (state.tab === 'edit') { state.savedNote = null; return renderEditor(body, { stage, stages, state, valueOf, onSaved }); }
    if (state.tab === 'hands') { state.savedNote = null; return renderHands(body, { stage, stages, state, valueOf, onSaved }); }
    if (state.tab === 'switches') return renderSwitches(body, { stages, state, model });
    if (state.tab === 'specimens') return renderSpecimens(body, { stages, model, state, open: (id) => { state.stage = id; state.tab = 'signs'; render(el, ctx); } });
    if (state.tab === 'time') {
        const sign = stage.signs.find((s) => s.id === state.sign) || stage.signs[0];
        const chain = lineage(stage.id, sign.id);
        const rootSign = chain[0]?.sign;
        const rows = tips.map((tip) => {
            const tipSign = tip.signs.find((s) => lineage(tip.id, s.id)[0]?.sign.id === rootSign?.id);
            if (!tipSign) return '';
            return `<div class="sc-chain"><span class="sc-tip">${esc(tip.name)}</span>${lineage(tip.id, tipSign.id).map(({ stage: st, sign: sg }) => `<button class="sc-cell${st.id === stage.id ? ' on' : ''}${sg.own ? ' sc-own' : ''}" data-go="${esc(st.id)}|${esc(sg.id)}" title="${esc(st.name)}, ${lab(st.year)}: ${esc(sg.origin ?? '')}${sg.own ? ' (yours)' : ''}">${svg(sg, 44)}<small>${esc(valueOf(sg))}</small><em>${lab(st.year)}</em></button>`).join('<span class="sc-arrow">›</span>')}</div>`;
        }).join('');
        body.innerHTML = `<div class="hint">${esc(stage.name)}'s sign <b>${esc(valueOf(sign))}</b>${rootSign?.concept ? `, once a picture of ${esc(rootSign.concept)} (${esc(rootSign.word ?? '')}) in ${esc(byId.get(chain[0].stage.id).name)}` : ''}: what became of that picture on every branch.</div>
          <div class="sc-grid-select"><select id="sc-sign">${stage.signs.map((s) => `<option value="${s.id}"${s.id === sign.id ? ' selected' : ''}>${esc(valueOf(s))}${s.concept ? ` (${esc(s.concept)})` : ''}</option>`).join('')}</select> <button class="btn" id="sc-draw">Draw this sign</button></div>
          ${rows || '<div class="hint">This sign was made within its own script and has no older picture behind it.</div>'}`;
        body.querySelector('#sc-sign').addEventListener('change', (e) => { state.sign = e.target.value; render(el, ctx); });
        body.querySelector('#sc-draw').addEventListener('click', () => { state.sign = sign.id; state.edKind = 'sign'; state.tab = 'edit'; render(el, ctx); });
        body.querySelectorAll('[data-go]').forEach((b) => b.addEventListener('click', () => { const [st, sg] = b.dataset.go.split('|'); state.stage = st; state.sign = sg; render(el, ctx); }));
        return;
    }
    if (state.tab === 'chart') {
        /**
         * The chart the Evolution of the Alphabet posters draw: rows are the
         * stages from the pictures down to this script, columns each sign's
         * line of descent, a cross where a letter fell out of use, "from x"
         * where one split from another.
         */
        const path = []; for (let s = stage; s; s = byId.get(s.parent)) path.unshift(s);
        const cols = [], colOf = new Map();
        for (const sign of stage.signs) {
            const chain = lineage(stage.id, sign.id);
            const key = chain[0].sign.id;
            // a letter split from another shares its root: its own column from the split on
            const shared = cols.some((c) => c.key === key);
            cols.push({ key: shared ? `${key}:${sign.id}` : key, title: valueOf(sign) });
            const ci = cols.length - 1;
            for (const { sign: sg } of chain) if (!colOf.has(sg.id)) colOf.set(sg.id, ci);
        }
        // the letters an alphabet lost, not the word-signs a borrower never took up
        for (const st of path) for (const dr of (['abjad', 'alphabet', 'abugida'].includes(byId.get(st.parent)?.type) ? st.dropped : []) || []) {
            const ch = st.parent ? lineage(st.parent, dr.from) : [];
            if (!ch.length) continue;
            const key = ch[0].sign.id;
            if (cols.some((c) => c.key === key)) continue;
            cols.push({ key, title: `(${dr.was ?? dr.concept})`, lostAt: st.id });
            const ci = cols.length - 1;
            for (const { sign: sg } of ch) if (!colOf.has(sg.id)) colOf.set(sg.id, ci);
        }
        const rows = path.map((st) => `<tr><th>${esc(st.name)}<br><small class="hint">${lab(st.year)} · ${esc(st.type)}</small></th>${cols.map((c, ci) => {
            const sg = st.signs.find((x) => colOf.get(x.id) === ci);
            if (!sg) return `<td class="${c.lostAt === st.id ? 'sc-lost' : ''}">${c.lostAt === st.id ? '×' : ''}</td>`;
            const from = sg.splitFrom ? st.signs.find((p) => p.id === sg.splitFrom) : (sg.from ? byId.get(st.parent)?.signs.find((p) => p.id === sg.from) : null);
            const jumped = from && (sg.splitFrom || colOf.get(from.id) !== ci);
            return `<td><button class="sc-cell${sg.own ? ' sc-own' : ''}" data-go="${esc(st.id)}|${esc(sg.id)}" title="${esc(sg.origin ?? sg.concept ?? '')}${sg.own ? ' (yours)' : ''}">${svg(sg, 38)}${sg.upperPath ? svg({ path: sg.upperPath }, 38) : ''}<small>${esc(valueOf(sg))}</small>${jumped ? `<em>from ${esc(valueOf(from))}</em>` : ''}</button></td>`;
        }).join('')}</tr>`).join('');
        body.innerHTML = `<div class="hint">Each column is one sign's line of descent from the first pictures to ${esc(stage.name)}; a cross is a letter that fell out of use, "from x" one split from another. Click a cell to follow it.</div>
          <div class="sc-chartwrap"><table class="sc-chart"><tr><th></th>${cols.map((c) => `<th><small class="hint">${esc(c.title)}</small></th>`).join('')}</tr>${rows}</table></div>`;
        body.querySelectorAll('[data-go]').forEach((b) => b.addEventListener('click', () => { const [st, sg] = b.dataset.go.split('|'); state.stage = st; state.sign = sg; state.tab = 'time'; render(el, ctx); }));
        return;
    }
    if (state.tab === 'type') return renderType(body, stage, stages, state, name);
    // write
    state.lang ??= stage.users[0].lang;
    state.word ??= 'water';
    state.sentence ??= 'The king drinks water from the river.';
    const langs = stage.users.map((u) => u.lang).filter((id) => model.byId.has(id));
    body.innerHTML = `<div class="views-controls">
        <label>Language <select id="sc-lang">${langs.map((id) => `<option value="${id}"${id === state.lang ? ' selected' : ''}>${esc(name(id))}</option>`).join('')}</select></label>
        <label>Word (its English meaning) <input id="sc-word" value="${esc(state.word)}" style="width:160px"></label>
        <label>Sentence (English) <input id="sc-sentence" value="${esc(state.sentence)}" style="width:320px"></label>
        <span class="hint">as the language said it in ${lab(Math.max(stage.year, model.byId.get(state.lang)?.born ?? stage.year))}</span>
      </div><div id="sc-written" class="hint">Working it out…</div>`;
    body.querySelector('#sc-lang').addEventListener('change', (e) => { state.lang = e.target.value; render(el, ctx); });
    body.querySelector('#sc-word').addEventListener('change', (e) => { state.word = e.target.value; render(el, ctx); });
    body.querySelector('#sc-sentence').addEventListener('change', (e) => { state.sentence = e.target.value; render(el, ctx); });
    const out = body.querySelector('#sc-written');
    try {
        // (Lastnu too: js/lang-project.js opens it as it was built, its whole dictionary and grammar)
        const st = (() => {
            const project = projectFor(model, state.lang, ctx.presentYear);
            if (!project) throw new Error(`${name(state.lang)}: this family has no engine configuration.`);
            const node = model.byId.get(state.lang);
            const year = Math.max(stage.year, node.born);
            return stateAtYear(project, state.lang, Math.min(year, ctx.presentYear)) || project.stateOf(state.lang);
        })();
        const g = state.word.trim().toLowerCase();
        const e = st.entries.find((x) => x.gloss === g && x.core && !x.retired && !x.paradigm) || st.entries.find((x) => x.gloss === g && !x.retired && !x.paradigm);
        if (!e) {
            const some = st.entries.filter((x) => !x.retired && !x.paradigm && x.core).slice(0, 8).map((x) => x.gloss).join(', ');
            out.innerHTML = `<div class="hint">${esc(name(state.lang))} has no word listed for "${esc(g)}" (it has: ${esc(some)} …).</div>`;
            return;
        }
        const written = writeWord(stage, e.form, g, st.phonotactics, { capital: !!stage.bicameral, domain: e.domain ?? null });
        // the sentence, translated into the language as it stood then and written in this script
        let passage = '';
        if (state.sentence.trim()) {
            try {
                const t = translate(st, analyseEnglish(state.sentence));
                const lines = t.sentences.map((x) => ({ x, w: writePassage(stage, st, wordsWithNames(st, x.words)) })).filter((l) => l.w.length);
                passage = lines.map(({ x, w }) => `<div class="sc-word" style="overflow-x:auto">${wordSvg(stage, w, 40)}</div><div class="hint">${esc(x.spelling)} · /${esc(x.ipa)}/</div>`).join('');
            } catch (err) { passage = `<div class="hint">The sentence could not be translated: ${esc(err.message)}</div>`; }
        }
        // the word writes itself, stroke by stroke in the script's own hand (views/watch-writing.js)
        out.innerHTML = `${passage}<div class="sc-word" id="sc-watching">${writingSvg(stage, written, 64)}</div><button class="btn" id="sc-watch" title="the word drawn stroke by stroke, as a scribe writes it">Watch it written</button><div class="hint">${esc(e.ipa)} · ${written.map((w) => `${esc(valueOf(w.sign))}${w.mark ? `+${esc(w.mark)}` : ''}${w.bare ? ' (bare)' : ''}`).join(' ')}${stage.type === 'abugida' ? ` · the built-in vowel is ${esc(stage.inherent ?? '')}` : ''}${stage.type === 'abjad' ? ' · the vowels are not written' : ''}</div>`;
        const watching = out.querySelector('#sc-watching svg');
        playWriting(watching);
        out.querySelector('#sc-watch').addEventListener('click', () => playWriting(watching));
    } catch (err) { out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`; }
}

/** The fonts (data/fonts/index.json, scripts/build-fonts.js), loaded once; each face's font added to the page when first typed in. */
let fontsIndex = null;
const fontsLoaded = new Set();
const fontFaces = new Map();
let fontsVersion = 0;   // set when a save rebuilt the fonts, so the browser fetches them anew
/**
 * Typed text in a joined script with each letter in its form for its place in
 * the word (js/engine/script/joining.js; the fonts carry the forms at code
 * points of their own, scripts/build-fonts.js). An abjad's vowels, which have
 * no letters, are passed over, so they break no word.
 */
/**
 * A typed letter the script has no sign for, read as its nearest sound the
 * script does have (DJ, 30 Oct 2026: typed text must never show a Latin
 * letter): e as i or ɛ, v as b or w, h as x or a glottal stop, as a script
 * spells a foreign word with the letters it has. Anything with no near sound
 * is left out.
 */
const NEAR = { a: ['ɑ', 'æ', 'ə', 'ɐ'], e: ['ɛ', 'e̞', 'i', 'ə', 'æ'], i: ['ɪ', 'e', 'j', 'ɨ'], o: ['ɔ', 'o̞', 'u', 'ɒ'], u: ['ʊ', 'o', 'w', 'ʉ'], y: ['j', 'i', 'ɥ'], w: ['u', 'v', 'ʋ', 'β'],
    b: ['p', 'β', 'v', 'm'], c: ['k', 's', 't͡ʃ', 'ʃ'], d: ['t', 'ð', 'ɗ', 'ɖ'], f: ['ɸ', 'p', 'v', 'θ'], g: ['ɡ', 'k', 'ɣ', 'x'], h: ['x', 'ħ', 'χ', 'ʔ', 'ç', 'ɦ'], j: ['ʒ', 'd͡ʒ', 'ʝ', 'i', 'y'],
    k: ['q', 'x', 'ɡ', 'c'], l: ['ɾ', 'r', 'ɫ', 'ɭ', 'ʎ'], m: ['n', 'b', 'p'], n: ['ŋ', 'ɲ', 'm', 'ɳ'], p: ['b', 'ɸ', 'f'], q: ['k', 'χ', 'ɢ'], r: ['ɾ', 'l', 'ʁ', 'ɹ', 'ɽ'],
    s: ['ʃ', 'z', 'θ', 'ɕ', 'ʂ', 'ts'], t: ['d', 'θ', 'ʈ', 'ʔ'], v: ['b', 'w', 'β', 'f', 'ʋ'], x: ['k', 'χ', 'h', 'ç'], z: ['s', 'ʒ', 'ʐ', 'ð'] };
function keyFor(ch, byKey, bySound) {
    const lower = ch.toLowerCase();
    if (byKey.has(ch)) return byKey.get(ch);
    if (byKey.has(lower)) return byKey.get(lower);
    for (const alt of NEAR[lower] || []) { const m = byKey.get(alt) || bySound.get(alt); if (m) return m; }
    return null;
}

function shapeTyped(text, f) {
    const forms = new Map(f.map.filter((m) => m.kind === 'form').map((m) => [`${m.of}:${m.form}`, m.cp]));
    const byKey = new Map(); for (const m of f.map) for (const k of m.keys) if (!byKey.has(k)) byKey.set(k, m);
    const byCp = new Map(f.map.map((m) => [m.cp, m]));
    const bySound = new Map(f.map.filter((m) => m.value?.sound).map((m) => [m.value.sound, m]));
    // an abugida's vowel after a consonant is that consonant's mark, the inherent vowel none (js/engine/script/marks.js)
    const marks = new Map(f.map.filter((m) => m.kind === 'mark' && m.value?.mark).map((m) => [m.value.mark, m.cp]));
    if (f.type === 'abugida' && marks.size) {
        let out = '', prevC = false;
        for (const ch of text) {
            const m = (/\p{L}/u.test(ch) ? keyFor(ch, byKey, bySound) : null) ?? byCp.get(ch.codePointAt(0));
            if (!m && /\p{L}/u.test(ch) && !/[aeiouəɛɔɨʉæɑ]/u.test(ch)) continue;   // a letter with no sign near it is left out, never shown in Latin
            const vowel = /[aeiouəɛɔɨʉæɑ]/u.test(ch);
            if (vowel && prevC) { if (ch !== (f.inherent || 'a')) { const mk = marks.get(ch) ?? NEAR[ch]?.map((x) => marks.get(x)).find(Boolean); out += mk ? String.fromCodePoint(mk) : m ? String.fromCodePoint(m.cp) : ''; } prevC = false; continue; }
            if (!m && /\p{L}/u.test(ch)) continue;
            out += m ? String.fromCodePoint(m.cp) : ch;
            prevC = !!m && m.kind === 'letter' && m.value?.kind !== 'V';
        }
        return out;
    }
    // a script without joined forms: every letter its sign, or its nearest sound's, or nothing
    if (!forms.size) return [...text].map((ch) => {
        if (f.type === 'abjad' && /[aeiouAEIOU]/.test(ch)) return '';
        if (!/\p{L}/u.test(ch)) return ch;
        const m = keyFor(ch, byKey, bySound) ?? byCp.get(ch.codePointAt(0));
        return m ? String.fromCodePoint(m.cp) : '';
    }).join('');
    const tokens = [];
    for (const ch of text) {
        if (f.type === 'abjad' && /[aeiouAEIOU]/.test(ch)) continue;
        const m = (/\p{L}/u.test(ch) ? keyFor(ch, byKey, bySound) : null) ?? byCp.get(ch.codePointAt(0));
        if (!m && /\p{L}/u.test(ch)) continue;   // never a Latin letter
        tokens.push(m && m.kind === 'letter' && forms.has(`${m.cp}:fina`) ? { m } : m ? { ch: String.fromCodePoint(m.cp) } : { ch });
    }
    let out = '';
    tokens.forEach((t, i) => {
        if (!t.m) { out += t.ch; return; }
        const prev = tokens[i - 1]?.m, next = tokens[i + 1]?.m;
        const fromPrev = !!prev && prev.value?.joins !== 'right';
        const toNext = !!next && t.m.value?.joins !== 'right';
        const form = fromPrev && toNext ? 'medi' : fromPrev ? 'fina' : toNext ? 'init' : null;
        out += String.fromCodePoint(form ? forms.get(`${t.m.cp}:${form}`) ?? t.m.cp : t.m.cp);
    });
    return out;
}

async function renderType(body, stage, stages, state, name) {
    if (!fontsIndex) {
        const res = await fetch('data/fonts/index.json', { cache: 'no-store' });
        fontsIndex = res.ok ? await res.json() : { fonts: [] };
    }
    // the print face, or the hand beside it (scripts/build-fonts.js handStage)
    state.hand ??= false;
    const faceOf = (id) => fontsIndex.fonts.find((x) => x.stage === id && !!x.hand === state.hand) || fontsIndex.fonts.find((x) => x.stage === id);
    let f = faceOf(stage.id);
    if (!f) {
        // only the modern faces have fonts: the stage's own descendant, if it has one
        const down = (id) => { const kids = stages.filter((s) => s.parent === id); if (!kids.length) return id; return down(kids[0].id); };
        const tip = down(stage.id);
        f = faceOf(tip);
        if (!f) { body.innerHTML = '<div class="hint">No font is built for this face: run npm run fonts.</div>'; return; }
        body.innerHTML = `<div class="hint">Fonts are built for the modern faces: this is the ${esc(f.name)}, the face this one became.</div>`;
    } else body.innerHTML = '';
    if (!fontsLoaded.has(f.family)) {
        try { const face = new FontFace(f.family, `url(${f.file}${fontsVersion ? `?v=${fontsVersion}` : ''})`); await face.load(); document.fonts.add(face); fontsLoaded.add(f.family); fontFaces.set(f.family, face); } catch (err) { body.innerHTML += `<div class="views-empty">The font did not load: ${esc(err.message)}</div>`; return; }
    }
    state.typed ??= 'water king mountain';
    const keys = f.map.filter((m) => m.keys.length).map((m) => `<span class="sc-key"><b>${esc(m.keys.join(' '))}</b> → <span style="font-family:'${esc(f.family)}';font-size:22px">${String.fromCodePoint(m.cp)}</span> <small class="hint">${esc(m.value?.sound ?? m.value?.numeral ?? m.value?.word ?? '')}</small></span>`);
    const signs = f.map.filter((m) => !m.keys.length && (m.kind === 'word' || m.kind === 'syllable' || m.kind === 'mark')).slice(0, 60);
    const vertical = f.direction === 'ttb', rtl = f.direction === 'rtl';
    const style = `font-family:'${esc(f.family)}';font-size:44px;line-height:1.3;color:var(--text);padding:10px 12px;border:1px solid var(--border-soft);border-radius:6px;min-height:70px;white-space:pre-wrap;word-break:break-all;${rtl ? 'direction:rtl;text-align:right;' : ''}${vertical ? 'writing-mode:vertical-rl;text-orientation:upright;min-height:320px;' : ''}`;
    body.innerHTML += `<div class="views-controls">
        <label>Type <textarea id="sc-typed" rows="2" style="width:420px;font:inherit">${esc(state.typed)}</textarea></label>
        ${fontsIndex.fonts.some((x) => x.stage === f.stage && x.hand) ? `<label><input type="checkbox" id="sc-hand"${state.hand ? ' checked' : ''}> handwritten</label>` : ''}
        <a class="hint" href="${esc(f.file)}" download>download ${esc(f.family)}.otf</a>${f.woff ? ` <a class="hint" href="${esc(f.woff)}" download>.woff (web)</a>` : ''}
      </div>
      <div id="sc-typed-out" style="${style}">${esc(shapeTyped(state.typed, f))}</div>
      <div class="hint">Set in the font ${esc(f.family)} (${f.glyphs} glyphs). A Latin letter types the sign for that sound, an IPA letter (ʃ θ ŋ) its sign; every sign has a code point from U+E000 in the script's order, listed in data/fonts/index.json.${f.type === 'abjad' ? ' The vowels have no letters.' : ''}${f.map.some((m) => m.kind === 'form') ? ' The letters join: each takes its initial, middle or final form as you type, and the forms have code points of their own after the signs.' : ''}${f.type === 'logographic' || f.type === 'logosyllabic' || f.type === 'hieroglyphic' ? ' Click a sign below to type it.' : ''}</div>
      <h4 class="ty-head">Keys</h4><div class="sc-keys">${keys.join('')}</div>
      ${signs.length ? `<h4 class="ty-head">Signs <span class="hint">the first ${signs.length}, by code point</span></h4><div class="sc-keys">${signs.map((m) => `<button class="sc-key sc-ins" data-cp="${m.cp}" title="U+${m.cp.toString(16).toUpperCase()}"><span style="font-family:'${esc(f.family)}';font-size:26px">${String.fromCodePoint(m.cp)}</span> <small class="hint">${esc(m.value?.word ?? m.value?.syllable ?? m.value?.mark ?? '')}</small></button>`).join('')}</div>` : ''}`;
    body.querySelector('#sc-hand')?.addEventListener('change', (e) => { state.hand = e.target.checked; renderType(body, stage, stages, state, name); });
    const ta = body.querySelector('#sc-typed'), out = body.querySelector('#sc-typed-out');
    ta.addEventListener('input', () => { state.typed = ta.value; out.textContent = shapeTyped(ta.value, f); });
    body.querySelectorAll('.sc-ins').forEach((b) => b.addEventListener('click', () => { ta.value += String.fromCodePoint(+b.dataset.cp); state.typed = ta.value; out.textContent = shapeTyped(ta.value, f); }));
}

const dirLabel = (d) => ({ ltr: 'left to right', rtl: 'right to left', ttb: 'top to bottom', boustrophedon: 'as the ox ploughs (each line the other way)' })[d] || d;

