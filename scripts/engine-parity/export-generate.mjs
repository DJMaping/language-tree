/**
 * Parity export for js/engine/soundchange/generate.js and js/engine/lexicon/dialects.js (engine/README.md):
 *
 *   node --max-old-space-size=16000 scripts/engine-parity/export-generate.mjs [--fam a,b,...] [--no-edges]
 *
 * Every real edge: each family of data/lang-config.json is derived as the app derives it (scripts/world.js, its
 * donors too), with the changeset cache stubbed out so every edge is generated, and every generateChangeSet call is
 * recorded with its parent state, its edge and its rng (re-run here on a fresh stream of that label; the case
 * records the stream's next draw after it, and whether the call changed the state it was given). Then
 * candidateSequence on living states (their own last changeset's moves) under every option, retime, rateWarning,
 * and dialects.js (dialectChanges, isoglosses over canon cities, localForm).
 *
 * Writes target/engine-parity/generate/NNN.json, each `{module: "generate", cases}` whose first case `$tables`
 * holds the chunk's phonemes and entries (forms as phoneme indices; states list entry indices). Check them all:
 *
 *   for f in target/engine-parity/generate/*.json; do cargo run -p andah-engine --release -- parity generate $f; done
 */
import module from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { plain, YEAR } from './plain.mjs';

const argv = process.argv.slice(2);
const fi = argv.indexOf('--fam');
const ONLY = fi >= 0 ? new Set(argv[fi + 1].split(',')) : null;
const EDGES = !argv.includes('--no-edges');
// --golden: the families as scripts/test-generator.js builds them for its golden snapshot (no evidence, contact or
// donors), checked against scripts/fixtures/golden-changesets.json; no living-state cases
const GOLDEN = argv.includes('--golden');
const OUT = (GOLDEN ? 'target/engine-parity/generate-golden' : 'target/engine-parity/generate') + (YEAR === undefined ? '' : `-y${YEAR}`);

// ---------------------------------------------------------------------------------------------------------------
// Recording generateChangeSet
// ---------------------------------------------------------------------------------------------------------------
const recorded = [];
let recording = true;
globalThis.__parityRecord = (fn, args, call) => {
    if (!recording || fn !== 'generateChangeSet') return call();
    const [edge, st, rng, opts] = args;
    const before = slimText(st);
    const label = rng.seedLabel;
    const out = call();
    const afterText = slimText(st);
    recorded.push({ edge: plain(edge), st, stText: before, label, opts: plain(opts ?? null), orig: JSON.stringify(plain(out)), mutated: afterText !== before, next: rng.next() });
    return out;
};
module.registerHooks({
    resolve(spec, ctx, next) {
        const r = next(spec, ctx);
        return !r.url.includes('?') && r.url.endsWith('/js/engine/soundchange/generate.js') ? { ...r, url: r.url + '?parity-wrap', shortCircuit: true } : r;
    },
    load(url, ctx, next) {
        if (url.endsWith('/scripts/cs-cache.js')) {
            return { format: 'module', shortCircuit: true, source: `import path from 'node:path';
export const CS_DIR = path.join(process.cwd(), 'target', 'engine-parity', 'no-cache');
export function readFamilyCache() { return { edges: {}, events: {} }; }
export function mergeFamilyCache() {}` };
        }
        if (!url.endsWith('?parity-wrap')) return next(url, ctx);
        const base = url.slice(0, -'?parity-wrap'.length);
        const src = fs.readFileSync(fileURLToPath(base), 'utf8');
        const fns = [...src.matchAll(/^export function (\w+)/gm)].map((m) => m[1]);
        const consts = [...src.matchAll(/^export const (\w+)/gm)].map((m) => m[1]);
        let code = `import * as M from ${JSON.stringify(base + '?orig')};\nconst R = globalThis.__parityRecord;\n`;
        for (const f of fns) code += `export function ${f}(...a) { return R(${JSON.stringify(f)}, a, () => M.${f}(...a)); }\n`;
        for (const c of consts) code += `export const ${c} = M.${c};\n`;
        return { format: 'module', source: code, shortCircuit: true };
    },
});

