/**
 * Longer texts (DJ, 31 Oct 2026): a news report, a letter, a folk tale or a
 * proclamation (js/engine/text/texts.js), or any English typed in, set in a
 * language as it stood in a given year and printed in its script as a page:
 * a headline, then paragraphs, the lines running the script's way (right to
 * left, in columns from the right, or turning as the ox ploughs). Under the
 * page, each paragraph in the language's own letters, said (▶) and in
 * English. The canon names in it (the country and its largest city) are read
 * in the language's sounds, as the Place names tab reads them. Worked out
 * live, so a reroll changes it.
 */

import { esc } from '../views.js';
import { projectFor, configFor, stateAtYear } from '../lang-project.js';
import { loadScripts, scriptOf, writePassage, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { wordSvg } from '../engine/script/write.js';
import { translate } from '../engine/text/translate.js';
import { TEXTS, fillText } from '../engine/text/texts.js';
import { readerJson, readerFrom, readName } from '../engine/text/places.js';
import { loadGazetteer } from './places.js';
import { sayButton, say } from '../speech.js';

let SCRIPTS = null;
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const PAGE = { bg: '#f3eddc', edge: '#cdbf9c', ink: '#1d1a15' };

/**
 * English set in a language with canon names in it: the names joined into
 * one word for the translator (Port_Kahina), read in the language's sounds
 * for the script, and spelt as the canon spells them. -> (english) =>
 * { english, sentences, missing }.
 */
export function setterFor(st, names) {
    const canon = new Map(names.filter(Boolean).map((n) => [n.toLowerCase(), n]));
    const joined = (s) => { let t = s; for (const n of canon.values()) if (/\s/.test(n)) t = t.split(n).join(n.replace(/\s+/g, '_')); return t; };
    const reader = readerFrom(readerJson(st));
    const nameWords = (w) => {
        const name = canon.get(w.ipa) ?? w.spelling;
        const r = readName(name, reader);
        return r.parts.filter((p) => p.form.length).map((p, i) => ({ ...w, form: p.form, ipa: p.form.map((ph) => ph.ipa).join(''), spelling: i ? '' : name }));
    };
    // (options for the translator: { polite } for the polite "you")
    return (english, options = {}) => {
        const t = translate(st, joined(english), options);
        const sentences = t.sentences.map((x) => {
            const words = x.words.flatMap((w) => (w.proper ? nameWords(w) : [w]));
            // the canon spelling of a name, never the translator's lower-cased one
            let spelling = x.spelling;
            for (const n of canon.values()) spelling = spelling.replace(new RegExp(n.replace(/\s+/g, '[ _]'), 'ig'), n);
            return { ...x, words, spelling, ipa: words.map((w) => w.ipa).join(' ') };
        });
        return { english, sentences, missing: t.missing };
    };
}

/** The country that speaks a language (its own, else one of its family's), and that country's largest city. */
export function namesFor(gaz, model, langId, country) {
    const states = gaz?.states || {};
    const rootOf = (id) => model.familyRootOf.get(id);
    // of several, the most populous (Standard Dahen is Dahe's before Cloja's)
    const size = (k) => (states[k].cities || []).reduce((a, c) => a + (c.pop ?? 0), 0);
    const biggest = (ks) => ks.sort((a, b) => size(b) - size(a))[0];
    const pick = country && states[country] ? country
        : biggest(Object.keys(states).filter((k) => (states[k].official || []).includes(langId)))
        ?? biggest(Object.keys(states).filter((k) => (states[k].official || []).some((o) => rootOf(o) && rootOf(o) === rootOf(langId))));
    if (!pick) return { country: null, city: null };
    const cities = [...(states[pick].cities || [])].sort((a, b) => (b.pop ?? 0) - (a.pop ?? 0));
    return { country: pick, city: cities[0]?.name ?? null };
}

/** Lines of written words, each no longer than `run`, as the inscriptions set them. */
export function setLines(stage, words, size, run) {
    const vertical = stage.direction === 'ttb';
    const lines = [];
    let cur = [], len = 0;
    for (const w of words) {
        const one = wordSvg(stage, [w], size);
        const wl = +(vertical ? /height="([\d.]+)"/.exec(one)[1] : /width="([\d.]+)"/.exec(one)[1]);
        if (cur.length && len + wl > run) { lines.push(cur); cur = []; len = 0; }
        cur.push(w);
        len += wl + size * 0.35;
    }
    if (cur.length) lines.push(cur);
    return lines.map((ln) => { const s = wordSvg(stage, ln, size); return { s, w: +/width="([\d.]+)"/.exec(s)[1], h: +/height="([\d.]+)"/.exec(s)[1] }; });
}

/** The page: blocks of lines (the headline, then each paragraph), set the script's way. */
function pageSvg(stage, blocks) {
    const vertical = stage.direction === 'ttb', rtl = stage.direction === 'rtl';
    const pad = 44;
    const inner = (s) => s.slice(s.indexOf('>') + 1, s.lastIndexOf('</svg>'));
    const parts = [];
    let W, H;
    if (vertical) {
        // columns from the right; a wider gap between paragraphs
        const colGap = 10, blockGap = 30;
        H = pad * 2 + Math.max(...blocks.flatMap((b) => b.lines.map((l) => l.h)));
        let x = pad;
        const cols = [];
        blocks.forEach((b, bi) => { if (bi) x += blockGap - colGap; for (const l of b.lines) { cols.push({ l, x }); x += l.w + colGap; } });
        W = x - colGap + pad;
        for (const { l, x: cx } of cols) parts.push(`<g transform="translate(${(W - cx - l.w).toFixed(1)},${pad})">${inner(l.s)}</g>`);
    } else {
        const lineGap = 8, blockGap = 22;
        W = pad * 2 + Math.max(...blocks.flatMap((b) => b.lines.map((l) => l.w)));
        let y = pad, n = 0;
        blocks.forEach((b, bi) => {
            if (bi) y += blockGap - lineGap;
            for (const l of b.lines) {
                // the headline centred; the paragraphs from the side the script starts on
                const lx = b.centre ? (W - l.w) / 2 : rtl ? W - pad - l.w : pad;
                const flip = stage.direction === 'boustrophedon' && n % 2 === 1;
                parts.push(flip ? `<g transform="translate(${(lx + l.w).toFixed(1)},${y.toFixed(1)}) scale(-1,1)">${inner(l.s)}</g>` : `<g transform="translate(${lx.toFixed(1)},${y.toFixed(1)})">${inner(l.s)}</g>`);
                y += l.h + lineGap;
                n += 1;
            }
            if (bi === 0 && b.centre) { parts.push(`<rect x="${pad}" y="${(y + 2).toFixed(1)}" width="${W - pad * 2}" height="1.4" opacity="0.5"/>`); y += 10; }
        });
        H = y - lineGap + pad;
    }
    return `<svg xmlns="http://www.w3.org/2000/svg" class="tx-page" viewBox="0 0 ${W.toFixed(0)} ${H.toFixed(0)}" width="${W.toFixed(0)}" height="${H.toFixed(0)}">
      <rect width="${W.toFixed(0)}" height="${H.toFixed(0)}" fill="${PAGE.bg}" stroke="${PAGE.edge}" stroke-width="1.5"/><g fill="${PAGE.ink}">${parts.join('')}</g></svg>`;
}

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!SCRIPTS) { el.innerHTML = '<div class="hint">Loading the scripts…</div>'; SCRIPTS = await loadScripts(); }
    const gaz = await loadGazetteer();
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated).sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    state.year ??= presentYear;
    state.kind ??= 'news';
    state.own ??= 'The ships came into the harbour at dawn. The sailors carried salt and cloth to the market, and the merchants paid them in silver.';
    const lang = model.byId.get(state.lang);
    const states = Object.keys(gaz?.states || {}).sort();
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="tx-lang" list="tx-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="tx-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>as in <input id="tx-year" type="number" value="${state.year}" style="width:7em" title="negative for BFA"></label>
        <label>Text <select id="tx-kind">${TEXTS.map((t) => `<option value="${t.id}"${t.id === state.kind ? ' selected' : ''}>${esc(t.name)}</option>`).join('')}<option value="own"${state.kind === 'own' ? ' selected' : ''}>your own</option></select></label>
        <label>Country <input id="tx-country" list="tx-states" value="${esc(state.country ?? '')}" placeholder="the language's own" style="width:12em"></label>
        <datalist id="tx-states">${states.map((s) => `<option value="${esc(s)}">`).join('')}</datalist>
        <button class="btn" id="tx-print">Print</button> <button class="btn" id="tx-save">Download SVG</button> <button class="btn" id="tx-hear" title="The whole text read aloud, a pause between its sentences">Hear it all</button>
      </div>
      ${state.kind === 'own' ? `<textarea id="tx-own" rows="4" style="width:100%;max-width:760px" title="a blank line starts a new paragraph">${esc(state.own)}</textarea><br><button class="btn" id="tx-set">Set it</button>` : ''}
      <div id="tx-out"><div class="hint">Working it out…</div></div>`;
    const again = () => render(el, ctx);
    el.querySelector('#tx-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; again(); } });
    el.querySelector('#tx-year').addEventListener('change', (e) => { state.year = Math.round(+e.target.value || presentYear); again(); });
    el.querySelector('#tx-kind').addEventListener('change', (e) => { state.kind = e.target.value; again(); });
    el.querySelector('#tx-country').addEventListener('change', (e) => { const v = e.target.value.trim(); state.country = states.find((s) => s.toLowerCase() === v.toLowerCase()) ?? null; again(); });
    el.querySelector('#tx-set')?.addEventListener('click', () => { state.own = el.querySelector('#tx-own').value; again(); });
    el.querySelector('#tx-save').addEventListener('click', () => {
        const svg = el.querySelector('#tx-out svg.tx-page');
        if (!svg) return;
        const a = document.createElement('a');
        a.href = URL.createObjectURL(new Blob([svg.outerHTML], { type: 'image/svg+xml' }));
        a.download = `${(lang?.name ?? 'text').replace(/\W+/g, '-')}-${state.kind}.svg`;
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 2000);
    });
    // the whole page aloud: every paragraph's sentences in turn (each ▶ under the page says one)
    el.querySelector('#tx-hear').addEventListener('click', () => {
        const all = [...el.querySelectorAll('#tx-out .tx-para [data-say]')].map((b) => b.getAttribute('data-say')).join(' ‖ ');
        if (all) say(all, { lang: el.querySelector('#tx-out .tx-para [data-lang]')?.getAttribute('data-lang') });
    });
    el.querySelector('#tx-print').addEventListener('click', () => {
        const page = el.querySelector('#tx-out .tx-art')?.innerHTML, notes = el.querySelector('#tx-out .tx-notes')?.innerHTML;
        if (!page) return;
        const w = window.open('', '_blank');
        if (!w) return;
        w.document.write(`<!doctype html><meta charset="utf-8"><title>${esc(lang?.name ?? '')}</title><style>body{font-family:Georgia,serif;margin:24px;color:#111}svg{max-width:100%;height:auto}.hint{color:#555}button{display:none}</style>${page}${notes ?? ''}`);
        w.document.close();
        w.focus();
        setTimeout(() => w.print(), 300);
    });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#tx-out');
    try {
        const line = [];
        for (let n = lang; n; n = n.parentId ? model.byId.get(n.parentId) : null) line.unshift(n);
        const year = Math.min(state.year, presentYear);
        if (year < (line[0].born ?? -Infinity)) { out.innerHTML = `<div class="views-empty">${esc(line[0].name)}, the oldest of the line, is first spoken in ${yr(line[0].born)}.</div>`; return; }
        const node = [...line].reverse().find((n) => (n.born ?? -Infinity) <= year) ?? line[0];
        const project = projectFor(model, node.id, presentYear);
        const st = stateAtYear(project, node.id, year) || project.stateOf(node.id);
        const sc = scriptOf(SCRIPTS, node.id, year, (x) => model.byId.get(x)?.parentId, st);
        const names = namesFor(gaz, model, lang.id, state.country);
        const text = state.kind === 'own'
            ? { title: null, paragraphs: state.own.split(/\n\s*\n/).map((p) => p.replace(/\s+/g, ' ').trim()).filter(Boolean) }
            : fillText(TEXTS.find((t) => t.id === state.kind) || TEXTS[0], { country: names.country, city: names.city });
        const setOne = setterFor(st, [names.country, names.city]);
        const title = text.title ? setOne(text.title) : null;
        const paras = text.paragraphs.map(setOne);
        const missing = [...new Set([title, ...paras].filter(Boolean).flatMap((p) => p.missing))];
        let art = '';
        if (sc) {
            const stage = sc.stage;
            const writeAll = (p) => p.sentences.flatMap((x) => writePassage(stage, st, x.words.filter((w) => w.form?.length)));
            const vertical = stage.direction === 'ttb';
            const blocks = [];
            if (title) blocks.push({ centre: !vertical, lines: setLines(stage, writeAll(title), vertical ? 34 : 38, vertical ? 560 : 620) });
            for (const p of paras) blocks.push({ lines: setLines(stage, writeAll(p), vertical ? 24 : 26, vertical ? 560 : 620) });
            art = blocks.some((b) => b.lines.length) ? `<div class="tx-art">${pageSvg(stage, blocks.filter((b) => b.lines.length))}</div>` : '';
        }
        const where = names.country ? ` The names are ${esc(names.country)}${names.city ? ` and its largest city, ${esc(names.city)}` : ''}, read in its sounds.` : '';
        out.innerHTML = `<div class="hint">${esc(node.name)} as it stood in ${yr(year)}, ${sc ? `printed in the ${esc(sc.stage.name)}${sc.stage.direction === 'rtl' ? ', right to left' : sc.stage.direction === 'ttb' ? ', in columns from the right' : sc.stage.direction === 'boustrophedon' ? ', its lines turning as the ox ploughs' : ''}` : 'not yet written: no script had reached it'}.${where}</div>
          ${art}
          <div class="tx-notes">${[title, ...paras].filter(Boolean).map((p, i) => `<div class="tx-para">${p.sentences.map((x) => `<b>${esc(x.spelling)}</b>`).join(' ')} ${sayButton(p.sentences.map((x) => `${x.ipa}${x.spelling.endsWith('?') ? '?' : ''}`).join(' ‖ '), 'Hear it', st)}
            <div class="ipa hint">/${esc(p.sentences.map((x) => x.ipa).join(' ‖ '))}/</div><div class="hint">${i === 0 && title ? '<i>Headline:</i> ' : ''}${esc(p.english)}</div></div>`).join('')}
          ${missing.length ? `<div class="hint">No word yet for: ${esc(missing.join(', '))} (left in English, in angle brackets).</div>` : ''}</div>`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
