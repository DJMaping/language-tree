/**
 * Artefacts (DJ, 31 Oct 2026): a country's banknote, coin, stamp, passport
 * and street sign, in its own language and script. Everything on them is the
 * language as it now is (worked out live, so a reroll changes them at once):
 * the country's name and its capital read as the language reads them
 * (js/engine/text/places.js), its currency as the wiki names it
 * (data/canon/currencies.json), the language's own words for bank, republic,
 * passport, road and the number on the note, set in its own word order (the
 * country after "bank" where the language puts a possessor after its noun),
 * written in the script it writes in 1765 with its own numerals (additive,
 * as the Greek and Roman ones: 1765 is a thousand, seven hundreds, six tens
 * and a five). Nothing is invented: what the canon does not name is left off.
 */

import { esc } from '../views.js';
import { projectFor, configFor } from '../lang-project.js';
import { loadScripts, scriptOf, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord, wordSvg } from '../engine/script/write.js';
import { readerJson, readerFrom, readName } from '../engine/text/places.js';
import { spellEntry } from '../engine/phonology/romanise.js';
import { translate } from '../engine/text/translate.js';
import { sayButton } from '../speech.js';

let SCRIPTS = null, CURRENCIES = null;
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });
const KINDS = { banknote: 'Banknote', coin: 'Coin', stamp: 'Stamp', passport: 'Passport', sign: 'Street sign' };
const VALUES = { banknote: [5, 10, 20, 50, 100, 500, 1000], coin: [1, 2, 5, 10, 20, 50], stamp: [1, 2, 5, 10, 20, 50] };

/** A number in a script's own numerals, largest first: thousands, hundreds, tens, a five, ones (additive, as Attic Greek and Roman counted). */
function numeralSigns(stage, n) {
    const by = new Map((stage.numerals || []).map((x) => [x.value, x]));
    if (!by.size) return [];
    const out = [];
    for (const v of [1000, 100, 10]) { if (!by.has(v)) continue; while (n >= v) { out.push(by.get(v)); n -= v; } }
    if (by.has(5) && n >= 5) { out.push(by.get(5)); n -= 5; }
    while (n > 0) { const one = by.get(Math.min(n, 4)) || by.get(1); out.push(one); n -= one.value; }
    return out;
}
function numeralSvg(stage, n, size, color) {
    const signs = numeralSigns(stage, n);
    if (!signs.length) return null;
    const k = size / 100;
    let x = 0;
    const parts = signs.map((s) => { const b = s.box || { x0: 0.2, x1: 0.8 }; const g = `<g transform="translate(${(x - b.x0 * size).toFixed(1)},0) scale(${k})"><path d="${s.path}"/></g>`; x += Math.max(0.08, b.x1 - b.x0) * size + size * 0.12; return g; });
    const w = Math.max(1, x - size * 0.12);
    return { svg: `<svg viewBox="0 0 ${w.toFixed(0)} ${size}" width="${w.toFixed(0)}" height="${size}" fill="${color}">${parts.join('')}</svg>`, w, h: size };
}
/** Some markup placed with its centre at (cx, cy), scaled down to fit a width. */
function place(svg, cx, cy, maxW, color = 'currentColor') {
    if (!svg) return '';
    const s = typeof svg === 'string' ? svg : svg.svg;
    const w = +(/width="([\d.]+)"/.exec(s)?.[1] ?? 100), h = +(/height="([\d.]+)"/.exec(s)?.[1] ?? 40);
    const k = Math.min(1, maxW / Math.max(1, w));
    const inner = s.slice(s.indexOf('>') + 1, s.lastIndexOf('</svg>'));
    const vb = /viewBox="([^"]+)"/.exec(s)?.[1] ?? `0 0 ${w} ${h}`;
    return `<svg x="${(cx - (w * k) / 2).toFixed(1)}" y="${(cy - (h * k) / 2).toFixed(1)}" width="${(w * k).toFixed(1)}" height="${(h * k).toFixed(1)}" viewBox="${vb}" fill="${color}" overflow="visible">${inner}</svg>`;
}
const text = (s, x, y, size, color, anchor = 'middle', extra = '') => `<text x="${x}" y="${y}" font-size="${size}" fill="${color}" text-anchor="${anchor}" font-family="Georgia, serif" ${extra}>${esc(s)}</text>`;