/** The part of a state generate.js reads. */
function slim(st) {
    return {
        langId: st.langId,
        inventory: { consonants: st.inventory.consonants, vowels: st.inventory.vowels },
        phonotactics: st.phonotactics,
        paradigm: st.paradigm,
        syntax: st.syntax,
        changeSet: st.changeSet ? { rules: st.changeSet.rules } : st.changeSet,
        entries: st.entries,
    };
}
const slimText = (st) => JSON.stringify(plain(slim(st)));

const G = await import('../../js/engine/soundchange/generate.js?orig');
const D = await import('../../js/engine/lexicon/dialects.js');
const { derive } = await import('../../js/engine/rng.js');
const world = await import('../world.js');
const { createProject } = await import('../../js/engine/project.js');
const goldenSnap = GOLDEN ? JSON.parse(fs.readFileSync('scripts/fixtures/golden-changesets.json', 'utf8')) : null;
let goldenSame = 0, goldenDiff = 0;

// ---------------------------------------------------------------------------------------------------------------
// Chunks: phonemes and entries once per chunk
// ---------------------------------------------------------------------------------------------------------------
class Chunk {
    constructor() { this.ph = new Map(); this.phList = []; this.en = new Map(); this.enList = []; this.cases = []; this.size = 0; this.states = new Map(); }
    phAt(p) { const k = JSON.stringify(p); if (!this.ph.has(k)) { this.ph.set(k, this.phList.length); this.phList.push(p); } return this.ph.get(k); }
    pack(x) {
        if (Array.isArray(x)) return x.map((v) => this.pack(v));
        if (x && typeof x === 'object') {
            if (typeof x.ipa === 'string' && (x.type === 'C' || x.type === 'V') && x.f && typeof x.f === 'object') return { $ph: this.phAt(x) };
            const o = {};
            for (const [k, v] of Object.entries(x)) o[k] = this.pack(v);
            return o;
        }
        return x;
    }
    entryAt(e) {
        const p = this.pack(e);
        const k = JSON.stringify(p);
        if (!this.en.has(k)) { this.en.set(k, this.enList.length); this.enList.push(p); this.size += k.length; }
        return this.en.get(k);
    }
    /** A state, by its slim JSON text: the case index of its `$state`. */
    state(text) {
        if (this.states.has(text)) return this.states.get(text);
        const s = JSON.parse(text);
        const entries = s.entries.map((e) => this.entryAt(e));
        const rest = this.pack({ ...s, entries: undefined });
        delete rest.entries;
        const id = this.states.size;
        this.cases.push({ fn: '$state', args: [id, rest, entries], out: null });
        this.states.set(text, id);
        return id;
    }
}
let chunk = new Chunk();
let chunkNo = 0;
let total = 0;
const perFn = new Map();
fs.rmSync(OUT, { recursive: true, force: true });
fs.mkdirSync(OUT, { recursive: true });
function flush(force = false) {
    if (!chunk.cases.length || (!force && chunk.size < 80e6)) return;
    const file = path.join(OUT, `${String(chunkNo++).padStart(3, '0')}.json`);
    const cases = [{ fn: '$tables', args: [chunk.phList, chunk.enList], out: null }, ...chunk.cases];
    fs.writeFileSync(file, JSON.stringify({ module: 'generate', cases }));
    console.log(`  ${file}: ${chunk.cases.length} cases, ${chunk.enList.length} entries`);
    chunk = new Chunk();
}
function push(c) {
    chunk.cases.push(c);
    total += 1;
    perFn.set(c.fn, (perFn.get(c.fn) || 0) + 1);
}
/** A case on fresh streams: an rng is passed as its label; its next draw after the call is recorded. */
function run(fn, args, f) {
    try { return { fn, args, out: plain(f()) }; } catch (e) { return { fn, args, out: { $throw: e.message } }; }
}

