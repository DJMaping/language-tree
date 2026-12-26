/**
 * Place names: DJ's canon cities in their countries' own languages and
 * scripts (data/gazetteer.json, built by scripts/build-gazetteer.js; the
 * reading in js/engine/text/places.js).
 *
 * Every country, its official languages and the script each writes in 1765;
 * each city as its speakers say it and write it, the letters of the name the
 * language never writes (where the name is foreign to it), and the language
 * the name looks most like, which says where a foreign name seems to come
 * from. Any typed name can be read in any of the languages too.
 */

import { esc, openViews } from '../views.js';
import { loadScripts, scriptOf, wordSvg, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord } from '../engine/script/write.js';
import { parseWord } from '../engine/features.js';
import { readerFrom, readName, pairBits, STATE_ALIAS } from '../engine/text/places.js';
import { sayButton } from '../speech.js';

let GAZ = null;       // data/gazetteer.json, once loaded
let SCRIPTS = null;   // data/scripts.json, once loaded
let STALE = null;     // has the chart changed since the gazetteer was built?
const readers = new Map();
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });
window.addEventListener('andah:builds-changed', () => { GAZ = null; readers.clear(); });

const readerOf = (id) => { if (!readers.has(id)) readers.set(id, readerFrom(GAZ.languages[id].reader)); return readers.get(id); };
/** A read name as a word of its language, by the share of the language's own words less like its words (places.js typicality). */
const asWord = (t) => (t == null ? '' : t >= 0.25 ? 'ordinary' : t >= 0.05 ? 'unusual' : 'stranger than almost all its words');
const popLabel = (p) => (p >= 1 ? `${p.toFixed(p >= 10 ? 0 : 1)} m` : `${Math.round(p * 1000)} k`);

async function staleness() {
    if (!GAZ?.docHash || !crypto?.subtle) return null;
    try {
        const text = await (await fetch('data/languages.json', { cache: 'no-store' })).text();
        const buf = await crypto.subtle.digest('SHA-1', new TextEncoder().encode(text.replace(/\r/g, '')));
        return [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, '0')).join('').slice(0, 12) !== GAZ.docHash;
    } catch { return null; }
}

/** data/gazetteer.json, read once; null when it has not been built. */
export async function loadGazetteer() {
    if (!GAZ) {
        const res = await fetch('data/gazetteer.json', { cache: 'no-store' });
        if (!res.ok) return null;
        GAZ = await res.json();
        STALE = await staleness();
    }
    return GAZ;
}

/**
 * A name drawn in the script its language writes in the year, its words set
 * apart by the script's own space; and the script's name.
 */
function writer(model, year) {
    const parentOf = (x) => model.byId.get(x)?.parentId;
    const scripts = new Map();
    const scriptFor = (id) => {
        if (!SCRIPTS) return null;
        if (!scripts.has(id)) { try { scripts.set(id, scriptOf(SCRIPTS, id, year, parentOf)); } catch { scripts.set(id, null); } }
        return scripts.get(id);
    };
    const written = (id, ipa, glosses = null, size = 20) => {
        const s = scriptFor(id);
        if (!s || !ipa) return '';
        const pt = GAZ.languages[id].reader.pt;
        try {
            const words = ipa.split(' ').map((w, i) => (w ? writeWord(s.stage, parseWord(w), glosses?.[i] ?? null, pt, { capital: i === 0 && !!s.stage.bicameral }) : [])).filter((w) => w.length);
            if (!words.length) return '';
            const vertical = s.stage.direction === 'ttb';
            return `<span style="display:inline-block;color:var(--text);${vertical ? 'max-height:120px;overflow:hidden' : 'max-width:260px;overflow:hidden'}">${wordSvg(s.stage, words, vertical ? size * 0.8 : size)}</span>`;
        } catch { return ''; }
    };
    const scriptName = (id) => { const s = scriptFor(id); return s ? s.stage.name.replace(/ script( in print)?$/, '') : null; };
    return { scriptFor, written, scriptName };
}

const byPlace = (a, b) => (b.capital ? 1 : 0) - (a.capital ? 1 : 0) || (b.pop ?? 0) - (a.pop ?? 0) || a.name.localeCompare(b.name);

/**
 * A country's chief cities in its language and script, for the Language
 * map's country panel, with the way to all its place names. `country` is the
 * map's name for it (the atlas's).
 */
