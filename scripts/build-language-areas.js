/**
 * Language areas (DJ, 26 Dec 2026): neighbouring languages of different
 * families come to share grammar, as in the Balkans (a "the" after the noun),
 * South Asia or mainland South-East Asia. On Earth unrelated neighbours agree
 * about 11 points more often than unrelated strangers; Andah's agreed no more.
 *
 * The living languages are grouped by where they are spoken, and in each
 * group each language takes the most-spoken way of each grammatical choice
 * with that choice's own chance. Only word order, the other orders, questions,
 * "not" and the ways of "be", "have" and the weather: no word and no ending.
 *
 *   node scripts/build-language-areas.js            write data/lang-config.json
 *   node scripts/build-language-areas.js --dry      try it without writing (removes any areas there are)
 *   node scripts/build-language-areas.js --measure  the languages as they now are
 *
 * Needs the grammar as it stands without areas: run it on a lang-config with
 * no "areas" (the script removes them itself before deriving).
 */
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { fileURLToPath } from 'node:url';
import { derive } from '../js/engine/rng.js';
import { AFFIXAL, BASIC_ORDERS } from '../js/engine/syntax/parameters.js';
import { buildModel } from '../js/model.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));
const doc = read('data/languages.json');
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (id) => { let l = byId.get(id); while (l.parentId) l = byId.get(l.parentId); return l.id; };
const living = doc.languages.filter((l) => l.died == null && !l.diverged && l.id !== 'lastnu').map((l) => l.id);

/** A process per family (the engine's memory is not given back), a few at once. */
if (process.argv[2] === '--syntax') {
    const { openRustWorld } = await import('./rust-world.js');
    const { engineFingerprint, familyFingerprints } = await import('./fingerprint.js');
    // what one process works out, the next reads from data/cache
    const world = await openRustWorld({ stamps: { engine: engineFingerprint(), families: familyFingerprints(doc, read('data/lang-config.json')) } });
    const out = {};
    for (const id of process.argv.slice(3)) {
        const { changes, ...syntax } = world.project(rootOf(id)).lineageAtYear(id, 1765).syntax;
        out[id] = syntax;
    }
    world.save();
    // (exit only once the pipe has taken it all: a big family's answer was cut short)
    await new Promise((done) => process.stdout.write(`@@${JSON.stringify(out)}`, done));
    process.exit(0);
}

async function syntaxNow() {
    const families = new Map();
    for (const id of living) { const f = rootOf(id); if (!families.has(f)) families.set(f, []); families.get(f).push(id); }
    const queue = [...families.values()].sort((a, b) => b.length - a.length);
    const all = {};
    const run = promisify(execFile);
    const worker = async () => {
        while (queue.length) {
            const ids = queue.shift();
            const t = Date.now();
            const { stdout } = await run(process.execPath, ['--max-old-space-size=4000', fileURLToPath(import.meta.url), '--syntax', ...ids], { maxBuffer: 1e8 });
            Object.assign(all, JSON.parse(stdout.slice(stdout.indexOf('@@') + 2)));
            console.log(`${rootOf(ids[0])}: ${ids.length} languages, ${((Date.now() - t) / 1000).toFixed(0)} s`);
        }
    };
    // about 5 GB each
    await Promise.all(Array.from({ length: Math.max(1, Math.min(os.cpus().length, Math.floor(os.totalmem() / 5e9))) }, worker));
    return all;
}

/**
 * Each choice and the chance a language takes its area's way of it. Set so the
 * living languages come out as Earth's do on the same measure (WALS 81A to
 * 120A, the same two distance bands: unrelated neighbours agree 14 points more
 * often than unrelated strangers; Andah had 10, unevenly). A choice Andah's
 * neighbours already shared as much as Earth's (adpositions, adjectives,
 * relative clauses, questions, possession, weather) is left alone. Word order
 * itself is left to each family's own history (syntax/drift.js): a language
 * born two centuries ago does not turn its sentences round to match its area.
 */
const CHOICES = {
    order: 0, adposition: 0.2, adjective: 0, genitive: 0.2, relative: 0, numeral: 0.6, demonstrative: 0.45,
    polar: 0, negation: 0.5, copula: 0.5, possession: 0, weather: 0, adjectivePredicate: 0.55, existential: 0.3, locative: 0.2,
};
const AREAS = 14;
/** When the areas are taken to have formed: the chart's long contacts, before the present. */
const SINCE = 1500;

// (main-lang.js brings in a view module that listens on window)
globalThis.window ??= { addEventListener() {} };
const { locator, mainLanguages } = await import('../js/views/main-lang.js');

const shapes = read('data/canon/country-shapes-coarse.json');
const model = buildModel(doc);
const at = locator({ doc, shapes, model }, mainLanguages({ doc, shapes, atlas: { states: {} }, model }, (id) => byId.has(id)));
const vec = ([lon, lat]) => { const a = lon * Math.PI / 180, b = lat * Math.PI / 180; return [Math.cos(b) * Math.cos(a), Math.cos(b) * Math.sin(a), Math.sin(b)]; };
const dist = (p, q) => Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]);
const placed = living.map((id) => ({ id, p: at(id) })).filter((x) => x.p).map((x) => ({ id: x.id, v: vec(x.p), l1: byId.get(x.id).speakers?.l1 ?? 0 }));

