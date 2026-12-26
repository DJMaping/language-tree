/**
 * Countries: one page for each of DJ's 172, gathering what the other views
 * hold about it. Where it is, who speaks what, a few words to hear, its
 * cities, its money, when it became independent and what the wiki dates to
 * it, and its neighbours to walk on to. Reads only; changes no language.
 */

import { esc, keyColor, openViews, familyIndex } from '../views.js';
import { countryMap } from './geo.js';
import { makeZoomable } from './zoom.js';
import { mainLanguages } from './main-lang.js';
import { countryCities } from './places.js';
import { loadScripts, scriptOf, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord, wordSvg } from '../engine/script/write.js';
import { parseWord } from '../engine/features.js';
import { sayButton } from '../speech.js';

const WORDS = ['water', 'sun', 'mother', 'father', 'house', 'good', 'one', 'two', 'three'];
let FACTS = null;   // { cities, money, ties, events }, loaded once
let SCRIPTS = null;
if (typeof window !== 'undefined') window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });

async function json(url) {
    const res = await fetch(url);
    if (!res.ok) throw new Error(`${url} could not be loaded.`);
    return res.json();
}

async function facts() {
    if (!FACTS) {
        const [c, m, t, w] = await Promise.all(['data/canon/cities.json', 'data/canon/currencies.json',
            'data/canon/colonial-ties.json', 'data/history/wiki-events.json'].map(json));
        FACTS = { cities: c.cities, money: m.countries, ties: t.pairs, events: w.events };
    }
    return FACTS;
}

/**
 * country -> the countries it touches. The outlines share their border points,
 * so two countries with a point in common are neighbours.
 */
const borders = new WeakMap();
function neighbours(shapes, name) {
    let all = borders.get(shapes);
    if (!all) {
        const at = new Map();
        for (const [c, parts] of Object.entries(shapes.shapes)) {
            for (const ring of parts) for (const p of ring) {
                const k = `${p[0]},${p[1]}`;
                if (!at.has(k)) at.set(k, new Set());
                at.get(k).add(c);
            }
        }
        all = new Map();
        for (const set of at.values()) {
            if (set.size < 2) continue;
            for (const a of set) for (const b of set) if (a !== b) (all.get(a) ?? all.set(a, new Set()).get(a)).add(b);
        }
        borders.set(shapes, all);
    }
    return [...(all.get(name) ?? [])].sort();
}

/** Where the country's largest piece is, as fractions of the whole map, and a zoom that fits it. */
function framing(shapes, name) {
    const [x0, y0, x1, y1] = shapes.bounds;
    let best = null;
    for (const ring of shapes.shapes[name]) {
        const xs = ring.map((p) => p[0]), ys = ring.map((p) => p[1]);
        const b = [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)];
        const size = (b[2] - b[0]) * (b[3] - b[1]);
        if (!best || size > best.size) best = { b, size };
    }
    const [a, b, c, d] = best.b;
    const frac = Math.max((c - a) / (x1 - x0), (d - b) / (y1 - y0), 0.01);
    return { fx: ((a + c) / 2 - x0) / (x1 - x0), fy: (y1 - (b + d) / 2) / (y1 - y0), k: Math.min(10, Math.max(1, 0.55 / frac)) };
}

const link = (name, shapes) => (shapes.shapes[name]
    ? `<button type="button" class="linklike" data-country-go="${esc(name)}">${esc(name)}</button>` : esc(name));

/** Every country by continent, when none is chosen. */
function index(atlas, shapes, q) {
    const by = new Map();
    for (const name of Object.keys(shapes.shapes).sort()) {
        if (q && !name.toLowerCase().includes(q)) continue;
        const c = atlas.states[name]?.c ?? 'Elsewhere';
        (by.get(c) ?? by.set(c, []).get(c)).push(name);
    }
    return [...by].sort().map(([c, names]) => `<h4>${esc(c)} <span class="hint">${names.length}</span></h4>
      <div class="co-list">${names.map((n) => link(n, shapes)).join('')}</div>`).join('') || '<div class="hint">No country by that name.</div>';
}

