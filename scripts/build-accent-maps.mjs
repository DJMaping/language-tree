/**
 * Accent maps: for every country with an official language, a map of how that
 * language is spoken across it in 1765 AFA (the present).
 *
 *   node --max-old-space-size=12000 scripts/build-accent-maps.mjs [Country ...]
 *
 * Writes data/sim/accents/<country>.json and .svg, and index.html.
 *
 * WHAT IS REUSED. The changes that make accents come from the language's own
 * engine (js/engine/lexicon/dialects.js dialectChanges: the sound changes it is
 * already on its way to making, and localForm to say a word with them). The
 * towns are DJ's canon towns with positions (data/canon/cities.json), the
 * outline his country shapes (data/canon/country-shapes.json). Languages come
 * from scripts/world.js stateInWorld, exactly as the app derives them.
 *
 * WHAT IS NEW: how each change spreads. The Views window draws one straight
 * line per change; real isoglosses are not straight. Here a change starts in
 * one big town and spreads by the GRAVITY MODEL of diffusion, so:
 *  - Trudgill (1974), "Linguistic change and diffusion: description and
 *    explanation in sociolinguistic dialect geography", Language in Society
 *    3:215-246: the pull of a place that already has the change on one that
 *    lacks it is proportional to the product of their populations over the
 *    square of the distance between them. Innovations therefore leap between
 *    the biggest towns first and fill in the countryside afterwards
 *    (hierarchical diffusion; also Chambers & Trudgill, Dialectology, 2nd ed.
 *    1998, ch. 11 on wave and gravity diffusion).
 *  - Nearby places end up sharing most of their changes and the far ends
 *    differ most: a dialect continuum. Where several changes stop at about the
 *    same place their isoglosses bundle (Chambers & Trudgill ch. 7); the map
 *    marks such edges heavily. Bundles are not drawn in by hand: they appear
 *    because every change feels the same distances and the same big towns.
 *  - Coasts: speech travels more easily by sea and along the shore than across
 *    country, so distance between two coastal places is shortened (x0.7). Rivers
 *    are not modelled: the canon has no river data.
 * All of it is deterministic: the same seed (language, reroll, country) draws
 * the same map. Nothing here changes any word of any language.
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { stateInWorld } from './world.js';
import { dialectChanges, localForm } from '../js/engine/lexicon/dialects.js';
import { derive } from '../js/engine/rng.js';
import { generateNames } from '../js/engine/lexicon/names.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const readJson = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));
const OUT = path.join(root, 'data/sim/accents');
fs.mkdirSync(OUT, { recursive: true });

const gaz = readJson('data/gazetteer.json');
const SHAPES = readJson('data/canon/country-shapes.json').shapes;
// the gazetteer's country names and the map's differ by a spelling for six countries (the outline exists under the map's name)
const SHAPE_NAME = { Praesy: 'Praesyu', Yihnurga: 'Yihnurda', Eteretes: 'Etretes', Isubul: 'Isuibul', Oryreain: 'Oyreain', Syliaduun: 'Slyiaduun' };
const CITIES = readJson('data/canon/cities.json').cities;
const doc = readJson('data/languages.json');
const REROLL = new Map(doc.languages.map((l) => [l.id, l.reroll ?? 0]));
const NAME = new Map(doc.languages.map((l) => [l.id, l.name]));
const YEAR = 1765;
const COUNT = 6;
/** A country with fewer canon towns than this has invented villages added. */
const MIN_TOWNS = 3;
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);
const slug = (s) => s.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
// colour-blind-safe (Okabe-Ito) first six, then spare
const PALETTE = ['#0072B2', '#E69F00', '#009E73', '#CC79A7', '#D55E00', '#56B4E9', '#999999'];
const CHANGE_INK = ['#222', '#222', '#222', '#222', '#222', '#222'];