/** k-means on the globe, started from the biggest language and then the farthest from those chosen. */
function cluster(items, k) {
    const centres = [[...items].sort((a, b) => b.l1 - a.l1)[0].v];
    while (centres.length < k) {
        centres.push(items.map((x) => ({ x, d: Math.min(...centres.map((c) => dist(x.v, c))) })).sort((a, b) => b.d - a.d)[0].x.v);
    }
    let of = [];
    for (let turn = 0; turn < 30; turn++) {
        of = items.map((x) => centres.reduce((best, c, i) => (dist(x.v, c) < dist(x.v, centres[best]) ? i : best), 0));
        centres.forEach((c, i) => {
            const mine = items.filter((_, j) => of[j] === i);
            if (!mine.length) return;
            const sum = [0, 1, 2].map((d) => mine.reduce((s, x) => s + x.v[d], 0));
            const n = Math.hypot(...sum) || 1;
            centres[i] = sum.map((s) => s / n);
        });
    }
    return of;
}

/** What each language takes: -> id -> { choice: value }. */
function areaChoices(syntax) {
    const items = placed.filter((x) => syntax[x.id]);
    const of = cluster(items, AREAS);
    const out = {};
    for (let area = 0; area < AREAS; area++) {
        const mine = items.filter((_, j) => of[j] === area);
        if (mine.length < 2) continue;
        for (const [key, p] of Object.entries(CHOICES)) {
            // the area's way: what most of its speakers do (the square root, so one giant does not decide alone)
            const tally = new Map();
            for (const x of mine) {
                const v = syntax[x.id][key];
                if (v && v !== 'mixed') tally.set(v, (tally.get(v) ?? 0) + Math.sqrt(x.l1 + 1e5));
            }
            const way = [...tally].sort((a, b) => b[1] - a[1])[0]?.[0];
            if (!way) continue;
            for (const x of mine) {
                const has = syntax[x.id][key];
                if (!has || has === way) continue;
                // an ending is not traded for a word, or a word for an ending, by contact
                if ((key === 'negation' || key === 'polar') && (AFFIXAL.has(way) || AFFIXAL.has(has))) continue;
                if (derive('language-area', x.id, key).bool(p)) (out[x.id] ??= {})[key] = way;
            }
        }
    }
    return out;
}

/** How many points more often unrelated neighbours agree than unrelated strangers. */
function excess(syntax) {
    const items = placed.filter((x) => syntax[x.id]);
    const near = { same: 0, n: 0 }, far = { same: 0, n: 0 };
    for (let i = 0; i < items.length; i++) {
        for (let j = i + 1; j < items.length; j++) {
            const a = items[i], b = items[j];
            if (rootOf(a.id) === rootOf(b.id)) continue;
            // neighbours within about 1,300 km on an Earth-sized world; strangers beyond 5,000
            const d = dist(a.v, b.v), side = d < 0.2 ? near : d > 0.77 ? far : null;
            if (!side) continue;
            for (const key of Object.keys(CHOICES)) {
                side.n += 1;
                if (syntax[a.id][key] === syntax[b.id][key]) side.same += 1;
            }
        }
    }
    return { near: (100 * near.same) / near.n, far: (100 * far.same) / far.n, pairs: near.n / Object.keys(CHOICES).length };
}
const withChoices = (syntax, choices) => Object.fromEntries(Object.entries(syntax).map(([id, s]) => [id, { ...s, ...choices[id] }]));

const configFile = path.join(root, 'data/lang-config.json');
// edited as text, so that the file's own layout stays: an "areas" block is the last key of its family
// --measure: the languages as they are, areas and all; nothing is written
const measure = process.argv.includes('--measure');
const bare = measure ? fs.readFileSync(configFile, 'utf8') : fs.readFileSync(configFile, 'utf8').replace(/,\n {4}"areas": \{\n(?: {6}.*\n)* {4}\}/g, '');
const configs = JSON.parse(bare);
if (!measure) fs.writeFileSync(configFile, bare);
const withAreas = () => {
    let out = bare;
    for (const [family, c] of Object.entries(configs)) {
        if (!c.areas) continue;
        const lines = Object.entries(c.areas).map(([id, a]) => `      ${JSON.stringify(id)}: ${JSON.stringify(a)}`);
        const start = out.indexOf(`\n  ${JSON.stringify(family)}: {\n`);
        const end = out.indexOf('\n  }', start);
        if (start < 0 || end < 0) throw new Error(`cannot find ${family} in lang-config.json`);
        out = `${out.slice(0, end)},\n    "areas": {\n${lines.join(',\n')}\n    }${out.slice(end)}`;
    }
    JSON.parse(out);
    return out;
};

const syntax = await syntaxNow();
const show = (e) => `neighbours ${e.near.toFixed(1)}%, strangers ${e.far.toFixed(1)}%, excess ${(e.near - e.far).toFixed(1)} (${e.pairs} neighbour pairs)`;
if (measure) { console.log(`as they are: ${show(excess(syntax))}`); process.exit(0); }
const choices = areaChoices(syntax);
console.log(`before: ${show(excess(syntax))}`);
console.log(`after:  ${show(excess(withChoices(syntax, choices)))}`);
console.log(`${Object.keys(choices).length} of ${living.length} languages take something from their area`);
for (const [id, mine] of Object.entries(choices)) {
    const family = configs[rootOf(id)];
    if (!family) continue;
    if (mine.order) mine.headFinal = BASIC_ORDERS[mine.order].headFinal;
    (family.areas ??= {})[id] = { since: SINCE, ...mine };
}
if (!process.argv.includes('--dry')) fs.writeFileSync(configFile, withAreas());
process.exit(0);