export async function render(el, ctx) {
    const { atlas, shapes, views, doc, model, palette, state, presentYear } = ctx;
    const names = Object.keys(shapes.shapes).sort();
    if (state.country && !shapes.shapes[state.country]) state.country = null;
    const name = state.country;
    const bar = `<div class="views-controls">
        <label>Country <input id="co-find" list="co-names" value="${esc(name ?? '')}" placeholder="type a name" style="width:200px"></label>
        <datalist id="co-names">${names.map((n) => `<option value="${esc(n)}">`).join('')}</datalist>
        <button type="button" class="btn btn-accent" id="co-random">Surprise me</button>
        ${name ? '<button type="button" class="btn" id="co-all">All countries</button>' : ''}
      </div>`;

    const go = (c) => { openViews('country', { country: c }); };
    const wire = () => {
        el.querySelector('#co-random').addEventListener('click', () => {
            const others = names.filter((n) => n !== name);
            go(others[Math.floor(Math.random() * others.length)]);
        });
        el.querySelector('#co-all')?.addEventListener('click', () => go(''));
        el.querySelector('#co-find').addEventListener('change', (e) => {
            const q = e.target.value.trim().toLowerCase();
            const hit = names.find((n) => n.toLowerCase() === q) ?? names.find((n) => n.toLowerCase().startsWith(q));
            if (q && hit) go(hit);
        });
        el.querySelectorAll('[data-country-go]').forEach((b) => b.addEventListener('click', () => go(b.getAttribute('data-country-go'))));
    };

    if (!name) {
        el.innerHTML = `${bar}<div id="co-index">${index(atlas, shapes, '')}</div>`;
        wire();
        // typing narrows the list; Enter or a pick opens
        el.querySelector('#co-find').addEventListener('input', (e) => {
            el.querySelector('#co-index').innerHTML = index(atlas, shapes, e.target.value.trim().toLowerCase());
            el.querySelectorAll('#co-index [data-country-go]').forEach((b) => b.addEventListener('click', () => go(b.getAttribute('data-country-go'))));
        });
        return;
    }

    const F = await facts();
    SCRIPTS ??= await loadScripts();
    const s = atlas.states[name];
    const money = F.money[name];
    const familyOf = familyIndex(doc, model);
    const low = name.toLowerCase();
    const cities = F.cities.filter((c) => c.nation.toLowerCase() === low).sort((a, b) => (b.capital - a.capital) || b.pop - a.pop);

    const langs = doc.languages.flatMap((l) => (l.areas || []).filter((a) => a.state === name).map((a) => ({ l, role: a.role })))
        .sort((a, b) => (a.role === 'official' ? 0 : 1) - (b.role === 'official' ? 0 : 1) || (b.l.speakers?.l1 ?? 0) - (a.l.speakers?.l1 ?? 0));
    const langRows = langs.map(({ l, role }) => `<tr><td><button type="button" class="linklike" data-focus-lang="${esc(l.id)}" title="Show it on the tree">${esc(l.name)}</button></td>
        <td class="hint">${esc(role)}</td><td class="hint">${esc(familyOf(l.id) ?? '')}</td>
        <td><button type="button" class="linklike" data-co-view="profile" data-lang="${esc(l.id)}">profile</button>
          <button type="button" class="linklike" data-co-view="phrasebook" data-lang="${esc(l.id)}">phrasebook</button></td></tr>`).join('');

    // a few everyday words in the country's main language, as built into views.json (nothing is derived)
    const main = mainLanguages(ctx, (id) => !!views.languages[id]).get(name);
    let words = '';
    if (main) {
        const L = views.languages[main.id];
        const sc = scriptOf(SCRIPTS, main.id, presentYear, (x) => model.byId.get(x)?.parentId);
        const drawn = (ipa, gloss) => {
            if (!sc) return '';
            try { const out = writeWord(sc.stage, parseWord(ipa), gloss, null); return out.length ? wordSvg(sc.stage, [out], 24) : ''; }
            catch (err) { console.warn(`countries: ${main.id} "${gloss}" could not be written`, err); return ''; }
        };
        const cards = WORDS.map((g) => ({ g, ipa: L.words[views.glosses.indexOf(g)] })).filter((w) => w.ipa);
        words = `<h4>Words you would hear <span class="hint">${esc(model.byId.get(main.id)?.name ?? main.id)}, ${esc(main.how)}</span></h4>
          <div class="co-words">${cards.map((w) => `<div class="co-word"><span class="hint">${esc(w.g)}</span>${drawn(w.ipa, w.g)}<span class="ipa">/${esc(w.ipa)}/ ${sayButton(w.ipa)}</span></div>`).join('')}</div>`;
    }

    const shares = (rows, color) => rows.map(([label, v]) => `<div class="share"><span class="share-label">${esc(label)}</span><span class="share-bar"><i style="width:${Math.round(v * 100)}%;background:${color(label)}"></i></span><span class="share-n">${Math.round(v * 100)}%</span></div>`).join('');
    const free = F.ties.filter((p) => p[0] === name).map((p) => `<li>Independent of ${link(p[1], shapes)}${p[2] != null ? ` in ${p[2]} AFA` : ''}</li>`);
    const colonies = F.ties.filter((p) => p[1] === name).sort((a, b) => a[2] - b[2]).map((p) => `<li>${link(p[0], shapes)} became independent of it${p[2] != null ? ` in ${p[2]} AFA` : ''}</li>`);
    const dated = F.events.filter((e) => e.page === name).sort((a, b) => a.year - b.year).map((e) => `<li><b>${esc(e.when)}</b> ${esc(e.label)}</li>`);
    const history = [...dated, ...free, ...colonies];
    const near = neighbours(shapes, name);

    const map = countryMap(shapes, {
        fill: (c) => (c === name ? 'var(--accent)' : near.includes(c) ? '#454b57' : '#2a2d33'),
        dots: cities.map((c) => ({ lon: c.lon, lat: c.lat, key: c.name, color: c.capital ? '#ffd166' : '#f1f2f4', title: `${c.name}${c.capital ? ', capital' : ''}: ${c.pop}M` })),
    });

    el.innerHTML = `${bar}
      <div class="co-head"><h2>${esc(name)}</h2>
        <div class="hint">${[money?.longName, s?.c, s?.pop1765 != null ? `${s.pop1765.toFixed(1)}M people in 1765` : null,
            money?.capital ? `capital ${money.capital}` : null, money?.currency ? `money: ${money.currency} (${money.code})` : null].filter(Boolean).map(esc).join(' · ')}</div>
        <div class="co-actions"><button type="button" class="btn btn-accent" data-co-view="artefacts">Its banknotes and passport</button>
          <button type="button" class="btn" data-co-view="map">On the language map</button></div>
      </div>
      <div class="views-split">
        <div class="views-main">
          <div id="co-map">${map}</div>
          ${words}
          <div id="co-cities"></div>
        </div>
        <div class="views-side">
          <h4>Languages</h4>${langRows ? `<table class="views-table compact">${langRows}</table>` : '<div class="hint">The wiki names none.</div>'}
          ${s ? `<h4>Families, by share of the people</h4>${shares(Object.entries(s.fs || {}).sort((a, b) => b[1] - a[1]), (f) => palette.get(f) || 'var(--muted)')}
          <h4>Branches</h4>${shares([...(s.br || [])].sort((a, b) => b[1] - a[1]), (b) => keyColor(b, 55, 55))}` : ''}
          <h4>Neighbours</h4>${near.length ? `<div class="co-list">${near.map((n) => link(n, shapes)).join('')}</div>` : '<div class="hint">No land border.</div>'}
          ${history.length ? `<h4>History</h4><ul class="plain">${history.join('')}</ul>` : ''}
        </div>
      </div>`;
    wire();
    // the town dots keep their size on screen however close the map is
    const dots = el.querySelectorAll('#co-map .dot');
    const zoom = makeZoomable(el.querySelector('#co-map .views-map'), state, `co-${name}`, (k) => {
        dots.forEach((d) => d.setAttribute('r', (4.5 / k).toFixed(2)));
        // the zoom is a CSS scale, which non-scaling strokes do not see: thin the lines by hand
        el.querySelector('#co-map').style.setProperty('--k', k.toFixed(2));
    });
    // frame the country the first time; after that the reader's own zoom stands
    if (zoom && state.framed !== name) { const f = framing(shapes, name); zoom.focus(f.fx, f.fy, f.k); state.framed = name; }
    el.querySelector('#co-map').addEventListener('click', (e) => {
        const c = e.target.closest('[data-country]');
        if (c && c.getAttribute('data-country') !== name) go(c.getAttribute('data-country'));
    });
    el.querySelectorAll('[data-co-view]').forEach((b) => b.addEventListener('click', () => {
        const view = b.getAttribute('data-co-view');
        openViews(view, view === 'artefacts' ? { country: name } : view === 'map' ? { selected: name } : { lang: b.getAttribute('data-lang') });
    }));
    countryCities(el.querySelector('#co-cities'), name, ctx, 10);
}