// ---- geometry ----
function inside(loops, x, y) {
    let c = false;
    for (const ring of loops) for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
        const [xi, yi] = ring[i], [xj, yj] = ring[j];
        if ((yi > y) !== (yj > y) && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) c = !c;
    }
    return c;
}
/** Square cells over the land: { i, j, lon, lat, step, coast } each. */
function landGrid(loops) {
    const pts = loops.flat();
    const x0 = Math.min(...pts.map((p) => p[0])), x1 = Math.max(...pts.map((p) => p[0]));
    const y0 = Math.min(...pts.map((p) => p[1])), y1 = Math.max(...pts.map((p) => p[1]));
    let best = null;
    for (const n of [30, 50, 80]) {
        const step = Math.max(x1 - x0, y1 - y0) / n;
        const cells = [];
        for (let i = 0; x0 + (i + 0.5) * step < x1; i++) for (let j = 0; y0 + (j + 0.5) * step < y1; j++) {
            const lon = x0 + (i + 0.5) * step, lat = y0 + (j + 0.5) * step;
            if (inside(loops, lon, lat)) cells.push({ i, j, lon, lat, step });
        }
        best = { cells, step, x0, y0 };
        if (cells.length >= 90) break;
    }
    const at = new Set(best.cells.map((c) => `${c.i},${c.j}`));
    for (const c of best.cells) c.coast = [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => !at.has(`${c.i + a},${c.j + b}`));
    return best;
}

// ---- invented villages ----
/**
 * Where a country has fewer than MIN_TOWNS canon towns, its accents were drawn over a bare grid. Place invented
 * villages instead so the gravity model has something to start from and spread between:
 *  - how many: 6 to 14, growing with the root of the land area (a bigger country has more places that matter);
 *  - where: Poisson-disc (dart throwing, minimum gap 0.75 of the even-spacing radius) inside the outline, so they
 *    are spread but not in a lattice; the first dart decides the biggest;
 *  - how big: the rank-size rule (Zipf 1949; Gabaix 1999): the k-th place has 1/k of the biggest's people. The biggest
 *    is the largest canon town if there is one, else 0.8 million; canon towns keep their own people and take the top
 *    ranks, the villages fill the ranks below them;
 *  - names: the language's own settlement names (names.js generateName, as scripts/build-city-names.mjs makes them),
 *    never one a canon town already has.
 * Invented places are NOT canon (data/sim only; they may become canon if DJ says so). The draws come from streams of
 * their own (derive(seed, 'villages', ...)), so no accent or word elsewhere moves.
 */
function inventVillages(loops, grid, towns, st, seed) {
    const want = Math.max(6, Math.min(14, Math.round(4 + 1.2 * Math.sqrt(grid.cells.length)))) - towns.length;
    if (want <= 0) return [];
    const pts = loops.flat();
    const x0 = Math.min(...pts.map((p) => p[0])), x1 = Math.max(...pts.map((p) => p[0])), y0 = Math.min(...pts.map((p) => p[1])), y1 = Math.max(...pts.map((p) => p[1]));
    const area = grid.cells.length * grid.step * grid.step;
    const gap = 0.75 * Math.sqrt(area / (want + towns.length));
    const rng = derive(seed, 'villages', 'place');
    const placed = towns.map((t) => ({ lon: t.lon, lat: t.lat }));
    const mine = [];
    for (let tries = 0; tries < 4000 && mine.length < want; tries++) {
        const lon = x0 + rng.float(0, 1) * (x1 - x0), lat = y0 + rng.float(0, 1) * (y1 - y0);
        if (!inside(loops, lon, lat)) continue;
        const kx = Math.cos(lat * Math.PI / 180);
        const g = tries > 2500 ? gap * 0.6 : gap;      // a thin or ragged country: relax the gap rather than give up
        if (placed.some((q) => Math.hypot((q.lon - lon) * kx, q.lat - lat) < g)) continue;
        placed.push({ lon, lat }); mine.push({ lon: +lon.toFixed(3), lat: +lat.toFixed(3) });
    }
    // the biggest canon town sets the scale; the villages take the ranks below the canon towns
    const p1 = Math.max(0.8, ...towns.map((t) => t.pop));
    const names = generateNames(st, derive(seed, 'villages', 'names'), { kind: 'settlement', count: mine.length * 3 });
    const taken = new Set(towns.map((t) => t.name.toLowerCase()));
    const out = [];
    mine.forEach((v, i) => {
        const rank = towns.length + i + 1;
        let name = null;
        for (const n of names) { if (!taken.has(n.spelling.toLowerCase())) { name = n; break; } }
        if (!name) name = { spelling: `Village ${rank}`, ipa: '', gloss: '' };
        taken.add(name.spelling.toLowerCase());
        out.push({ name: name.spelling, ipa: name.ipa, meaning: name.gloss, pop: +(p1 / rank).toFixed(3), capital: false, invented: true, rank, lon: v.lon, lat: v.lat });
    });
    return out;
}