export async function countryCities(el, country, { model, presentYear }, limit = 6) {
    if (!await loadGazetteer()) { el.innerHTML = '<div class="hint">No gazetteer yet: npm run gazetteer.</div>'; return; }
    if (!SCRIPTS) SCRIPTS = await loadScripts();
    const sheet = GAZ.states[country] ? country : Object.keys(STATE_ALIAS).find((k) => STATE_ALIAS[k] === country);
    const s = sheet && GAZ.states[sheet];
    if (!s || !s.cities.length || !el.isConnected) return;
    const L = s.official[0] ?? Object.keys(s.cities[0].read)[0];
    const w = writer(model, presentYear ?? 1765);
    const top = [...s.cities].sort(byPlace).slice(0, limit);
    el.innerHTML = `<h4>Cities <span class="hint">in ${esc(GAZ.languages[L]?.name ?? L)}${w.scriptName(L) ? `, ${esc(w.scriptName(L))} script` : ''}</span></h4>
      <table class="views-table compact">${top.map((c) => `<tr><td><b>${esc(c.name)}</b>${c.capital ? ' <span class="hint" title="capital">★</span>' : ''}</td><td>${w.written(L, c.read[L]?.ipa, c.read[L]?.glosses, 18)}</td><td class="ipa">/${esc(c.read[L]?.ipa ?? '')}/</td></tr>`).join('')}</table>
      <button class="linklike" data-places>All ${s.cities.length} place names</button>`;
    el.querySelector('[data-places]').addEventListener('click', () => openViews('places', { country: sheet, find: '' }));
}

/**
 * The chief cities read in one language, across every country it is read
 * in, for the profile sheet (views/profile.js).
 */