// ---------------------------------------------------------------------------------------------------------------
// Every edge
// ---------------------------------------------------------------------------------------------------------------
const w = world.worldOf();
const families = Object.keys(w.configs).filter((k) => !k.startsWith('_') && (!ONLY || ONLY.has(k)));
const living = [];
const seenEdge = new Set();
let rerunDiffers = 0, mutated = 0;
const t0 = Date.now();
for (const fam of families) {
    const rootNode = w.byId.get(fam) || w.doc.languages.find((l) => l.uid === fam);
    if (!rootNode) continue;
    const tree = w.doc.languages.filter((l) => w.rootOf(l).id === rootNode.id);
    const project = GOLDEN
        ? createProject({ tree, names: tree.map((l) => l.name), config: { ...w.configs[fam], rootId: fam, presentYear: w.doc.config.presentYear }, sidecar: {}, borrowings: w.doc.borrowings || [] })
        : world.projectInWorld(rootNode.id);
    recording = EDGES;
    // (a --year run is only the living states: the recorded edges do not depend on the year, so they are not derived again)
    if (YEAR === undefined) for (const node of tree) {
        try { project.stateOf(node.id); } catch (e) { console.log(`  ${node.id}: ${e.message}`); }
        if (GOLDEN) {
            const cs = project.changeSetOf(node.id);
            if (cs && goldenSnap[fam]?.[node.id] != null) { if (cs.rules.map((x) => x.template).join(',') === goldenSnap[fam][node.id]) goldenSame += 1; else goldenDiff += 1; }
        }
    }
    recording = false;
    for (const node of tree) if (node.died == null && living.length < 400) living.push(node.id);
    // the recorded calls, re-run on fresh streams
    for (const r of recorded.splice(0)) {
        const key = `${r.label}|${JSON.stringify(r.edge)}|${r.stText.length}`;
        if (seenEdge.has(key)) continue;
        seenEdge.add(key);
        const sid = chunk.state(r.stText);
        const rng = derive(...r.label.split('\u0000'));
        const live = JSON.parse(r.stText);
        // the live state: the recorded one, as the call met it (phonemes and all), not a JSON copy
        const again = (() => { try { return JSON.stringify(plain(G.generateChangeSet(r.edge, r.st, rng, r.opts ?? {}))); } catch (e) { return `throw ${e.message}`; } })();
        if (again !== r.orig) rerunDiffers += 1;
        void live;
        if (r.mutated) mutated += 1;
        push({ fn: 'generateChangeSet', args: [r.edge, sid, r.label, r.opts], out: { cs: JSON.parse(r.orig), next: rng.next(), mutated: r.mutated } });
        flush();
    }
    console.log(`${fam}: ${total} cases so far, ${((Date.now() - t0) / 1000).toFixed(0)} s`);
}
console.log(`edges: ${perFn.get('generateChangeSet') || 0} recorded; re-run differs ${rerunDiffers}; calls that changed their state ${mutated}`);
if (GOLDEN) { console.log(`golden snapshot: ${goldenSame} edges match, ${goldenDiff} differ`); flush(true); process.exit(0); }

