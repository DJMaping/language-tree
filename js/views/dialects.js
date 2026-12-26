/**
 * Living dialects (DJ, 31 Oct 2026): a language across its country, town by
 * town (js/engine/lexicon/dialects.js). A map of the country's canon towns
 * with the isoglosses drawn across it (each the line one change stopped at),
 * the towns coloured by the speech they share; everyday words as each town
 * says them; and each town's own name said the local way. Live, so a reroll
 * redraws the dialects.
 */

import { esc } from '../views.js';
import { projectFor, configFor } from '../lang-project.js';
import { dialectChanges, isoglosses, localForm } from '../engine/lexicon/dialects.js';
import { standardShare, townWord } from '../engine/lexicon/regional.js';
import { parseWord } from '../engine/features.js';
import { readerJson, readerFrom, readName } from '../engine/text/places.js';
import { loadGazetteer } from './places.js';
import { sayButton } from '../speech.js';
import { loadColonies, varietiesOf, varietyFor, yearsOf } from '../colonies.js';
import { markStress } from '../engine/phonology/phonotactics.js';
import { wordToIpa } from '../engine/features.js';

let CITIES = null;
let SHAPES = null;
/** The country's outline (data/canon/country-shapes.json: DJ's 1765 map), its loops by the even-odd rule. */
async function shapeOf(country) {
    if (!SHAPES) SHAPES = await fetch('data/canon/country-shapes.json').then((r) => r.json()).then((j) => j.shapes || {}).catch(() => ({}));
    return SHAPES[country] ?? null;
}
const inside = (loops, x, y) => {
    let c = false;
    for (const ring of loops) for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
        const [xi, yi] = ring[i], [xj, yj] = ring[j];
        if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) c = !c;
    }
    return c;
};
/** Points over the land inside the outline, a grid fine enough for a small country: { lon, lat, step } each. */
function landGrid(loops) {
    const pts = loops.flat();
    const x0 = Math.min(...pts.map((p) => p[0])), x1 = Math.max(...pts.map((p) => p[0])), y0 = Math.min(...pts.map((p) => p[1])), y1 = Math.max(...pts.map((p) => p[1]));
    for (const n of [28, 56, 112]) {
        const step = Math.max(x1 - x0, y1 - y0) / n;
        const grid = [];
        for (let x = x0 + step / 2; x < x1; x += step) for (let y = y0 + step / 2; y < y1; y += step) if (inside(loops, x, y)) grid.push({ lon: x, lat: y, step });
        if (grid.length >= 60) return grid;
    }
    return [];
}
/** Which of the changes a point has: the side of each line it lies on (lexicon/dialects.js isoglosses). */
const changesAt = (lines, lon, lat) => lines.map((l, i) => (Math.sign((lon - l.cx) * Math.cos(l.angle) + (lat - l.cy) * Math.sin(l.angle) - l.cut) === l.side ? i : -1)).filter((i) => i >= 0);
/** A part of the country named by where it lies from the middle: "the north-east", "the centre". */
function quarterName(cx, cy, x, y, radius) {
    const dx = x - cx, dy = y - cy;
    if (Math.hypot(dx, dy) < radius * 0.22) return 'the centre';
    const k = Math.round(((((Math.atan2(dy, dx) * 180) / Math.PI) + 360) % 360) / 45) % 8;
    return `the ${['east', 'north-east', 'north', 'north-west', 'west', 'south-west', 'south', 'south-east'][k]}`;
}
let REGIONAL = null;

/**
 * A language's regional word layers in its towns (data/history/regional-layers.json, lexicon/regional.js):
 * for each layer its donor's line, the standard's share, the donor's own basic words (data/views.json), and
 * a function giving a town's word for a meaning, or null where the town says the standard's usual word.
 */