// ---- the spread ----
/**
 * One change by gravity diffusion over `nodes` ({ lon, lat, mass, coast }).
 * Starts at a big town; each step the place with the greatest summed pull
 * (m_s * m_p / d^2, with a log-normal wobble per place) from places that have
 * the change takes it, until `want` places have it. Returns a Set of indices.
 */
function spread(nodes, origin, want, rng) {
    const n = nodes.length, kx = Math.cos((nodes.reduce((a, p) => a + p.lat, 0) / n) * Math.PI / 180);
    const wobble = nodes.map(() => rng.lognormal(0.12));
    const dist2 = (a, b) => {
        let d = Math.hypot((a.lon - b.lon) * kx, a.lat - b.lat);
        if (a.coast && b.coast) d *= 0.7;           // the shore is a highway
        return Math.max(d, 0.2) ** 2;               // floor: a place does not pull infinitely hard at zero distance
    };
    const has = new Set([origin]);
    const pull = new Array(n).fill(0);
    const add = (s) => { for (let p = 0; p < n; p++) if (!has.has(p)) pull[p] += nodes[s].mass * nodes[p].mass * wobble[p] / dist2(nodes[s], nodes[p]); };
    add(origin);
    while (has.size < Math.min(want, n)) {
        let b = -1;
        for (let p = 0; p < n; p++) if (!has.has(p) && (b < 0 || pull[p] > pull[b])) b = p;
        has.add(b); add(b);
    }
    return has;
}

const hamming = (a, b) => a.reduce((s, v, i) => s + (v !== b[i] ? 1 : 0), 0);
const quarter = (cx, cy, x, y, r) => {
    const dx = x - cx, dy = y - cy;
    if (Math.hypot(dx, dy) < r * 0.22) return 'the centre';
    const k = Math.round(((((Math.atan2(dy, dx) * 180) / Math.PI) + 360) % 360) / 45) % 8;
    return `the ${['east', 'north-east', 'north', 'north-west', 'west', 'south-west', 'south', 'south-east'][k]}`;
};

// ---- one country ----
const stateCache = new Map();
function stateOf(lang) {
    if (!stateCache.has(lang)) { let s = null; try { s = stateInWorld(lang, YEAR); } catch (e) { console.error(`  ${lang}: ${e.message}`); } stateCache.set(lang, s); }
    return stateCache.get(lang);
}