export async function languagePlaces(el, langId, { model, presentYear }, limit = 10) {
    if (!await loadGazetteer()) { el.innerHTML = '<div class="hint">No gazetteer yet: npm run gazetteer.</div>'; return; }
    if (!SCRIPTS) SCRIPTS = await loadScripts();
    const all = [];
    for (const [country, s] of Object.entries(GAZ.states)) for (const c of s.cities) if (c.read[langId]) all.push({ country, c });
    if (!el.isConnected) return;
    if (!all.length) { el.innerHTML = '<div class="hint">No canon city is read in this language: it is official in no country of the city sheets.</div>'; return; }
    const w = writer(model, presentYear ?? 1765);
    const top = all.sort((a, b) => byPlace(a.c, b.c)).slice(0, limit);
    const countries = [...new Set(all.map((x) => x.country))];
    el.innerHTML = `<table class="views-table compact">${top.map(({ country, c }) => `<tr><td><b>${esc(c.name)}</b>${c.capital ? ' ★' : ''}</td><td>${w.written(langId, c.read[langId].ipa, c.read[langId].glosses, 18)}</td><td class="ipa">/${esc(c.read[langId].ipa)}/</td><td class="hint">${esc(country)}</td></tr>`).join('')}</table>
      <div class="hint">${all.length} canon cities in ${countries.length === 1 ? esc(countries[0]) : `${countries.length} countries`} are read in it. <button class="linklike" data-places>All of them</button></div>`;
    el.querySelector('[data-places]').addEventListener('click', () => openViews('places', { country: countries[0], readIn: langId, find: '' }));
}

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!GAZ) {
        el.innerHTML = '<div class="hint">Reading the gazetteer…</div>';
        if (!await loadGazetteer()) { el.innerHTML = '<div class="views-empty">data/gazetteer.json is missing: run npm run gazetteer.</div>'; return; }
    }
    if (!SCRIPTS) loadScripts().then((d) => { if (d && !SCRIPTS) { SCRIPTS = d; if (el.isConnected) render(el, ctx); } });
    const nameOf = (id) => GAZ.languages[id]?.name ?? model.byId.get(id)?.name ?? id;
    const famOf = (id) => GAZ.languages[id]?.family ?? '';
    const countries = Object.keys(GAZ.states);
    state.find ??= '';
    state.typedLang ??= GAZ.states[state.country]?.official?.[0] ?? Object.keys(GAZ.languages)[0];
    state.typed ??= '';
    const { scriptFor, written, scriptName } = writer(model, presentYear ?? 1765);

    const country = GAZ.states[state.country] ? state.country : null;
    el.innerHTML = `<div class="hint">DJ's canon cities as their countries' languages say and write them: read by each language's own spelling, a letter it never writes heard as its nearest sound; and the language each name looks most like, from the letters of every living language's words.${STALE ? ' <b class="warn">The chart has changed since the gazetteer was built: run npm run gazetteer.</b>' : ''}</div>
      <div class="views-controls">
        <label>Country <input id="pl-country" list="pl-countries" value="${esc(country ?? '')}" placeholder="all countries" style="width:170px"></label>
        <datalist id="pl-countries">${countries.map((c) => `<option value="${esc(c)}">${esc(GAZ.states[c].continent)}</option>`).join('')}</datalist>
        ${country ? '<button class="btn" id="pl-all">All countries</button>' : ''}
        <label>Find a city <input id="pl-find" value="${esc(state.find)}" placeholder="any canon city" style="width:150px"></label>
        <button class="btn" id="pl-csv" title="every city in every language it is read in (the country's shown, or all)">Download CSV</button>
      </div>
      <div id="pl-out"></div>
      <h4 class="ty-head">Read any name</h4>
      <div class="views-controls">
        <label>Name <input id="pl-typed" value="${esc(state.typed)}" placeholder="a name, as spelled" style="width:170px"></label>
        <label>in <select id="pl-typed-lang">${Object.keys(GAZ.languages).sort((a, b) => nameOf(a).localeCompare(nameOf(b))).map((id) => `<option value="${esc(id)}"${id === state.typedLang ? ' selected' : ''}>${esc(nameOf(id))}</option>`).join('')}</select></label>
      </div>
      <div id="pl-typed-out" class="hint"></div>`;

    const out = el.querySelector('#pl-out');
    const again = () => render(el, ctx);
    el.querySelector('#pl-country').addEventListener('change', (e) => { const v = countries.find((c) => c.toLowerCase() === e.target.value.trim().toLowerCase()); state.country = v ?? null; state.find = ''; again(); });
    el.querySelector('#pl-all')?.addEventListener('click', () => { state.country = null; again(); });
    el.querySelector('#pl-find').addEventListener('change', (e) => { state.find = e.target.value; again(); });
    // the gazetteer as a table to take elsewhere (the wiki's city lists): the country shown, or every one
    el.querySelector('#pl-csv').addEventListener('click', () => {
        const q = (v) => `"${String(v ?? '').replace(/"/g, '""')}"`;
        const lines = ['country,continent,city,population (millions),capital,language,said (IPA),letters the language never writes,as a word of it,looks most like'];
        for (const c of country ? [country] : countries) {
            const s = GAZ.states[c];
            for (const city of s.cities) for (const [id, r] of Object.entries(city.read)) {
                lines.push([c, s.continent, city.name, city.pop ?? '', city.capital ? 'yes' : '', nameOf(id), r.ipa, (r.foreign || []).join(' '), asWord(r.typical), city.best.map(([b]) => nameOf(b)).join('; ')].map(q).join(','));
            }
        }
        const a = document.createElement('a');
        a.href = URL.createObjectURL(new Blob([`﻿${lines.join('\n')}`], { type: 'text/csv;charset=utf-8' }));
        a.download = `${country ? country.replace(/[^\p{L}\p{N}]+/gu, '-') : 'andah'}-place-names.csv`;
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 2000);
    });

    // a name typed by hand, read live in the chosen language
    const typedOut = el.querySelector('#pl-typed-out');
    const readTyped = () => {
        const text = state.typed.trim();
        if (!text) { typedOut.textContent = 'Type a name to hear how a language says it and see it in the language\'s script.'; return; }
        try {
            const r = readName(text, readerOf(state.typedLang));
            // which living languages the name looks most like, by their letter pairs (the gazetteer's `pairs`)
            const like = GAZ.pairs ? Object.entries(GAZ.pairs).map(([id, m]) => [id, m, pairBits(m, text)]).filter(([, , x]) => x != null).sort((a, b) => a[2] - b[2]).slice(0, 3) : [];
            typedOut.innerHTML = `${written(state.typedLang, r.ipa, null, 28)} <span class="ipa">/${esc(r.ipa)}/</span> ${sayButton(r.ipa)} in ${esc(nameOf(state.typedLang))}${scriptName(state.typedLang) ? `, written in the ${esc(scriptName(state.typedLang))} script` : ', which writes no script in 1765'}${r.foreign.length ? ` · letters it never writes: ${esc(r.foreign.join(', '))}` : ' · every letter is one the language writes'}${like.length ? `<br>It looks most like ${like.map(([, m, x]) => `<span title="${esc(m.family)}, ${x.toFixed(2)} bits a letter">${esc(m.name)}</span> <span class="hint">(${esc(m.family)})</span>`).join(', ')}.` : ''}`;
        } catch (err) { typedOut.textContent = err.message; }
    };
    el.querySelector('#pl-typed').addEventListener('input', (e) => { state.typed = e.target.value; readTyped(); });
    el.querySelector('#pl-typed-lang').addEventListener('change', (e) => { state.typedLang = e.target.value; readTyped(); });
    readTyped();

    // one city's row: the name, in the script, as said, its foreign letters, what it looks like
    const row = (c, langId, withCountry = null) => {
        const r = c.read[langId];
        const best = c.best[0];
        const own = best && famOf(best[0]) === famOf(langId);
        const like = c.best.map(([id, b]) => `<span${famOf(id) === famOf(langId) ? '' : ' class="warn"'} title="${esc(famOf(id))}, ${b} bits a letter">${esc(nameOf(id))}</span>`).join(', ');
        return `<tr><td><b>${esc(c.name)}</b>${c.capital ? ' <span class="hint" title="capital">★</span>' : ''}${c.pop ? ` <small class="hint">${popLabel(c.pop)}</small>` : ''}${withCountry ? `<br><small class="hint">${esc(withCountry)}</small>` : ''}</td>
          <td>${r ? written(langId, r.ipa, r.glosses) : ''}</td>
          <td class="ipa">${r ? `/${esc(r.ipa)}/ ${sayButton(r.ipa)}` : ''}${withCountry ? `<br><small class="hint">${esc(nameOf(langId))}</small>` : ''}</td>
          <td class="hint">${r?.foreign ? esc(r.foreign.join(', ')) : ''}${r?.breaks ? `${r.foreign ? '; ' : ''}${r.breaks} syllable${r.breaks > 1 ? 's' : ''} it does not allow` : ''}${r?.glosses ? `${r.foreign || r.breaks ? '; ' : ''}${r.glosses.filter(Boolean).map((g) => `"${esc(g)}" in its own word`).join(', ')}` : ''}</td>
          <td title="${r?.typical != null ? `${Math.round(r.typical * 100)}% of ${esc(nameOf(langId))}'s own words are stranger` : ''}"${r?.typical != null && r.typical < 0.05 ? ' class="warn"' : ''}>${r ? asWord(r.typical) : ''}</td>
          <td>${like}${own ? '' : ' <span class="hint">· not its own family</span>'}</td>
          <td class="hint" title="${r ? `${r.bits} bits a letter in ${esc(nameOf(langId))}` : ''}">${r ? `${r.rank} of ${GAZ.candidates}` : ''}</td></tr>`;
    };
    const head = '<tr><th>City</th><th>Written</th><th>Said</th><th>Letters the language never writes</th><th title="once read, how ordinary a word of the language its sounds would be, however it is spelled">As a word of it</th><th>Looks most like</th><th title="where the reading language comes among every living language, by how like its words the name looks">Its language\'s rank</th></tr>';

    if (state.find.trim()) {
        const q = state.find.trim().toLowerCase();
        const hits = [];
        for (const [st, s] of Object.entries(GAZ.states)) for (const c of s.cities) if (c.name.toLowerCase().includes(q)) hits.push([st, s, c]);
        out.innerHTML = `<div class="hint">${hits.length} cit${hits.length === 1 ? 'y' : 'ies'} match.</div>
          <table class="views-table">${head}${hits.slice(0, 200).map(([st, s, c]) => row(c, Object.keys(c.read)[0], st)).join('')}</table>`;
        return;
    }

    if (!country) {
        // every country: its language, its script, and how many of its names look like its own family
        const fam = Object.entries(GAZ.families).map(([f, v]) => `${esc(f)} ${Math.round(v.alike * 100)}%`).join(' · ');
        const rows = countries.map((c) => {
            const s = GAZ.states[c];
            const lang = s.official[0] ?? Object.keys(s.cities[0]?.read ?? {})[0];
            const own = s.cities.filter((x) => x.best[0] && famOf(x.best[0][0]) === famOf(lang)).length;
            const native = s.cities.filter((x) => !x.read[lang]?.foreign).length;
            const ordinary = s.cities.filter((x) => x.read[lang]?.typical >= 0.25).length;
            return `<tr><td><button class="linklike" data-country="${esc(c)}">${esc(c)}</button></td><td class="hint">${esc(s.continent)}</td>
              <td>${s.official.map((id) => esc(nameOf(id))).join(', ') || `<span class="hint">none the engine has: read as ${esc(nameOf(lang))}</span>`}</td>
              <td class="hint">${esc(scriptName(lang) ?? (SCRIPTS ? 'unwritten' : ''))}</td><td>${s.cities.length}</td>
              <td>${s.cities.length ? Math.round((100 * own) / s.cities.length) : 0}%</td><td>${s.cities.length ? Math.round((100 * native) / s.cities.length) : 0}%</td><td>${s.cities.length ? Math.round((100 * ordinary) / s.cities.length) : 0}%</td></tr>`;
        });
        /**
         * Where the names and the languages part: per language, the letters
         * its countries' names need that it never writes. A letter that
         * recurs is a sound the canon names have and the language lost or
         * never had.
         */
        const byLang = new Map();
        for (const s of Object.values(GAZ.states)) {
            const L = s.official[0];
            if (!L) continue;
            const e = byLang.get(L) || { names: 0, foreign: 0, letters: new Map() };
            for (const c of s.cities) {
                const r = c.read[L];
                if (!r) continue;
                e.names += 1;
                if (r.foreign?.length) e.foreign += 1;
                for (const l of new Set(r.foreign || [])) e.letters.set(l, (e.letters.get(l) || 0) + 1);
            }
            byLang.set(L, e);
        }
        const gaps = [...byLang].filter(([, e]) => e.names >= 8).sort((a, b) => b[1].names - a[1].names).map(([L, e]) => {
            const top = [...e.letters].sort((a, b) => b[1] - a[1]).slice(0, 5);
            return `<tr><td><button class="linklike" data-focus-lang="${esc(L)}">${esc(nameOf(L))}</button></td><td class="hint">${esc(famOf(L))}</td><td>${e.names}</td><td>${Math.round((100 * e.foreign) / e.names)}%</td>
              <td>${top.map(([l, n]) => `<b>${esc(l)}</b> <span class="hint">${n}</span>`).join(' · ')}</td></tr>`;
        });
        out.innerHTML = `<div class="hint">Names that look most like a language of their own country's family: ${fam}.</div>
          <h4 class="ty-head">Where the names and the languages part <span class="hint">letters a language's countries' names need that the language never writes, in how many names</span></h4>
          <table class="views-table compact"><tr><th>Language</th><th>Family</th><th>Names</th><th>With such a letter</th><th>The letters</th></tr>${gaps.join('')}</table>
          <h4 class="ty-head">Every country</h4>
          <table class="views-table"><tr><th>Country</th><th>Continent</th><th>Official languages</th><th>Script (1765)</th><th>Cities</th><th>Look like its family</th><th>Every letter its own</th><th title="once read, an ordinary word of the language by its sounds">Ordinary as its words</th></tr>${rows.join('')}</table>`;
        out.querySelectorAll('[data-country]').forEach((b) => b.addEventListener('click', () => { state.country = b.dataset.country; state.find = ''; again(); }));
        return;
    }

    const s = GAZ.states[country];
    const langs = s.official.length ? s.official : Object.keys(s.cities[0]?.read ?? {});
    state.readIn = langs.includes(state.readIn) ? state.readIn : langs[0];
    const L = state.readIn;
    const cities = [...s.cities].sort(byPlace);
    const sc = scriptFor(L);
    const own = s.cities.filter((x) => x.best[0] && famOf(x.best[0][0]) === famOf(L)).length;
    out.innerHTML = `<div class="views-controls">
        <b>${esc(country)}</b> <span class="hint">${esc(s.continent)} · ${s.cities.length} cities</span>
        ${langs.length > 1 ? `<label>Read in <select id="pl-readin">${langs.map((id) => `<option value="${esc(id)}"${id === L ? ' selected' : ''}>${esc(nameOf(id))}</option>`).join('')}</select></label>` : `<span>Read in <button class="linklike" data-focus-lang="${esc(L)}">${esc(nameOf(L))}</button>${s.guessed ? ' <span class="hint">(neither the chart nor the atlas names an official language the engine has: the one its names look most like)</span>' : ''}</span>`}
        <span class="hint">${sc ? `written in the ${esc(scriptName(L))} script${sc.reason && sc.reason !== 'own' ? `, ${esc({ rule: 'its rulers\'', colony: 'its colonisers\'', religion: 'its faith\'s', state: 'a fellow official language\'s', family: 'its mother\'s', neighbour: 'a neighbour\'s' }[sc.reason] ?? sc.reason)}` : ''}${sc.since != null ? ` since ${sc.since < 0 ? `${-sc.since} BFA` : `${sc.since} AFA`}` : ''}` : SCRIPTS ? 'unwritten in 1765' : 'loading the scripts…'}</span>
        <span class="hint">${Math.round((100 * own) / Math.max(1, s.cities.length))}% of the names look most like a ${esc(famOf(L))} language</span>
      </div>
      <table class="views-table">${head}${cities.map((c) => row(c, L)).join('')}</table>`;
    out.querySelector('#pl-readin')?.addEventListener('change', (e) => { state.readIn = e.target.value; again(); });
}