/** Lines that cross and recross, as the engravers' guilloche on notes and stamps. */
function guilloche(w, h, hue, n = 14) {
    const lines = [];
    for (let i = 0; i < n; i++) {
        const a = 6 + (i % 5) * 3, f = 2 + (i % 4), ph = (i * 0.7) % (2 * Math.PI);
        let d = '';
        for (let x = 0; x <= w; x += 6) d += `${x ? 'L' : 'M'}${x},${(h / 2 + Math.sin((x / w) * f * Math.PI * 2 + ph) * (h / 2 - a) * (0.45 + 0.04 * i)).toFixed(1)}`;
        lines.push(`<path d="${d}" fill="none" stroke="hsl(${hue} 45% ${42 + (i % 3) * 6}%)" stroke-width="0.7" opacity="0.55"/>`);
    }
    return lines.join('');
}
/** A rosette for a seal or a coin's face. */
function rosette(cx, cy, r, color) {
    let d = '';
    for (let i = 0; i < 24; i++) { const a = (i / 24) * Math.PI * 2; d += `<ellipse cx="${cx}" cy="${cy}" rx="${r}" ry="${r * 0.32}" transform="rotate(${(a * 180) / Math.PI} ${cx} ${cy})" fill="none" stroke="${color}" stroke-width="0.6" opacity="0.7"/>`; }
    return `${d}<circle cx="${cx}" cy="${cy}" r="${r * 0.28}" fill="none" stroke="${color}" stroke-width="1.2"/>`;
}

