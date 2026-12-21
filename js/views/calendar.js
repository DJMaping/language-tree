/**
 * Calendar and numbers (DJ, 31 Oct 2026): a language's numbers, its months
 * and days of the week, and a date written out, said (▶) and written in its
 * script with its own numerals (js/engine/lexicon/calendar.js). Worked out
 * live from the language as it stood in the year chosen.
 */

import { esc } from '../views.js';
import { projectFor, configFor, stateAtYear } from '../lang-project.js';
import { loadScripts, scriptOf, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord, wordSvg } from '../engine/script/write.js';
import { calendarCustoms, numberWords, monthNames, weekdayNames, dateWords, oldMonths, ENGLISH_MONTHS } from '../engine/lexicon/calendar.js';
import { parseWord } from '../engine/features.js';
import { landsOf } from './proverbs.js';
import { sayButton } from '../speech.js';

let SCRIPTS = null;
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });
let HOMES;
async function lands() {
    if (HOMES === undefined) {
        try { HOMES = (await (await fetch('data/canon/environment.json', { cache: 'no-store' })).json()).languages || {}; } catch { HOMES = {}; }
    }
    return HOMES;
}
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const ORDER = { dmy: 'day, month, year', ymd: 'year, month, day (as China, Japan and Hungary)', mdy: 'month, day, year (as the United States)' };

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!SCRIPTS) { el.innerHTML = '<div class="hint">Loading the scripts…</div>'; SCRIPTS = await loadScripts(); }
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu').sort((a, b) => a.name.localeCompare(b.name));
    const L = await lands();
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    state.year ??= presentYear;
    state.number ??= 1765;
    state.date ??= { day: 11, month: 6, year: 1760 };
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="ca-lang" list="ca-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="ca-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>as in <input id="ca-year" type="number" value="${state.year}" style="width:7em"></label>
        <label>Number <input id="ca-number" type="number" min="1" max="9999" value="${state.number}" style="width:6em"></label>
        <label>Date <input id="ca-day" type="number" min="1" max="31" value="${state.date.day}" style="width:4em">
          <select id="ca-month">${ENGLISH_MONTHS.map((m, i) => `<option value="${i + 1}"${i + 1 === state.date.month ? ' selected' : ''}>${m}</option>`).join('')}</select>
          <input id="ca-dyear" type="number" value="${state.date.year}" style="width:6em"></label>
      </div><div id="ca-out"><div class="hint">Working it out…</div></div>`;
    const again = () => render(el, ctx);
    el.querySelector('#ca-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; again(); } });
    el.querySelector('#ca-year').addEventListener('change', (e) => { state.year = Math.round(+e.target.value || presentYear); again(); });
    el.querySelector('#ca-number').addEventListener('change', (e) => { state.number = Math.max(1, Math.min(9999, Math.round(+e.target.value || 1))); again(); });
    for (const id of ['ca-day', 'ca-month', 'ca-dyear']) el.querySelector(`#${id}`).addEventListener('change', () => { state.date = { day: +el.querySelector('#ca-day').value || 1, month: +el.querySelector('#ca-month').value, year: Math.abs(+el.querySelector('#ca-dyear').value || 1) }; again(); });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#ca-out');
    try {
        const line = [];
        for (let n = lang; n; n = n.parentId ? model.byId.get(n.parentId) : null) line.unshift(n);
        const year = Math.min(state.year, presentYear);
        const node = [...line].reverse().find((n) => (n.born ?? -Infinity) <= year) ?? line[0];
        const project = projectFor(model, node.id, presentYear);
        const st = stateAtYear(project, node.id, year) || project.stateOf(node.id);
        const rootId = model.familyRootOf.get(node.id);
        const customs = calendarCustoms(configFor(rootId, model)?.seed ?? rootId);
        const sc = scriptOf(SCRIPTS, node.id, year, (x) => model.byId.get(x)?.parentId, st);
        // in the script: a word-sign script writes each part by its meaning (snow + moon, as Chinese 雪月), the others by sound
        const inScript = (w) => {
            if (!sc || !w?.ipa) return '';
            try {
                const words = sc.stage.logographic && w.signs ? [w.signs.flatMap((x) => writeWord(sc.stage, x.form, x.concept, st.phonotactics))]
                    : w.ipa.split(' ').map((x) => writeWord(sc.stage, parseWord(x), null, st.phonotactics));
                const ws = words.filter((x) => x.length);
                return ws.length ? `<span class="ca-w">${wordSvg(sc.stage, ws, 20)}</span>` : '';
            } catch { return ''; }
        };
        // a number in the script's own numerals (additive: thousands, hundreds, tens, a five, tallies)
        const numerals = (n) => {
            const by = new Map((sc?.stage.numerals || []).map((x) => [x.value, x]));
            if (!by.size) return '';
            const signs = [];
            for (const v of [1000, 100, 10]) while (by.has(v) && n >= v) { signs.push(by.get(v)); n -= v; }
            if (by.has(5) && n >= 5) { signs.push(by.get(5)); n -= 5; }
            while (n > 0) { const one = by.get(Math.min(n, 4)) || by.get(1); signs.push(one); n -= one.value; }
            const size = 20, k = size / 100;
            let x = 0;
            const parts = signs.map((s) => { const b = s.box || { x0: 0.2, x1: 0.8 }; const g = `<g transform="translate(${(x - b.x0 * size).toFixed(1)},0) scale(${k})"><path d="${s.path}"/></g>`; x += Math.max(0.08, b.x1 - b.x0) * size + size * 0.12; return g; });
            return `<span class="ca-w"><svg viewBox="0 0 ${Math.max(1, x).toFixed(0)} ${size}" width="${Math.max(1, x).toFixed(0)}" height="${size}" fill="currentColor">${parts.join('')}</svg></span>`;
        };
        const row = (label, w, extra = '') => `<tr><td>${label}</td><td>${w ? `<b>${esc(w.spelling)}</b>` : '<span class="hint">no word</span>'}</td><td class="ipa">${w ? `/${esc(w.ipa)}/ ${sayButton(w.ipa)}` : ''}</td><td>${w ? inScript(w) : ''}</td>${extra}</tr>`;
        const nums = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 20, 50, 100, 1000, state.number];
        const months = monthNames(st), days = weekdayNames(st, customs);
        const land = landsOf(model, L, node.id);
        const old = oldMonths(st, configFor(rootId, model)?.seed ?? rootId, { tropical: !!land?.tropical });
        const date = dateWords(st, customs, state.date);
        out.innerHTML = `<div class="hint">${esc(node.name)} as it stood in ${yr(year)}${sc ? `, written in the ${esc(sc.stage.name)}` : ''}. Its family names the days ${customs.weekdays === 'elements' ? 'for the sun, the moon and the five elements, as China and Japan do' : 'by number, as Hebrew and Portuguese do'}, and writes a date ${ORDER[customs.dateOrder]}.</div>
          <h4 class="ty-head">A date</h4>
          ${date ? `<p><b>${esc(date.spelling)}</b> /${esc(date.ipa)}/ ${sayButton(date.ipa, 'Hear it', st)} ${inScript(date)}<br><span class="hint">${state.date.day} ${ENGLISH_MONTHS[state.date.month - 1]} ${state.date.year}</span></p>` : '<div class="hint">A word for this date is missing.</div>'}
          <div class="ca-cols"><div><h4 class="ty-head">Numbers</h4><table class="views-table compact"><tr><th></th><th>Said</th><th></th><th>Written</th><th>Numerals</th></tr>
            ${nums.map((n) => row(String(n), numberWords(st, n), `<td>${numerals(n)}</td>`)).join('')}</table></div>
          <div><h4 class="ty-head">Months</h4><table class="views-table compact"><tr><th></th><th>Name</th><th></th><th>Written</th><th>Meaning</th></tr>
            ${months.map((m) => row(m.english, m.missing ? null : m, `<td class="hint">${esc(m.meaning)}</td>`)).join('')}</table>
          <h4 class="ty-head">Days of the week</h4><table class="views-table compact"><tr><th></th><th>Name</th><th></th><th>Written</th><th>Meaning</th></tr>
            ${days.map((d, i) => row(String(i + 1), d.missing ? null : d, `<td class="hint">${esc(d.meaning)}</td>`)).join('')}</table></div>
          <div><h4 class="ty-head">The older months: ${esc(old.kind.name)}</h4><div class="hint">Most peoples had a second set of month names beside the weather's. On Earth: ${esc(old.kind.earth)}.</div><table class="views-table compact"><tr><th></th><th>Name</th><th></th><th>Written</th><th>Meaning</th></tr>
            ${old.months.map((m) => row(m.english, m.missing ? null : m, `<td class="hint">${esc(m.meaning)}</td>`)).join('')}</table></div></div>`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
