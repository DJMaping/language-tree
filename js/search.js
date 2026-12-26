// Ctrl+K: find anything. Languages, countries, towns and views by name, in one
// box. A language is shown on the chart; a country or town opens its country
// page; a view opens. Stateless beyond its open flag and active row.

import { TABS, openViews, closeViews } from './views.js';

const esc = s => String(s)
    .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;').replace(/'/g, '&#39;');

const MAX_ROWS = 40;
// countries and towns, fetched the first time the box opens
let places = [];

let host, input, results;
let app = null;         // { getModel, focusLanguage }
let rows = [];          // [{ kind, name, hint, color?, run }]
let active = 0;

export function initSearch(appApi) {
    app = appApi;
    host = document.getElementById('search');
    input = host.querySelector('#search-input');
    results = host.querySelector('#search-results');

    input.addEventListener('input', refresh);
    input.addEventListener('keydown', onKey);
    results.addEventListener('click', (e) => {
        const row = e.target.closest('[data-row]');
        if (row) pick(rows[+row.getAttribute('data-row')]);
    });
    // Click outside the box closes.
    host.addEventListener('pointerdown', (e) => { if (e.target === host) close(); });
}

export function isSearchOpen() { return host && !host.hidden; }

export function openSearch() {
    if (!host) return;
    host.hidden = false;
    input.value = '';
    refresh();
    input.focus();
    loadPlaces();
}

async function loadPlaces() {
    if (places.length) return;
    try {
        const get = async (url) => { const r = await fetch(url); if (!r.ok) throw new Error(`${url}: ${r.status}`); return r.json(); };
        const [atlas, towns] = await Promise.all([get('data/canon/people-atlas-languages.json'), get('data/canon/cities.json')]);
        const countries = Object.keys(atlas.states);
        const spelt = new Map(countries.map((c) => [c.toLowerCase(), c]));
        const open = (country) => () => openViews('country', { country });
        places = [
            ...countries.map((c) => ({ kind: 'Country', name: c, hint: atlas.states[c].c, run: open(c) })),
            ...towns.cities.map((t) => ({ kind: 'Town', name: t.name, hint: t.nation, run: open(spelt.get(t.nation.toLowerCase()) ?? t.nation) })),
        ];
        if (!host.hidden) refresh();
    } catch (err) {
        console.warn('search: countries and towns are not listed', err);
    }
}

export function closeSearch() { close(); }

function close() {
    if (!host) return;
    host.hidden = true;
    rows = [];
}

/** A hyphen reads as a space, so "proto arten" finds Proto-Arten. */
const plain = (s) => s.toLowerCase().replace(/-/g, ' ');

/** How well a name matches: lower is better, null for not at all. */
function score(name, q) {
    const n = plain(name);
    if (n === q) return 0;
    if (n.startsWith(q)) return 1;
    const i = n.indexOf(q);
    if (i < 0) return null;
    return n[i - 1] === ' ' ? 2 : 3; // a later word, then anywhere
}

const ORDER = ['Language', 'Country', 'View', 'Town'];

function refresh() {
    const model = app.getModel();
    const q = plain(input.value.trim());
    const found = [];
    const add = (row, s) => { if (s != null) found.push({ ...row, s }); };
    for (const l of model.languages) {
        add({
            kind: 'Language', name: l.name, color: model.colorOf.get(l.id),
            hint: l.died != null ? `${l.born} – ${l.died}` : `${l.born} – now`,
            run: () => { closeViews(); app.focusLanguage(l.id); },
        }, q ? score(l.name, q) ?? score(l.id, q) : 0);
    }
    // with nothing typed it is the language list it always was
    if (q) {
        for (const p of places) add(p, score(p.name, q));
        for (const t of TABS) add({ kind: 'View', name: t.label, hint: t.group, run: () => openViews(t.id) }, score(t.label, q));
    }
    found.sort((a, b) => a.s - b.s || ORDER.indexOf(a.kind) - ORDER.indexOf(b.kind) || a.name.localeCompare(b.name));
    rows = found.slice(0, MAX_ROWS);
    active = 0;
    render();
}

function render() {
    if (!rows.length) {
        results.innerHTML = `<div class="search-empty">Nothing by that name.</div>`;
        return;
    }
    results.innerHTML = rows.map((r, i) => `<div class="search-row${i === active ? ' active' : ''}" data-row="${i}">` +
        `<span class="color-dot" style="background:${r.color ?? 'transparent'}"></span>` +
        `<span class="search-name">${esc(r.name)}</span>` +
        `<span class="hint">${esc(r.hint ?? '')}</span>` +
        `<span class="search-kind">${r.kind === 'Language' ? '' : r.kind}</span></div>`).join('');
}

function move(delta) {
    if (!rows.length) return;
    active = (active + delta + rows.length) % rows.length;
    render();
    results.querySelector('.search-row.active')?.scrollIntoView({ block: 'nearest' });
}

function onKey(e) {
    if (e.key === 'ArrowDown') { e.preventDefault(); move(1); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); move(-1); }
    else if (e.key === 'Enter') { e.preventDefault(); if (rows[active]) pick(rows[active]); }
    else if (e.key === 'Escape') { e.preventDefault(); close(); }
}

function pick(row) {
    close();
    row.run();
}
