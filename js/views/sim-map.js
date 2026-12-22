/**
 * The history simulation's maps, made to be looked into (improvements list,
 * item 8): zoom and pan, the names of countries, languages and towns as they
 * stood that century, and a click that says who lives at a place, what they
 * speak, who rules them, and what was spoken there century by century.
 *
 * A view writes `mapHtml(src, alt)` where its picture goes and calls
 * `mountMap(el, ctx, { year, key })` once the page is in place. What is said
 * of a place comes from the maps Through time draws (data/sim/timeline/ for
 * the people, data/cache/years/ for their rulers), so every map tells one
 * history. Changes no language.
 */

import { esc } from '../views.js';
import { makeZoomable } from './zoom.js';

const SIM = 'data/sim/timeline/', RULERS = 'data/cache/years/';
const W = 2000, H = 1000;   // names are placed on the timeline's own grid
const CELLS = 1000;         // the simulation's cells across; towns are given in them
const KM = 40;              // a cell, roughly
const FIRST = -3000;        // the maps built on this start here

const yearLabel = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);

let facts = null;
/** The maps' own tables, read once: languages by code, countries by colour, towns with their names. */
function loadFacts() {
    const get = (u) => fetch(u, { cache: 'no-store' }).then((r) => { if (!r.ok) throw new Error(`${u} is missing`); return r.json(); });
    facts ??= Promise.all([get(`${SIM}frames.json`), get(`${RULERS}frames.json`), get(`${RULERS}civ_of.json`), get('data/sim/city-names.json')])
        .then(([sim, rule, civOf, towns]) => ({ sim, rule, civOf, towns: towns.cities }))
        .catch((e) => { facts = null; throw e; });
    return facts;
}

const pictures = new Map();
function picture(src) {
    if (!pictures.has(src)) pictures.set(src, new Promise((res, rej) => {
        const im = new Image();
        im.onload = () => res(im);
        im.onerror = () => { pictures.delete(src); rej(new Error(`${src} is missing`)); };
        im.src = src;
    }));
    return pictures.get(src);
}

/** The code at a point (fractions of the map) of a code picture. One pixel is drawn, so asking fifty maps stays cheap. */
async function codeAt(src, fx, fy) {
    const im = await picture(src);
    const c = document.createElement('canvas');
    c.width = c.height = 1;
    const g = c.getContext('2d', { willReadFrequently: true });
    g.imageSmoothingEnabled = false;
    g.drawImage(im, Math.min(im.naturalWidth - 1, Math.floor(fx * im.naturalWidth)), Math.min(im.naturalHeight - 1, Math.floor(fy * im.naturalHeight)), 1, 1, 0, 0, 1, 1);
    const [r, gr, b] = g.getImageData(0, 0, 1, 1).data;
    return (r << 16) | (gr << 8) | b;
}

/** The run's stand-in names read as English. */
const named = (L) => (L ? L.name.replace(/^a (?=[AEIOU])/, 'an ') : null);

const hex = (n) => `#${n.toString(16).padStart(6, '0')}`;
/** The country a colour of DJ's map of that year stands for, or null. */
function countryOf(F, year, code) {
    const key = F.civOf[year]?.[hex(code)];
    return key && !key.startsWith('special:') ? key.slice(key.indexOf('|') + 1) : null;
}

const countryLabels = new Map();
/** Each country's name and where to write it: the point of its own land nearest its middle. */
async function countriesIn(F, year) {
    if (countryLabels.has(year)) return countryLabels.get(year);
    const im = await picture(`${RULERS}col/${year}.png`);
    const w = 500, h = 250;
    const c = document.createElement('canvas');
    c.width = w; c.height = h;
    const g = c.getContext('2d', { willReadFrequently: true });
    g.imageSmoothingEnabled = false;
    g.drawImage(im, 0, 0, w, h);
    const d = g.getImageData(0, 0, w, h).data;
    const land = new Map();
    for (let p = 0, q = 0; p < w * h; p++, q += 4) {
        const code = (d[q] << 16) | (d[q + 1] << 8) | d[q + 2];
        if (!code) continue;
        if (!land.has(code)) land.set(code, []);
        land.get(code).push(p);
    }
    const byName = new Map();
    for (const [code, cells] of land) {
        const name = countryOf(F, year, code);
        if (name) byName.set(name, (byName.get(name) || []).concat(cells));
    }
    const out = [];
    for (const [name, cells] of byName) {
        let sx = 0, sy = 0;
        for (const p of cells) { sx += p % w; sy += Math.floor(p / w); }
        sx /= cells.length; sy /= cells.length;
        let best = cells[0], far = Infinity;
        for (const p of cells) { const e = (p % w - sx) ** 2 + (Math.floor(p / w) - sy) ** 2; if (e < far) { far = e; best = p; } }
        out.push({ name, x: (best % w + 0.5) * (W / w), y: (Math.floor(best / w) + 0.5) * (H / h), room: Math.sqrt(cells.length) * (W / w) });
    }
    countryLabels.set(year, out);
    return out;
}