function regionalFor(ctx, lang, st, seed) {
    const R = REGIONAL?.[lang.id];
    if (!R?.towns) return null;
    const { model, views } = ctx;
    const lineOf = (id) => { const s = new Set(); for (let n = model.byId.get(id); n && !s.has(n.id); n = model.byId.get(n.parentId)) s.add(n.id); return s; };
    const glossIx = new Map((views?.glosses || []).map((g, i) => [g, i]));
    const layers = Object.keys(R.layers || {}).map((id) => {
        const line = lineOf(id);
        const isDonor = (from) => line.has(from);
        const words = views?.languages?.[id]?.words;
        return { id, name: R.layers[id], isDonor, standard: standardShare(st, isDonor), donorForm: (g) => (words && glossIx.has(g) && words[glossIx.get(g)] ? parseWord(words[glossIx.get(g)]) : null) };
    });
    // the standard's live words by meaning: the native one and the loan from each layer's donor
    const byGloss = new Map();
    for (const e of st.entries) {
        if (e.retired || e.paradigm || !e.form?.length) continue;
        const b = byGloss.get(e.gloss) || { native: null, loans: {} };
        const L = e.loan ? layers.find((l) => l.isDonor(e.loan.from)) : null;
        if (L) { if (!b.loans[L.id] || (e.core && !b.loans[L.id].core)) b.loans[L.id] = e; }
        else if (!b.native || (e.core && !b.native.core)) b.native = e;
        byGloss.set(e.gloss, b);
    }
    const word = (town, entry) => {
        const shares = R.towns[town];
        if (!shares) return null;
        const ls = layers.filter((l) => shares[l.id] != null).map((l) => ({ ...l, share: shares[l.id] }));
        const b = byGloss.get(entry.gloss) || { native: null, loans: {} };
        return townWord(entry.gloss, (id) => ({ native: b.native, donor: b.loans[id] || null }), ls, seed, entry.core);
    };
    return { R, layers, word };
}