// ---------------------------------------------------------------------------------------------------------------
// candidateSequence, retime, rateWarning on living states; dialects
// ---------------------------------------------------------------------------------------------------------------
const g = derive('parity', 'generate', 'inputs');
const picks = g.sample(living, 48);
const cities = JSON.parse(fs.readFileSync('data/canon/cities.json', 'utf8')).cities.filter((c) => typeof c.lat === 'number' && typeof c.lon === 'number');
const OPTS = [
    {}, { idPrefix: 'p' }, { openSyllables: true }, { closedSyllables: true }, { openSyllables: true, closedSyllables: true },
    { consonantTarget: 12 }, { consonantTarget: 34, vowelTarget: 9 }, { vowelTarget: 3, typologyPull: 0 }, { typologyPull: 4, edgeFrom: 0 },
    { drift: { syncope: 4, apocope: 0, 'consonant-merger': 3, umlaut: 6, 'tonogenesis-voicing': 9 }, edgeFrom: -500 },
];
for (const [li, id] of picks.entries()) {
    let st;
    try { st = world.stateInWorld(id, YEAR); } catch (e) { console.log(`  ${id}: ${e.message}`); continue; }
    if (!st?.entries) continue;
    const sid = chunk.state(slimText(st));
    const opts = li < 12 ? OPTS : [OPTS[li % OPTS.length], OPTS[(li * 7 + 3) % OPTS.length]];
    for (const [k, o] of opts.entries()) {
        const parts = ['parity', 'generate', 'seq', id, k];
        const rng = derive(...parts);
        const c = run('candidateSequence', [sid, parts, o], () => G.candidateSequence(st, rng, o));
        c.out = { out: c.out, next: rng.next() };
        push(c);
    }
    // the whole changeset on a made-up edge from the living state (its own changeset's moves, every planner)
    for (let k = 0; k < (li < 16 ? 2 : 1); k++) {
        const from = 1765 + k * 40;
        const edge = { childId: `${id}-x${k}`, parentId: id, from, to: from + 150 + k * 900, rate: [1, 0.6, 1.7][k % 3],
            ruleKey: k ? `${id}-key` : undefined, keepIsolating: k === 1, contact: k ? { wear: 0.4, classifiers: 0.5, tone: 0.3 } : null,
            consonantTarget: k ? 18 : undefined, openSyllables: li % 5 === 0, drift: k ? { syncope: 2 } : undefined };
        const parts = ['parity', 'generate', 'cs', id, k];
        const rng = derive(...parts);
        const before = slimText(st);
        const c = run('generateChangeSet', [plain(edge), sid, parts.join('\u0000'), null], () => G.generateChangeSet(edge, st, rng));
        c.out = { cs: c.out, next: rng.next(), mutated: slimText(st) !== before };
        push(c);
    }
    const cs = st.changeSet;
    if (cs?.rules) {
        for (const [a, b] of [[cs.from, cs.to], [cs.from - 300, cs.to + 500], [cs.from + 10, cs.from + 10], [cs.from, undefined]]) {
            push(run('retime', [plain(cs), a, b === undefined ? '$undefined' : b], () => G.retime(cs, a, b)));
        }
        push(run('rateWarning', [plain(cs)], () => G.rateWarning(cs)));
        push(run('rateWarning', [plain({ ...cs, interval: 1000 })], () => G.rateWarning({ ...cs, interval: 1000 })));
        push(run('rateWarning', [plain({ ...cs, interval: 3 })], () => G.rateWarning({ ...cs, interval: 3 })));
    }
    // dialects
    for (const [k, count] of [8, 3, 20].entries()) {
        if (li >= 24 && k) continue;
        const seed = `parity-dialect-${id}-${k}`;
        const c = run('dialectChanges', [sid, seed, count], () => D.dialectChanges(st, seed, count));
        push(c);
        if (k) continue;
        const changes = D.dialectChanges(st, seed, count);
        for (const n of [2, 7, 40]) {
            const places = g.sample(cities, n).map((p) => ({ name: p.name, lat: p.lat, lon: p.lon }));
            const iso = run('isoglosses', [sid, seed, count, places, `${seed}-iso${n}`], () => D.isoglosses(changes, places, `${seed}-iso${n}`));
            push(iso);
            if (n !== 7) continue;
            const { lines, places: ps } = D.isoglosses(changes, places, `${seed}-iso${n}`);
            const words = g.sample(st.entries.filter((e) => e.form?.length), 30);
            for (const p of ps) {
                for (const e of words.slice(0, 10)) {
                    const ctx = e.id.length % 2 ? { rootId: e.id, rank: e.rank, domain: e.domain, pos: e.pos } : {};
                    push(run('localForm', [sid, seed, count, places, `${seed}-iso${n}`, chunk.pack(plain(e.form)), p.changes, ctx], () => {
                        const r = D.localForm(e.form, lines, p.changes, st, ctx);
                        return { form: chunk.pack(plain(r.form)), ipa: r.ipa };
                    }));
                }
            }
        }
    }
    flush();
}
push({ fn: 'EARTH_VOWELS', args: [], out: G.EARTH_VOWELS });
flush(true);
console.log([...perFn].map(([f, n]) => `${f} ${n}`).join(', '));
console.log(`${total} cases in ${chunkNo} files, ${((Date.now() - t0) / 1000).toFixed(0)} s`);
process.exit(0);