/** A town's name in a year (the last one given by then), or null before it had one. */
export function townName(town, year) {
    let now = null;
    for (const n of town.names || []) if (n.century <= year) now = n;
    return now;
}

/** Runs of centuries in which the same was spoken: [{ name, from, to }], oldest first. */
export function runsOf(list) {
    const out = [];
    for (const { year, name } of list) {
        const last = out.at(-1);
        if (last && last.name === name) last.to = year;
        else out.push({ name, from: year, to: year });
    }
    return out;
}

export function mapHtml(src, alt, inner = null) {
    return `<div class="sim-map">
      <div class="sm-tools"><label>Names <select class="sm-names"><option value="countries">countries</option><option value="langs">languages</option><option value="none">none</option></select></label>
        <label><input type="checkbox" class="sm-towns"> towns</label><span class="hint">Click a place to see what is spoken there. Scroll to zoom, drag to move.</span></div>
      <div class="hist-stage sm-stage"><div class="sm-pic">${inner ?? `<img src="${esc(src)}" alt="${esc(alt)}">`}<svg class="sm-labels" viewBox="0 0 ${W} ${H}"></svg></div><div class="sm-card" hidden></div></div>
    </div>`;
}

/**
 * Bring a map written by `mapHtml` to life. The zoom, the names shown and the
 * place picked are kept in the view's state, so they stay while the years go by.
 * `ownNames`: the picture writes its own names, so only towns are added.
 */