const WORDS = ['water', 'fire', 'man (human)', 'woman', 'child', 'mother', 'father', 'house', 'sun', 'moon', 'one', 'two', 'three', 'eat', 'drink', 'see', 'go', 'good', 'big', 'old'];
const PALETTE = ['#4e79a7', '#f28e2b', '#e15759', '#76b7b2', '#59a14f', '#edc948', '#b07aa1', '#ff9da7', '#9c755f', '#bab0ac', '#86bcb6', '#d37295'];

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!CITIES) { el.innerHTML = '<div class="hint">Loading the towns…</div>'; CITIES = await fetch('data/canon/cities.json').then((r) => r.json()).then((j) => j.cities).catch(() => []); }
    REGIONAL ??= await fetch('data/history/regional-layers.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => ({}));
    const gaz = await loadGazetteer();
    const states = gaz?.states || {};
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu').sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    state.count ??= 6;
    const lang = model.byId.get(state.lang);
    // its country: where it is official, else where its family is
    // its countries, the most populous first
    const size = (k) => (states[k].cities || []).reduce((a, c) => a + (c.pop ?? 0), 0);
    const own = Object.keys(states).filter((k) => (states[k].official || []).includes(state.lang)).sort((a, b) => size(b) - size(a));
    if (!state.country || !states[state.country]) state.country = own[0] ?? null;
    const countries = Object.keys(states).sort();
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="dl-lang" list="dl-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="dl-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Across <input id="dl-country" list="dl-states" value="${esc(state.country ?? '')}" style="width:12em"></label>
        <datalist id="dl-states">${countries.map((s) => `<option value="${esc(s)}">`).join('')}</datalist>
        <label>Changes <input id="dl-count" type="number" min="1" max="12" value="${state.count}" style="width:4em" title="how many changes are spreading"></label>
      </div><div id="dl-out"><div class="hint">Working it out…</div></div><div id="dl-over"></div>`;
    const again = () => render(el, ctx);
    el.querySelector('#dl-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; state.country = null; again(); } });
    el.querySelector('#dl-country').addEventListener('change', (e) => { const v = e.target.value.trim(); state.country = countries.find((s) => s.toLowerCase() === v.toLowerCase()) ?? state.country; again(); });
    el.querySelector('#dl-count').addEventListener('change', (e) => { state.count = Math.max(1, Math.min(12, Math.round(+e.target.value || 6))); again(); });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    await overseas(el.querySelector('#dl-over'), ctx, lang);
    const out = el.querySelector('#dl-out');
    try {
        if (!state.country) { out.innerHTML = `<div class="views-empty">${esc(lang.name)} is official in no country of the gazetteer: choose one to spread it across.</div>`; return; }
        const towns = CITIES.filter((c) => c.nation === state.country && c.lat != null && c.lon != null);
        // where fewer than three of its towns are on the map, the dialects are drawn over the country's own outline instead
        const loops = await shapeOf(state.country);
        const grid = loops ? landGrid(loops) : [];
        const byLand = towns.length < 3;
        if (byLand && !grid.length) { out.innerHTML = `<div class="views-empty">${esc(state.country)} has ${towns.length} towns on the canon map and no outline; dialects need three towns or the country's shape.</div>`; return; }
        const project = projectFor(model, lang.id, presentYear);
        const st = project.stateOf(lang.id);
        const seed = `${model.byId.get(lang.id)?.uid ?? lang.id}|${lang.reroll ?? 0}|${state.country}`;
        const changes = dialectChanges(st, seed, state.count);
        if (!changes.length) { out.innerHTML = '<div class="views-empty">No change is spreading through it just now.</div>'; return; }
        const { lines, places } = byLand ? isoglosses(changes, grid, seed) : isoglosses(changes, towns, seed);
        const townPlaces = byLand ? towns.map((t) => ({ ...t, changes: changesAt(lines, t.lon, t.lat) })) : places;
        const land = grid.map((g) => ({ ...g, changes: changesAt(lines, g.lon, g.lat) }));
        // the speech each place shares: places with the same changes are one dialect
        const groups = new Map();
        for (const p of [...townPlaces, ...land]) { const k = p.changes.join(','); if (!groups.has(k)) groups.set(k, groups.size); }
        const colour = (p) => PALETTE[groups.get(p.changes.join(',')) % PALETTE.length];
        // the map: the country's outline where there is one, the towns by longitude and latitude, the lines across them
        const W = 640, H = 420, pad = 40;
        const frame = loops ? loops.flat().map(([lon, lat]) => ({ lon, lat })) : towns;
        const xs = frame.map((t) => t.lon), ys = frame.map((t) => t.lat);
        const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys);
        const k = Math.min((W - pad * 2) / Math.max(0.01, x1 - x0), (H - pad * 2) / Math.max(0.01, y1 - y0));
        const X = (lon) => pad + (lon - x0) * k + ((W - pad * 2) - (x1 - x0) * k) / 2, Y = (lat) => H - pad - (lat - y0) * k - ((H - pad * 2) - (y1 - y0) * k) / 2;
        const lineSvg = lines.map((l, i) => {
            // the points where cos·(lon-cx) + sin·(lat-cy) = cut, across the map's span
            const span = Math.max(x1 - x0, y1 - y0) * 1.5;
            const px = l.cx + l.cut * Math.cos(l.angle), py = l.cy + l.cut * Math.sin(l.angle);
            const dx = -Math.sin(l.angle) * span, dy = Math.cos(l.angle) * span;
            const a = [X(px - dx), Y(py - dy)], b = [X(px + dx), Y(py + dy)];
            const mid = [X(px + dx * 0.18), Y(py + dy * 0.18)];
            return `<line x1="${a[0].toFixed(1)}" y1="${a[1].toFixed(1)}" x2="${b[0].toFixed(1)}" y2="${b[1].toFixed(1)}" stroke="currentColor" stroke-opacity="0.45" stroke-dasharray="5 4"/>
              <text x="${mid[0].toFixed(1)}" y="${mid[1].toFixed(1)}" font-size="11" fill="currentColor" opacity="0.8">${i + 1}</text>`;
        }).join('');
        const reader = readerFrom(readerJson(st));
        // the land shaded by the speech of each part, inside the outline
        const outline = loops ? loops.map((ring) => `M${ring.map(([lon, lat]) => `${X(lon).toFixed(1)},${Y(lat).toFixed(1)}`).join('L')}Z`).join('') : '';
        const cell = grid.length ? grid[0].step * k : 0;
        const landSvg = land.map((g) => `<rect x="${(X(g.lon) - cell / 2).toFixed(1)}" y="${(Y(g.lat) - cell / 2).toFixed(1)}" width="${(cell + 0.6).toFixed(1)}" height="${(cell + 0.6).toFixed(1)}" fill="${colour(g)}" fill-opacity="0.45"/>`).join('');
        // with many towns, names only on the capital and the twenty biggest (each still says its name on hover)
        const named = new Set([...townPlaces].sort((a, b) => (b.capital - a.capital) || ((b.pop ?? 0) - (a.pop ?? 0))).slice(0, townPlaces.length > 30 ? 21 : townPlaces.length).map((p) => p.name));
        const townSvg = townPlaces.map((p) => `<circle cx="${X(p.lon).toFixed(1)}" cy="${Y(p.lat).toFixed(1)}" r="${(4 + Math.sqrt(p.pop || 0.5) * 2).toFixed(1)}" fill="${colour(p)}" stroke="#222"${p.capital ? ' stroke-width="2.5"' : ''}><title>${esc(p.name)}</title></circle>
            ${named.has(p.name) ? `<text x="${(X(p.lon) + 7).toFixed(1)}" y="${(Y(p.lat) - 6).toFixed(1)}" font-size="11" fill="currentColor">${esc(p.name)}${p.capital ? ' ★' : ''}</text>` : ''}`).join('');
        const clip = outline ? `<path d="${outline}" clip-rule="evenodd"/>` : `<rect width="${W}" height="${H}"/>`;
        const map = `<svg class="dl-map" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}"><defs><clipPath id="dl-clip">${clip}</clipPath></defs><rect width="${W}" height="${H}" fill="none" stroke="currentColor" stroke-opacity="0.2"/>
          <g clip-path="url(#dl-clip)">${landSvg}${lineSvg}</g>${outline ? `<path d="${outline}" fill="none" fill-rule="evenodd" stroke="currentColor" stroke-opacity="0.6"/>` : ''}${townSvg}</svg>`;
        const reg = byLand ? null : regionalFor(ctx, lang, st, seed);
        // everyday words, town by town (the biggest towns, at most eight columns); over the land, part by part, each named by where it lies
        let cols = [...townPlaces].sort((a, b) => (b.capital - a.capital) || ((b.pop ?? 0) - (a.pop ?? 0))).slice(0, 8);
        if (byLand) {
            const ccx = land.reduce((a, g) => a + g.lon, 0) / land.length, ccy = land.reduce((a, g) => a + g.lat, 0) / land.length;
            const radius = Math.max(...land.map((g) => Math.hypot(g.lon - ccx, g.lat - ccy)));
            const parts = new Map();
            for (const g of land) { const key = g.changes.join(','); if (!parts.has(key)) parts.set(key, []); parts.get(key).push(g); }
            const used = new Map();
            cols = [...parts.values()].sort((a, b) => b.length - a.length).slice(0, 8).map((pts) => {
                const mx = pts.reduce((a, g) => a + g.lon, 0) / pts.length, my = pts.reduce((a, g) => a + g.lat, 0) / pts.length;
                const base = quarterName(ccx, ccy, mx, my, radius);
                used.set(base, (used.get(base) ?? 0) + 1);
                return { name: used.get(base) > 1 ? `${base} (${used.get(base)})` : base, changes: pts[0].changes, share: pts.length / land.length };
            });
        }
        // with word layers, towns across the range of shares rather than only the biggest, so the layers show
        if (reg) {
            const k0 = reg.layers[0].id;
            const ranked = townPlaces.filter((t) => reg.R.towns[t.name]).sort((a, b) => reg.R.towns[b.name][k0] - reg.R.towns[a.name][k0]);
            if (ranked.length > 8) cols = Array.from({ length: 8 }, (_, i) => ranked[Math.round(i * (ranked.length - 1) / 7)]);
            else if (ranked.length) cols = ranked;
        }
        const by = new Map();
        for (const e of st.entries) if (!e.retired && !e.paradigm && e.form?.length && (!by.has(e.gloss) || (e.core && !by.get(e.gloss).core))) by.set(e.gloss, e);
        const spell = (f) => st.romanisation.spell(f);
        const rows = WORDS.map((g) => by.get(g)).filter(Boolean).map((e) => {
            // the standard through the same steps with no change, so only a real difference shows
            const std = spell(localForm(e.form, lines, [], st).form);
            const cells = cols.map((p) => { const rw = reg?.word(p.name, e); const lf = localForm(rw ? rw.form : e.form, lines, p.changes, st, { rootId: e.id, rank: e.rank, domain: e.domain, pos: e.pos }); const s = spell(lf.form); const lay = rw?.layer ? reg.layers.find((l) => l.id === rw.layer) : null; return `<td${s !== std ? ' class="dl-diff"' : ''}${lay ? ` title="${esc(lay.name)} word"` : ''}>${lay ? '<sup class="hint">' + esc(lay.name.slice(0, 1)) + '</sup>' : ''}${esc(s)} ${sayButton(lf.ipa)}</td>`; }).join('');
            return `<tr><td class="hint">${esc(e.gloss.replace(/\s*\(.*\)$/, ''))}</td><td><b>${esc(std)}</b></td>${cells}</tr>`;
        }).join('');
        // with word layers: the commonest meanings whose word differs from town to town
        let layerRows = '';
        if (reg) {
            const pick = [...by.values()].filter((e) => !WORDS.includes(e.gloss)).sort((a, b) => (a.rank ?? 1e9) - (b.rank ?? 1e9));
            const out = [];
            for (const e of pick) {
                if (out.length >= 15) break;
                const ws = cols.map((p) => reg.word(p.name, e));
                const forms = ws.map((w) => spell((w ? w.form : e.form)));
                if (new Set(forms).size < 2) continue;
                out.push(`<tr><td class="hint">${esc(e.gloss.replace(/\s*\(.*\)$/, ''))}</td>${cols.map((p, i) => { const lay = ws[i]?.layer ? reg.layers.find((l) => l.id === ws[i].layer) : null; return `<td${lay ? ` title="${esc(lay.name)} word"` : ''}>${lay ? '<sup class="hint">' + esc(lay.name.slice(0, 1)) + '</sup>' : ''}${esc(forms[i])}</td>`; }).join('')}</tr>`);
            }
            layerRows = out.length ? `<h4 class="ty-head">Words that part the towns</h4><p class="hint">The commonest meanings each town says with a different people's word (superscript: the layer it comes from; none: the Emaran word).</p>
              <table class="views-table compact"><tr><th></th>${cols.map((p) => `<th>${esc(p.name)} <span class="hint">${Math.round((reg.R.towns[p.name]?.[reg.layers[0].id] ?? 0) * 100)}%</span></th>`).join('')}</tr>${out.join('')}</table>` : '';
        }
        // each town's own name, as the standard reads it and as the town says it
        const names = townPlaces.map((p) => {
            const r = readName(p.name, reader);
            const std = r.parts.map((x) => localForm(x.form, lines, [], st).form);
            const local = std.map((f) => localForm(f, lines, p.changes, st).form);
            const s = (fs) => fs.map((f) => spell(f)).join(' ');
            return `<tr><td><span class="dl-dot" style="background:${colour(p)}"></span> ${esc(p.name)}</td><td>${esc(s(std))}</td><td>${s(local) !== s(std) ? `<b>${esc(s(local))}</b>` : esc(s(local))} ${sayButton(local.map((f) => f.map((ph) => ph.ipa).join('')).join(' '))}</td></tr>`;
        }).join('');
        const over = byLand ? `over the land of ${esc(state.country)} (only ${towns.length} of its towns ${towns.length === 1 ? 'is' : 'are'} on the canon map, so its parts are named by where they lie)` : `among ${townPlaces.length} towns`;
        out.innerHTML = `<div class="hint">${esc(lang.name)} across ${esc(state.country)}: ${changes.length} changes it is already making, each heard on one side of its line (numbered on the map); ${groups.size} dialects ${over}, each colour one. ★ the capital.</div>
          <div class="dl-top"><div>${map}</div><div><h4 class="ty-head">The changes</h4><ol class="dl-changes">${lines.map((l) => `<li>${esc(l.label)} <span class="hint">(${Math.round(l.share * 100)}% of the basic words)</span></li>`).join('')}</ol></div></div>
          ${reg ? regionalTable(reg, townPlaces) : ''}
          <h4 class="ty-head">Everyday words, town by town</h4>
          <table class="views-table compact"><tr><th></th><th>Standard</th>${cols.map((p) => `<th><span class="dl-dot" style="background:${colour(p)}"></span> ${esc(p.name)}${p.share ? ` <span class="hint">${Math.round(p.share * 100)}%</span>` : ''}</th>`).join('')}</tr>${rows}</table>
          ${layerRows}
          ${townPlaces.length ? `<h4 class="ty-head">Each town's name, the local way</h4>
          <table class="views-table compact"><tr><th>Canon</th><th>Read in the standard</th><th>Said there</th></tr>${names}</table>` : ''}`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}