function accentMap(country) {
    const info = gaz.states[country];
    const officials = (info.official || []).filter((l) => l !== 'lastnu');
    const langId = officials[0];
    if (!langId) return { skip: 'no official language of its own (only Lastnu or none)' };
    const loops = SHAPES[country] ?? SHAPES[SHAPE_NAME[country]];
    if (!loops) return { skip: 'no outline' };
    const st = stateOf(langId);
    if (!st) return { skip: `${langId} could not be derived` };
    const seed = `${langId}|${REROLL.get(langId) ?? 0}|${country}|accents`;
    const changes = dialectChanges(st, seed, COUNT);
    if (!changes.length) return { skip: 'no change is spreading through the language just now' };

    const grid = landGrid(loops);
    const towns = CITIES.filter((c) => c.nation === country && c.lat != null && c.lon != null)
        .map((c) => ({ name: c.name, pop: c.pop ?? 0.2, capital: !!c.capital, lon: c.lon, lat: c.lat }));
    const canonTowns = towns.length;
    if (towns.length < MIN_TOWNS) towns.push(...inventVillages(loops, grid, towns, st, seed));
    // nodes: land cells (rural, light) then towns (heavy, mass = population in millions)
    const nodes = [
        ...grid.cells.map((c) => ({ kind: 'cell', ...c, mass: 0.05 })),
        ...towns.map((t) => ({ kind: 'town', ...t, mass: Math.max(t.invented ? 0.1 : 0.2, t.pop) * (t.capital ? 1.5 : 1), coast: grid.cells.some((c) => c.coast && Math.abs(c.lon - t.lon) < c.step && Math.abs(c.lat - t.lat) < c.step) })),
    ];
    // a country with no canon town: the origin is a heavy node standing in for its (unlisted) capital
    const bigs = nodes.map((n, i) => i).filter((i) => nodes[i].kind === 'town').sort((a, b) => nodes[b].mass - nodes[a].mass);
    const cx = nodes.reduce((a, p) => a + p.lon, 0) / nodes.length, cy = nodes.reduce((a, p) => a + p.lat, 0) / nodes.length;
    const centreCell = nodes.map((n, i) => i).filter((i) => nodes[i].kind === 'cell').sort((a, b) => Math.hypot(nodes[a].lon - cx, nodes[a].lat - cy) - Math.hypot(nodes[b].lon - cx, nodes[b].lat - cy))[0];

    const n = nodes.length;
    const has = changes.map((c, k) => {
        const r = derive(seed, 'spread', k);
        // origin: one of the three biggest towns, the biggest likeliest; with no towns, a place near the middle
        let origin;
        if (bigs.length) { const top = bigs.slice(0, 3); const w = top.map((i) => nodes[i].mass); let u = r.float(0, w.reduce((a, b) => a + b, 0)); for (let q = 0; q < top.length; q++) { u -= w[q]; if (u <= 0) { origin = top[q]; break; } } }
        else origin = centreCell;
        return spread(nodes, origin, Math.round(n * r.float(0.2, 0.65)), r);
    });
    // a town speaks as its own patch of land does: the cell under it takes the town's side of every change
    for (const t of bigs) {
        let c = centreCell, bd = Infinity;
        for (let q = 0; q < n; q++) if (nodes[q].kind === 'cell') { const d = Math.hypot(nodes[q].lon - nodes[t].lon, nodes[q].lat - nodes[t].lat); if (d < bd) { bd = d; c = q; } }
        has.forEach((h) => { if (h.has(t)) h.add(c); else h.delete(c); });
    }
    const vec = (i) => changes.map((_, k) => (has[k].has(i) ? 1 : 0));
    const vecs = nodes.map((_, i) => vec(i));

    // accent groups: places with the same changes; keep the six widest, fold the rest into the nearest by changes shared
    const weight = (i) => (nodes[i].kind === 'cell' ? 1 : 3);
    const tally = new Map();
    vecs.forEach((v, i) => { const key = v.join(''); const t = tally.get(key) ?? { v, w: 0 }; t.w += weight(i); tally.set(key, t); });
    const kept = [...tally.values()].sort((a, b) => b.w - a.w).slice(0, 6);
    const groupOf = nodes.map((_, i) => { let b = 0; kept.forEach((g, gi) => { if (hamming(g.v, vecs[i]) < hamming(kept[b].v, vecs[i]) || (hamming(g.v, vecs[i]) === hamming(kept[b].v, vecs[i]) && g.w > kept[b].w)) b = gi; }); return b; });
    // name each group by where its land mostly lies
    const radius = Math.max(...grid.cells.map((c) => Math.hypot(c.lon - cx, c.lat - cy)));
    const used = new Map();
    const groups = kept.map((g, gi) => {
        const mine = nodes.map((p, i) => i).filter((i) => groupOf[i] === gi);
        const cells = mine.filter((i) => nodes[i].kind === 'cell');
        const pts = cells.length ? cells : mine;
        const mx = pts.reduce((a, i) => a + nodes[i].lon, 0) / pts.length, my = pts.reduce((a, i) => a + nodes[i].lat, 0) / pts.length;
        let nm = quarter(cx, cy, mx, my, radius);
        used.set(nm, (used.get(nm) ?? 0) + 1);
        if (used.get(nm) > 1) nm += ` (${used.get(nm)})`;
        return { id: gi, name: nm.replace(/^the /, '').replace(/^./, (c) => c.toUpperCase()) + ' accent', colour: PALETTE[gi], changes: g.v.map((x, k) => (x ? k : -1)).filter((k) => k >= 0), cellShare: cells.length / grid.cells.length, towns: mine.filter((i) => nodes[i].kind === 'town').map((i) => nodes[i].name) };
    });

    // plain words for each change, with a word it alters
    const spell = (f) => st.romanisation.spell(f);
    const lines = changes.map((c) => ({ rule: c.rule }));
    const described = changes.map((c, k) => {
        let example = null;
        for (const e of st.entries) {
            if (!e.core || e.retired || e.paradigm || !e.form?.length) continue;
            const std = spell(localForm(e.form, lines, [], st).form), loc = spell(localForm(e.form, lines, [k], st, { rootId: e.id, rank: e.rank, domain: e.domain, pos: e.pos }).form);
            if (std !== loc) { example = { gloss: e.gloss.replace(/\s*\(.*\)$/, ''), standard: std, local: loc }; break; }
        }
        return { n: k + 1, label: c.label, shareOfBasicWords: +c.share.toFixed(3), placesWithIt: has[k].size / n, example };
    });

    // isogloss edges between neighbouring cells that differ, and how many changes meet on each edge (bundles)
    const cellAt = new Map(); nodes.forEach((p, i) => { if (p.kind === 'cell') cellAt.set(`${p.i},${p.j}`, i); });
    const segs = [];
    for (const [key, a] of cellAt) {
        const [i, j] = key.split(',').map(Number);
        for (const [di, dj] of [[1, 0], [0, 1]]) {
            const b = cellAt.get(`${i + di},${j + dj}`);
            if (b === undefined) continue;
            const diff = changes.map((_, k) => k).filter((k) => has[k].has(a) !== has[k].has(b));
            if (!diff.length) continue;
            const c = nodes[a], s = c.step / 2;
            // the shared edge, in lon/lat
            const seg = di ? [c.lon + s, c.lat - s, c.lon + s, c.lat + s] : [c.lon - s, c.lat + s, c.lon + s, c.lat + s];
            segs.push({ seg, changes: diff });
        }
    }
    const bundleEdges = segs.filter((s) => s.changes.length >= 3).length;
    const bigBundle = [...new Set(segs.filter((s) => s.changes.length >= 3).flatMap((s) => s.changes))].map((k) => k + 1);

    return { canonTowns, country, langId, st, changes, described, nodes, has, groupOf, groups, grid, segs, towns, loops, bundleEdges, bigBundle, vecs, officials, seed };
}