export function mountMap(el, ctx, { year, key, ownNames = false }) {
    const root = el.querySelector('.sim-map');
    if (!root || typeof document === 'undefined') return;
    const { state } = ctx;
    const own = (state.simMap ??= { names: 'countries', towns: true, at: null });
    const svg = root.querySelector('.sm-labels'), card = root.querySelector('.sm-card');
    const names = root.querySelector('.sm-names'), towns = root.querySelector('.sm-towns');
    names.value = own.names;
    towns.checked = own.towns;
    names.parentNode.hidden = ownNames;

    let F = null, countries = [], shownAt = 0;
    const alive = () => root.isConnected;
    const write = (k) => {
        shownAt = k;
        if (!F) return;
        const items = [];
        const put = (name, x, y, size, cls) => {
            const half = size * name.length * 0.29;
            // the big ones first; a name that would cover one already there is left out
            if (items.some((t) => Math.abs(t.y - y) < (t.size + size) * 0.55 && Math.abs(t.x - x) < t.half + half)) return;
            items.push({ name, x, y, size, half, cls });
        };
        const fit = (name, room) => Math.min(30 / k, room * 0.5, (1.9 * room) / (0.55 * name.length));
        const list = ownNames ? [] : own.names === 'countries' ? countries
            : own.names === 'langs' ? Object.entries(F.sim.frames[year]?.common || {}).map(([c, [px, x, y]]) => ({ name: named(F.sim.langs[c]), x, y, room: Math.sqrt(px) })) : [];
        for (const t of list.filter((t) => t.name).sort((a, b) => b.room - a.room)) {
            const size = fit(t.name, t.room);
            if (size * k >= 13) put(t.name, t.x, t.y, size, '');
        }
        let dots = '';
        if (own.towns && k >= 2.5) {
            for (const t of [...F.towns].sort((a, b) => b.capital - a.capital || b.pop - a.pop)) {
                const n = townName(t, year);
                if (!n) continue;
                const x = (t.x + 0.5) * (W / CELLS), y = (t.y + 0.5) * (W / CELLS);
                dots += `<circle cx="${x}" cy="${y}" r="${3.4 / k}" style="stroke-width:${1.5 / k}px"/>`;
                put(n.name, x, y - 14 / k, 17 / k, 'town');
            }
        }
        const pin = own.at ? `<circle class="pin" cx="${own.at.fx * W}" cy="${own.at.fy * H}" r="${9 / k}" style="stroke-width:${4 / k}px"/>` : '';
        svg.innerHTML = dots + pin + items.map((t) => `<text x="${t.x}" y="${t.y}" font-size="${t.size.toFixed(2)}" style="stroke-width:${(3 / k).toFixed(2)}px" class="${t.cls}">${esc(t.name)}</text>`).join('');
    };
    const zoomer = makeZoomable(root.querySelector('.sm-pic'), state, key, (k) => { if (k !== shownAt) write(k); });

    const tell = async () => {
        if (!own.at) { card.hidden = true; return; }
        const { fx, fy } = own.at;
        card.hidden = false;
        // the card keeps clear of the place it is about
        card.style.left = fx < 0.5 ? 'auto' : '8px';
        card.style.right = fx < 0.5 ? '44px' : 'auto';
        const at = own.at;
        if (!card.innerHTML) card.innerHTML = '<div class="hint">Reading the maps…</div>';
        const still = () => alive() && own.at === at;
        try {
            F ??= await loadFacts();
            const [dry, people, rulers, land] = await Promise.all([codeAt(F.sim.meta.coast, fx, fy), codeAt(`${SIM}common/${year}.png`, fx, fy),
                codeAt(`${RULERS}lang/${year}.png`, fx, fy), codeAt(`${RULERS}col/${year}.png`, fx, fy)]);
            if (!still()) return;
            const L = F.sim.langs[people], R = F.rule.langs[rulers], country = countryOf(F, year, land);
            const node = L && ctx.model?.byId.get(L.id), near = L?.near && ctx.model?.byId.get(L.near);
            let town = null, far = Infinity;
            for (const t of F.towns) {
                const e = Math.hypot(t.x + 0.5 - fx * CELLS, t.y + 0.5 - fy * CELLS / 2);
                if (e < far && townName(t, year)) { far = e; town = t; }
            }
            const lines = [];
            if (!dry) lines.push('Sea.');
            else if (!L) lines.push(esc(F.sim.meta.special[people] ? `${F.sim.meta.special[people][0].toUpperCase()}${F.sim.meta.special[people].slice(1)}.` : 'Nothing known.'));
            else {
                lines.push(`<b>People speak</b> ${node ? `<button class="linklike" data-focus-lang="${esc(L.id)}" title="Show it on the tree">${esc(named(L))}</button>` : esc(named(L))} <span class="hint">${esc(L.family)}</span>`);
                if (!node) lines.push(`<span class="hint">Not on the tree, so its name is invented.${near ? ` Nearest relative there: ${esc(near.name)}.` : ''}</span>`);
            }
            if (dry) {
                lines.push(`<b>Country</b> ${country ? esc(country) : '<span class="hint">none on your map</span>'}`);
                if (R && country) lines.push(`<b>Rulers speak</b> ${esc(R.name)} <span class="hint">${esc(R.family)}</span>`);
                if (town && far * KM < 600) { const n = townName(town, year); lines.push(`<b>Nearest town</b> ${esc(n.name)}${n.name !== town.name ? ` <span class="hint">(${esc(town.name)} on your map)</span>` : ''}, ${far < 1 ? 'here' : `about ${Math.round(far * KM / 10) * 10} km`}`); }
            }
            const head = `<button class="sm-close" title="Close">×</button><h4>${yearLabel(year)}</h4>${lines.map((l) => `<div>${l}</div>`).join('')}`;
            card.innerHTML = `${head}${dry ? '<div class="sm-past hint">Reading the other centuries…</div>' : ''}`;
            if (!dry) return;
            // the same place in every other century; kept with the place, so the years can play without asking again
            at.past ??= Promise.all(F.sim.meta.years.filter((y) => y >= FIRST).map(async (y) => {
                const code = await codeAt(`${SIM}common/${y}.png`, fx, fy);
                return { year: y, name: named(F.sim.langs[code]) ?? 'nobody, or not known' };
            }));
            const runs = runsOf(await at.past);
            if (!still()) return;
            const box = card.querySelector('.sm-past');
            if (box) { box.className = 'sm-past'; box.innerHTML = `<h4>Spoken here over time</h4>${runs.map((r) => `<div class="${r.from <= year && year <= r.to ? 'now' : ''}"><span class="hint">from ${yearLabel(r.from)}</span> ${esc(r.name)}</div>`).join('')}`; box.querySelector('.now')?.scrollIntoView({ block: 'nearest' }); }
        } catch (e) { if (still()) card.innerHTML = `<button class="sm-close" title="Close">×</button><div>${esc(e.message)}: this map can't say what is spoken there.</div>`; }
    };

    const pic = root.querySelector('.sm-pic');
    pic.addEventListener('click', (e) => {
        const r = pic.getBoundingClientRect();
        const fx = (e.clientX - r.left) / r.width, fy = (e.clientY - r.top) / r.height;
        if (fx < 0 || fy < 0 || fx >= 1 || fy >= 1) return;
        own.at = { fx, fy };
        write(zoomer?.k ?? 1);
        tell();
    });
    card.addEventListener('click', (e) => { if (e.target.closest('.sm-close')) { own.at = null; card.hidden = true; write(zoomer?.k ?? 1); } });
    names.addEventListener('change', () => { own.names = names.value; write(zoomer?.k ?? 1); });
    towns.addEventListener('change', () => { own.towns = towns.checked; write(zoomer?.k ?? 1); });

    loadFacts().then(async (f) => {
        const list = await countriesIn(f, year);
        if (!alive()) return;
        F = f; countries = list;
        write(zoomer?.k ?? 1);
    }).catch((e) => { root.querySelector('.sm-tools .hint').textContent = `No names on this map: ${e.message}.`; });
    tell();
}