/** Each town's share of words from each layer, against the standard's (a superscript in the word table marks a layer's word). */
function regionalTable(reg, towns) {
    const rows = towns.filter((t) => reg.R.towns[t.name]).sort((a, b) => (reg.R.towns[b.name][reg.layers[0].id] ?? 0) - (reg.R.towns[a.name][reg.layers[0].id] ?? 0))
        .map((t) => `<tr><td>${esc(t.name)}</td>${reg.layers.map((l) => { const x = reg.R.towns[t.name][l.id] ?? 0; return `<td><span class="dl-bar" style="display:inline-block;height:8px;width:${Math.round(x * 80)}px;background:var(--fam-${reg.layers.indexOf(l) === 0 ? 5 : 3});vertical-align:middle"></span> ${Math.round(x * 100)}%</td>`; }).join('')}</tr>`).join('');
    return `<h4 class="ty-head">Whose words each town uses</h4>
      <p class="hint">${esc(reg.R._source || '')} The standard: ${reg.layers.map((l) => `${esc(l.name)} ${Math.round(l.standard * 100)}% of its words`).join(', ')}.</p>
      <table class="views-table compact"><tr><th>Town</th>${reg.layers.map((l) => `<th>${esc(l.name)}</th>`).join('')}</tr>${rows}</table>`;
}