const towns0 = (m) => m.towns.length;
// ---- drawing ----
function svgOf(m) {
    const { country, loops, grid, nodes, groupOf, groups, segs, described } = m;
    const W = 980, mapW = 620, H = 600, pad = 30;
    const pts = loops.flat();
    const x0 = Math.min(...pts.map((p) => p[0])), x1 = Math.max(...pts.map((p) => p[0])), y0 = Math.min(...pts.map((p) => p[1])), y1 = Math.max(...pts.map((p) => p[1]));
    const k = Math.min((mapW - pad * 2) / Math.max(0.01, x1 - x0), (H - pad * 2 - 40) / Math.max(0.01, y1 - y0));
    const ox = pad + ((mapW - pad * 2) - (x1 - x0) * k) / 2, oy = 50 + ((H - pad * 2 - 40) - (y1 - y0) * k) / 2;
    const X = (lon) => (ox + (lon - x0) * k).toFixed(1), Y = (lat) => (oy + (y1 - lat) * k).toFixed(1);
    const outline = loops.map((ring) => `M${ring.map(([lo, la]) => `${X(lo)},${Y(la)}`).join('L')}Z`).join('');
    const cell = grid.step * k;
    const rects = nodes.filter((p) => p.kind === 'cell').map((p, _) => `<rect x="${(+X(p.lon) - cell / 2).toFixed(1)}" y="${(+Y(p.lat) - cell / 2).toFixed(1)}" width="${(cell + 0.6).toFixed(1)}" height="${(cell + 0.6).toFixed(1)}" fill="${groups[groupOf[nodes.indexOf(p)]].colour}" fill-opacity="0.5"/>`).join('');
    const lineSvg = segs.map((s) => `<line x1="${X(s.seg[0])}" y1="${Y(s.seg[1])}" x2="${X(s.seg[2])}" y2="${Y(s.seg[3])}" stroke="#111" stroke-width="${s.changes.length >= 3 ? 3 : s.changes.length === 2 ? 1.6 : 0.8}" stroke-opacity="${s.changes.length >= 3 ? 0.9 : 0.55}" stroke-linecap="round"/>`).join('');
    const townIdx = nodes.map((p, i) => i).filter((i) => nodes[i].kind === 'town');
    const named = new Set(townIdx.sort((a, b) => (nodes[b].capital - nodes[a].capital) || (nodes[b].pop - nodes[a].pop)).slice(0, 14));
    const townSvg = nodes.map((p, i) => p.kind !== 'town' ? '' : `<circle cx="${X(p.lon)}" cy="${Y(p.lat)}" r="${(3.5 + Math.sqrt(p.pop) * 1.6).toFixed(1)}" fill="${groups[groupOf[i]].colour}" stroke="#111" stroke-width="${p.capital ? 2.4 : 1}"${p.invented ? ' stroke-dasharray="2 1.5"' : ''}><title>${esc(p.name)}</title></circle>${named.has(i) ? `<text x="${(+X(p.lon) + 7).toFixed(1)}" y="${(+Y(p.lat) - 6).toFixed(1)}" font-size="10.5" fill="#111" stroke="#fff" stroke-width="2.4" paint-order="stroke">${esc(p.name)}${p.capital ? ' \u2605' : ''}</text>` : ''}`).join('');
    // legend in plain words
    let ly = 84; const L = [];
    const text = (x, y, s, o = '') => L.push(`<text x="${x}" y="${y}" ${/font-size/.test(o) ? "" : 'font-size="12"'} ${/fill=/.test(o) ? "" : 'fill="#111"'} ${o}>${esc(s)}</text>`);
    text(mapW, ly - 16, 'Accent groups', 'font-weight="700"'); 
    for (const g of groups) {
        L.push(`<rect x="${mapW}" y="${ly - 10}" width="14" height="14" fill="${g.colour}" fill-opacity="0.8" stroke="#111"/>`);
        text(mapW + 22, ly + 1, `${g.name}${g.towns.length ? ` (${g.towns.length} town${g.towns.length > 1 ? 's' : ''})` : ''}`);
        ly += 17;
        const have = g.changes.map((c) => c + 1);
        text(mapW + 22, ly, have.length ? `has changes ${have.join(', ')}` : 'has none of the changes: closest to the standard', 'fill="#111" fill-opacity="0.65" font-size="11"'); ly += 20;
    }
    ly += 6; text(mapW, ly, 'The changes (share of places that have each)', 'font-weight="700"'); ly += 17;
    for (const d of described) {
        text(mapW, ly, `${d.n}. ${d.label.length > 44 ? d.label.slice(0, 42) + '\u2026' : d.label}`); ly += 14;
        text(mapW + 14, ly, `${Math.round(d.placesWithIt * 100)}% of places${d.example ? `; ${d.example.gloss}: ${d.example.standard} \u2192 ${d.example.local}` : ''}`, 'fill="#111" fill-opacity="0.65" font-size="11"'); ly += 18;
    }
    ly += 4;
    L.push(`<line x1="${mapW}" y1="${ly}" x2="${mapW + 26}" y2="${ly}" stroke="#111" stroke-width="3"/>`); text(mapW + 34, ly + 4, 'bundle: 3 or more changes stop here', 'font-size="11"'); ly += 16;
    L.push(`<line x1="${mapW}" y1="${ly}" x2="${mapW + 26}" y2="${ly}" stroke="#111" stroke-width="0.8" stroke-opacity="0.55"/>`); text(mapW + 34, ly + 4, 'one change stops here (an isogloss)', 'font-size="11"'); ly += 16;
    text(mapW, ly + 4, m.canonTowns < towns0(m) ? 'Circles: towns; dashed = invented village; \u2605 capital' : 'Circles: towns (bigger = more people); \u2605 capital', 'font-size="11"');
    const Hh = Math.max(H, ly + 20);
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${Hh}" width="${W}" height="${Hh}" font-family="Segoe UI, Arial, sans-serif"><rect width="${W}" height="${Hh}" fill="#fff"/>
<text x="${pad}" y="26" font-size="18" font-weight="700" fill="#111">${esc(m.st.langName ?? NAME.get(m.langId) ?? m.langId)} across ${esc(country)}, ${YEAR} AFA</text>
<text x="${pad}" y="42" font-size="11.5" fill="#444">Where towns sound alike. Colour = accent; lines = where a sound change stops. Changes start in big towns and spread by the gravity model.</text>
<defs><clipPath id="c"><path d="${outline}" clip-rule="evenodd"/></clipPath></defs>
<path d="${outline}" fill="#f4f1ea" fill-rule="evenodd"/>
<g clip-path="url(#c)">${rects}${lineSvg}</g>
<path d="${outline}" fill="none" fill-rule="evenodd" stroke="#333" stroke-width="1.2"/>${townSvg}${L.join('')}</svg>`;
}

// ---- run ----
// --merge: map only the countries named and fold them into the existing index (a full run can need more memory than a machine has)
const merge = process.argv.includes('--merge');
const only = process.argv.slice(2).filter((a) => a !== '--merge');
const countries = Object.keys(gaz.states).filter((c) => !only.length || only.includes(c)).sort();
let index = [];
for (const country of countries) {
    const t0 = Date.now();
    let m;
    try { m = accentMap(country); } catch (e) { m = { skip: `error: ${e.message}` }; console.error(e.stack); }
    if (m.skip) { index.push({ country, skipped: m.skip }); console.log(`${country}: skipped (${m.skip})`); continue; }
    const file = slug(country);
    fs.writeFileSync(path.join(OUT, `${file}.svg`), svgOf(m));
    const cellsOut = m.nodes.map((p, i) => ({ p, i })).filter(({ p }) => p.kind === 'cell').map(({ p, i }) => ({ lon: +p.lon.toFixed(3), lat: +p.lat.toFixed(3), group: m.groupOf[i] }));
    fs.writeFileSync(path.join(OUT, `${file}.json`), JSON.stringify({
        country, language: m.langId, languageName: NAME.get(m.langId), otherOfficial: m.officials.slice(1), year: YEAR, seed: m.seed,
        model: 'gravity diffusion from a big town (Trudgill 1974); coast shortens distance; isogloss = edge between neighbouring land cells that differ',
        changes: m.described, groups: m.groups.map((g) => ({ ...g, changes: g.changes.map((k) => k + 1) })),
        towns: m.nodes.map((p, i) => ({ p, i })).filter(({ p }) => p.kind === 'town').map(({ p, i }) => ({ name: p.name, ...(p.invented ? { invented: true } : {}), population: p.pop, capital: p.capital, lon: p.lon, lat: p.lat, group: m.groupOf[i], changes: m.vecs[i].map((x, k) => (x ? k + 1 : 0)).filter(Boolean) })),
        isoglosses: m.described.map((d, k) => ({ change: d.n, label: d.label, edges: m.segs.filter((s) => s.changes.includes(k)).length })),
        bundles: { edges: m.bundleEdges, changesInvolved: m.bigBundle },
        cells: cellsOut,
    }, null, 1));
    if (m.towns.length > m.canonTowns) fs.writeFileSync(path.join(OUT, `${file}.villages.json`), JSON.stringify({
        country, language: m.langId, note: 'Invented places for the accent map; NOT canon. Poisson-disc inside the outline, rank-size populations (millions), named by the language (names.js generateName).',
        canonTowns: m.canonTowns, villages: m.towns.slice(m.canonTowns).map((t) => ({ name: t.name, ipa: t.ipa, meaning: t.meaning, rank: t.rank, population: t.pop, lon: t.lon, lat: t.lat })),
    }, null, 1));
    index.push({ country, file, language: NAME.get(m.langId) ?? m.langId, groups: m.groups.length, towns: m.canonTowns, villages: m.towns.length - m.canonTowns, bundleEdges: m.bundleEdges });
    console.log(`${country}: ${NAME.get(m.langId)} ${m.groups.length} groups, ${m.towns.length} towns, ${m.nodes.length} nodes (${Date.now() - t0} ms)`);
}
if (merge) {
    const old = JSON.parse(fs.readFileSync(path.join(OUT, 'index.json'), 'utf8')).filter((x) => !countries.includes(x.country));
    for (const x of old) {   // earlier pieces of a run: refresh from what they wrote
        if (x.skipped) continue;
        try { const j = JSON.parse(fs.readFileSync(path.join(OUT, `${x.file}.json`), 'utf8')); x.groups = j.groups.length; x.towns = j.towns.filter((t) => !t.invented).length; x.villages = j.towns.filter((t) => t.invented).length; x.bundleEdges = j.bundles.edges; } catch { /* keep */ }
    }
    index = [...old, ...index].sort((a, b) => a.country.localeCompare(b.country));
}
if (!only.length || merge) {
    const ok = index.filter((x) => !x.skipped), bad = index.filter((x) => x.skipped);
    fs.writeFileSync(path.join(OUT, 'index.html'), `<!doctype html><meta charset="utf-8"><title>Accent maps, ${YEAR} AFA</title>
<style>body{font:15px Segoe UI,Arial,sans-serif;margin:24px;background:#fafafa;color:#111}h1{margin:0 0 6px}.g{display:grid;grid-template-columns:repeat(auto-fill,minmax(480px,1fr));gap:18px}figure{margin:0;background:#fff;border:1px solid #ddd;padding:8px}img{width:100%}figcaption{font-size:13px;color:#444}small{color:#555}</style>
<h1>Accent maps, ${YEAR} AFA</h1><p>${ok.length} countries. For each, the changes its official language is already making, spread from the big towns by the gravity model (Trudgill 1974). Data beside each image as JSON.</p>
<div class="g">${ok.map((x) => `<figure><a href="${x.file}.svg"><img loading="lazy" src="${x.file}.svg" alt="Accents of ${esc(x.country)}"></a><figcaption><b>${esc(x.country)}</b>: ${esc(x.language)}; ${x.groups} accents, ${x.towns} canon towns${x.villages ? ` + ${x.villages} invented villages` : ''}, ${x.bundleEdges} bundle edges. <a href="${x.file}.json">data</a></figcaption></figure>`).join('')}</div>
${bad.length ? `<h3>Not mapped</h3><ul>${bad.map((x) => `<li>${esc(x.country)}: <small>${esc(x.skipped)}</small></li>`).join('')}</ul>` : ''}`);
    fs.writeFileSync(path.join(OUT, 'index.json'), JSON.stringify(index, null, 1));
}