export async function render(el, ctx) {
    const { model, doc, presentYear, state } = ctx;
    if (!CURRENCIES) { try { CURRENCIES = (await (await fetch('data/canon/currencies.json', { cache: 'no-store' })).json()).countries || {}; } catch { CURRENCIES = {}; } }
    if (!SCRIPTS) { el.innerHTML = '<div class="hint">Loading the scripts…</div>'; SCRIPTS = await loadScripts(); }
    // the countries with an official language the app can derive
    const officialOf = new Map();
    for (const l of doc.languages) for (const a of l.areas || []) if (a.role === 'official' && !officialOf.has(a.state) && configFor(model.familyRootOf.get(l.id), model)) officialOf.set(a.state, l.id);
    const countries = [...officialOf.keys()].sort();
    state.country ??= countries.includes('Lycroa') ? 'Lycroa' : countries[0];
    state.kind ??= 'banknote';
    state.value ??= 100;
    const vals = VALUES[state.kind] || [];
    if (vals.length && !vals.includes(state.value)) state.value = vals[Math.min(3, vals.length - 1)];
    el.innerHTML = `<div class="views-controls">
        <label>Country <input id="ar-country" list="ar-countries" value="${esc(state.country)}" style="width:170px"></label>
        <datalist id="ar-countries">${countries.map((c) => `<option value="${esc(c)}">`).join('')}</datalist>
        <label>Artefact <select id="ar-kind">${Object.entries(KINDS).map(([k, v]) => `<option value="${k}"${k === state.kind ? ' selected' : ''}>${v}</option>`).join('')}</select></label>
        ${vals.length ? `<label>Value <select id="ar-value">${vals.map((v) => `<option${v === state.value ? ' selected' : ''}>${v}</option>`).join('')}</select></label>` : ''}
        <button class="btn" id="ar-save">Download SVG</button>
        <span class="hint">In the country's official language and the script it writes in ${presentYear}; worked out from the language as it now is, so a reroll changes it.</span>
      </div><div id="ar-out" class="ar-out"><div class="hint">Deriving…</div></div><div id="ar-notes" class="hint"></div>`;
    el.querySelector('#ar-country').addEventListener('change', (e) => { const c = countries.find((x) => x.toLowerCase() === e.target.value.trim().toLowerCase()); if (c) { state.country = c; render(el, ctx); } });
    el.querySelector('#ar-kind').addEventListener('change', (e) => { state.kind = e.target.value; render(el, ctx); });
    el.querySelector('#ar-value')?.addEventListener('change', (e) => { state.value = +e.target.value; render(el, ctx); });
    el.querySelector('#ar-save').addEventListener('click', () => {
        const svg = el.querySelector('#ar-out svg');
        if (!svg) return;
        const a = document.createElement('a');
        a.href = URL.createObjectURL(new Blob([svg.outerHTML], { type: 'image/svg+xml' }));
        a.download = `${state.country.replace(/\W+/g, '-')}-${state.kind}.svg`;
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 2000);
    });
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#ar-out'), notes = el.querySelector('#ar-notes');
    try {
        const langId = officialOf.get(state.country);
        const lang = model.byId.get(langId);
        const st = projectFor(model, langId, presentYear).stateOf(langId);
        const sc = scriptOf(SCRIPTS, langId, Math.min(presentYear, lang.died ?? presentYear), (x) => model.byId.get(x)?.parentId, st);
        const stage = sc?.stage;
        const reader = readerFrom(JSON.parse(JSON.stringify(readerJson(st))));
        const live = st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
        const wordOf = (...glosses) => { for (const g of glosses) { const e = live.find((x) => x.gloss === g && x.core) || live.find((x) => x.gloss === g); if (e) return e; } return null; };
        const wordFor = (g) => wordOf(g)?.form ?? null;
        // a piece of text: its sounds, its spelling and its writing in the script
        const piece = (form, gloss = null) => ({ ipa: form.map((p) => p.ipa).join(''), spelling: st.romanisation.spell(form), form, gloss });
        // a name of several words keeps them apart, in the script and in the Latin line
        const named = (name) => { const r = readName(name, reader, wordFor); return { ipa: r.parts.map((p) => p.form.map((x) => x.ipa).join('')).join(' '), spelling: r.parts.map((p) => st.romanisation.spell(p.form)).join(' '), form: r.parts.flatMap((p) => p.form), parts: r.parts }; };
        const entryPiece = (e) => (e ? { ipa: e.ipa, spelling: spellEntry(st, e), form: e.form, gloss: e.gloss } : null);
        const scriptOfPieces = (pieces, size) => {
            if (!stage) return null;
            const words = pieces.filter(Boolean).flatMap((p) => (p.parts ? p.parts.map((x) => writeWord(stage, x.form, x.translated ?? null, st.phonotactics, { capital: !!stage.bicameral })) : [writeWord(stage, p.form, p.gloss, st.phonotactics, { capital: !!stage.bicameral })])).filter((w) => w.length);
            return words.length ? wordSvg(stage, words, size) : null;
        };
        // "Bank of Lycroa": the possessor before or after its noun, as the language puts it (WALS 86A)
        const possessed = (head, owner) => (st.syntax?.genitive === 'GenN' ? [owner, head] : [head, owner]);
        const country = named(state.country);
        const cur = CURRENCIES[state.country];
        const currency = cur?.currency ? named(cur.currency) : null;
        const capital = cur?.capital ? named(cur.capital) : null;
        const bank = entryPiece(wordOf('bank (money)'));
        const republic = entryPiece(wordOf('republic', 'country', 'land'));
        const passport = entryPiece(wordOf('passport'));
        const road = entryPiece(wordOf('street', 'road'));
        // the value in the language's own number words (the translator reads English number words, not digits)
        const NUMBER = { 1: 'one coin', 2: 'two coins', 5: 'five coins', 10: 'ten coins', 20: 'twenty coins', 50: 'fifty coins', 100: 'a hundred coins', 500: 'five hundred coins', 1000: 'a thousand coins' };
        const valueWords = (() => { try { const t = translate(st, NUMBER[state.value] ?? 'coins'); return t.sentences[0]?.spelling?.replace(/[.!?]$/, '') ?? ''; } catch { return ''; } })();
        const roman = (pieces) => pieces.filter(Boolean).map((p) => p.spelling).join(' ');
        const hue = { 5: 200, 10: 120, 20: 30, 50: 280, 100: 0, 500: 160, 1000: 45, 1: 30, 2: 200 }[state.value] ?? 210;
        const ink = `hsl(${hue} 55% 22%)`;
        let svg = '';
        if (state.kind === 'banknote') {
            const W = 640, H = 300;
            const title = possessed(bank, country);
            svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}">
              <rect width="${W}" height="${H}" rx="10" fill="hsl(${hue} 40% 88%)"/>${guilloche(W, H, hue)}
              <rect x="12" y="12" width="${W - 24}" height="${H - 24}" rx="6" fill="none" stroke="${ink}" stroke-width="3"/>
              <rect x="20" y="20" width="${W - 40}" height="${H - 40}" rx="4" fill="none" stroke="${ink}" stroke-width="1"/>
              ${rosette(470, 150, 70, ink)}
              ${place(scriptOfPieces(title, 34), 250, 70, 380, ink)}
              ${stage ? place(numeralSvg(stage, state.value, 56, ink), 90, 230, 140, ink) + place(numeralSvg(stage, state.value, 40, ink), 575, 62, 100, ink) : ''}
              ${currency ? place(scriptOfPieces([currency], 30), 250, 150, 320, ink) : ''}
              ${text(roman(title), 250, 112, 13, ink)}${currency ? text(currency.spelling, 250, 185, 13, ink) : ''}
              ${text(`${state.value}${cur?.code ? ` ${cur.code}` : ''}`, 575, 255, 22, ink, 'middle', 'font-weight="bold"')}
              ${text(valueWords, 250, 225, 15, ink, 'middle', 'font-style="italic"')}</svg>`;
        } else if (state.kind === 'coin') {
            const W = 320, metal = state.value >= 10 ? 'hsl(45 55% 62%)' : 'hsl(30 45% 55%)', dark = 'hsl(35 40% 25%)';
            svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${W}" width="${W}" height="${W}">
              <circle cx="160" cy="160" r="152" fill="${metal}" stroke="${dark}" stroke-width="4"/><circle cx="160" cy="160" r="132" fill="none" stroke="${dark}" stroke-width="1.5" stroke-dasharray="2 3"/>
              <circle cx="160" cy="160" r="62" fill="none" stroke="${dark}" stroke-width="1" stroke-dasharray="1 4"/>
              ${place(scriptOfPieces([country], 26), 160, 62, 210, dark)}
              ${stage ? place(numeralSvg(stage, state.value, 70, dark), 160, 160, 110, dark) : text(String(state.value), 160, 172, 40, dark)}
              ${currency ? place(scriptOfPieces([currency], 22), 160, 252, 200, dark) : ''}
              ${text(country.spelling, 160, 100, 12, dark)}</svg>`;
        } else if (state.kind === 'stamp') {
            const W = 240, H = 300, sky = `hsl(${hue} 50% 78%)`;
            let perf = '';
            for (let x = 8; x < W; x += 16) perf += `<circle cx="${x}" cy="0" r="5" fill="var(--bg, #fff)"/><circle cx="${x}" cy="${H}" r="5" fill="var(--bg, #fff)"/>`;
            for (let y = 8; y < H; y += 16) perf += `<circle cx="0" cy="${y}" r="5" fill="var(--bg, #fff)"/><circle cx="${W}" cy="${y}" r="5" fill="var(--bg, #fff)"/>`;
            svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}">
              <rect width="${W}" height="${H}" fill="#f6f1e4"/><rect x="18" y="18" width="${W - 36}" height="${H - 36}" fill="${sky}"/>
              <path d="M18 ${H - 90} L70 ${H - 160} L110 ${H - 120} L150 ${H - 175} L${W - 18} ${H - 100} L${W - 18} ${H - 18} L18 ${H - 18} Z" fill="hsl(${hue} 35% 38%)"/>
              <circle cx="${W - 60}" cy="70" r="22" fill="hsl(45 90% 70%)"/>
              ${place(scriptOfPieces([country], 26), W / 2, 44, W - 50, ink)}
              ${stage ? place(numeralSvg(stage, state.value, 34, '#fff'), 52, H - 44, 70, '#fff') : ''}
              ${text(country.spelling, W / 2, H - 28, 12, '#fff')}${perf}</svg>`;
        } else if (state.kind === 'passport') {
            const W = 300, H = 420, cover = `hsl(${(hue + 340) % 360} 45% 22%)`, gold = 'hsl(45 70% 62%)';
            const title = possessed(republic, country);
            svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}">
              <rect width="${W}" height="${H}" rx="12" fill="${cover}"/>
              ${place(scriptOfPieces(title, 26), W / 2, 70, W - 50, gold)}
              ${text(roman(title), W / 2, 108, 12, gold)}
              ${rosette(W / 2, 210, 62, gold)}
              ${passport ? place(scriptOfPieces([passport], 30), W / 2, 330, W - 70, gold) : ''}
              ${passport ? text(passport.spelling, W / 2, 368, 13, gold) : ''}</svg>`;
        } else {
            const W = 520, H = 150, plate = 'hsl(150 55% 26%)';
            const name = capital || country;
            const title = road ? possessed(road, name) : [name];
            svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}">
              <rect width="${W}" height="${H}" rx="14" fill="${plate}"/><rect x="8" y="8" width="${W - 16}" height="${H - 16}" rx="10" fill="none" stroke="#fff" stroke-width="3"/>
              ${place(scriptOfPieces(title, 40), W / 2, 62, W - 60, '#fff')}
              ${text(roman(title), W / 2, 122, 22, '#fff', 'middle', 'font-family="Segoe UI, sans-serif"')}</svg>`;
        }
        out.innerHTML = svg;
        const said = [country, currency, capital, bank, republic, passport, road].filter(Boolean);
        notes.innerHTML = `${esc(lang.name)}${stage ? `, written in the ${esc(stage.name)}` : ', which writes no script in 1765'}. ${said.map((p) => `<b>${esc(p.spelling)}</b> /${esc(p.ipa)}/ ${sayButton(p.ipa)}${p.gloss ? ` “${esc(p.gloss)}”` : ''}`).join(' · ')}${cur?.currency ? ` · the currency is the wiki's ${esc(cur.currency)}${cur.code ? ` (${esc(cur.code)})` : ''}` : ' · the wiki names no currency for it, so the note bears none'}`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">Could not make it: ${esc(err.message)}</div>`;
        console.error(err);
    }
}