/**
 * Overseas (DJ, 20 Dec 2026): the language as each of its colonies on the
 * maps speaks it (js/colonies.js, js/engine/lexicon/colonial.js). A colony
 * keeps some of what the homeland later lost (colonial lag, Marckwardt 1958:
 * America kept the r after vowels and "fall") and goes on with changes of its
 * own (Trudgill 2004); a few words of its own, each said with ▶.
 */
async function overseas(box, ctx, lang) {
    if (!box) return;
    const { model, presentYear } = ctx;
    const data = await loadColonies();
    const colonies = varietiesOf(model, lang.id, data);
    if (!colonies.length) { box.innerHTML = ''; return; }
    try {
        const st = projectFor(model, lang.id, presentYear).stateOf(lang.id);
        const spell = (f) => st.romanisation.spell(f);
        const vs = colonies.slice(0, 7).map((c) => ({ c, v: varietyFor(model, lang.id, c, st) }));
        const by = new Map();
        for (const e of st.entries) if (!e.retired && !e.paradigm && e.form?.length && (!by.has(e.gloss) || (e.core && !by.get(e.gloss).core))) by.set(e.gloss, e);
        const rows = WORDS.map((g) => by.get(g)).filter(Boolean).map((e) => {
            const std = markStress(e.form, st.phonotactics), stdIpa = wordToIpa(std);
            const cells = vs.map(({ v }) => { const f = v.formOf(e); return `<td${f.ipa !== stdIpa ? ' class="dl-diff"' : ''}>${esc(spell(f.form))} ${sayButton(f.ipa)}</td>`; }).join('');
            return `<tr><td class="hint">${esc(e.gloss.replace(/\s*\(.*\)$/, ''))}</td><td><b>${esc(spell(std))}</b> ${sayButton(stdIpa)}</td>${cells}</tr>`;
        }).join('');
        const KIND = { kept: 'kept from before the homeland replaced it', transferred: 'a home name for a native animal or tree', coined: 'a new word for a new land' };
        const notes = vs.map(({ c, v }) => {
            const missed = v.lag.filter((l) => l.missed);
            const own = v.words.map((w) => `<li><b>${esc(spell(w.form))}</b> <span class="hint">/${esc(w.ipa)}/</span> ${sayButton(w.ipa)} "${esc(w.gloss)}" <span class="hint">${esc(KIND[w.kind])}${w.kind === 'kept' ? ` (the homeland says /${esc(w.motherIpa)}/ since c.${w.year})` : ` (as ${esc(w.earth)})`}</span></li>`).join('');
            return `<div class="dl-colony"><h4 class="ty-head">${esc(c.name)} <span class="hint">${esc(c.mother)}'s ${esc(c.tag)}, ${esc(yearsOf(c))}${c.pieces.length > 1 ? `; ${c.pieces.length} pieces on the maps` : ''}</span></h4>
              <div class="hint">${v.changed} of ${v.core} core words said otherwise. ${missed.length ? `Never took the homeland's ${missed.map((l) => `${esc(l.label)} (${l.year})`).join(', ')}.` : 'Took every later change of the homeland.'} ${v.innovations.length ? `Its own: ${v.innovations.map((x) => esc(x.label)).join(', ')}.` : ''}</div>
              ${own ? `<ul class="dl-changes">${own}</ul>` : ''}</div>`;
        }).join('');
        box.innerHTML = `<h4 class="ty-head">Overseas: ${esc(lang.name)} in its colonies</h4>
          <div class="hint">The colonies on DJ's maps that stayed ${esc(lang.name)} (independent after about 1615, or still held in 1765; earlier ones are daughters on the chart). Each keeps some of what the homeland later lost and has changes and words of its own.</div>
          <table class="views-table compact"><tr><th></th><th>Homeland</th>${vs.map(({ c }) => `<th>${esc(c.name)}</th>`).join('')}</tr>${rows}</table>${notes}`;
    } catch (err) {
        box.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
