/**
 * Parity export for js/engine/project.js (engine/README.md): every language of the chart derived as the app derives
 * it (scripts/world.js), with the changeset cache stubbed out so every edge and contact is worked out.
 *
 *   node --max-old-space-size=24000 scripts/engine-parity/export-project.mjs [--fam a,b,...] [--mode full|donor]
 *        [--years 3] [--dump id,id@year,...|all] [--out file]
 *   cargo run -p andah-engine --release -- parity project target/engine-parity/project.json
 *
 * Families are lang-config keys, worked in the order given (default: smallest first). `--mode donor` builds each
 * family as world.js builds a donor (no foreign contact); `full` (default) as the app does, its donors asked of the
 * world. The calls are made in one world, in the order written, and the Rust replays them in that order: a contact
 * whose donor is already being worked out is skipped (project.js contactEvent), so the order is part of the input.
 *
 * Cases, in call order:
 *   state [fam, id, year|null]   project.stateOf(id) (year null) or project.lineageAtYear(id, year): the state as
 *                                JSON.stringify(plain(state)) hashed whole and per top-level key ({h, n, keys})
 *   cs    [fam, id]              project.changeSetOf(id), whole
 *   targets [fam, id]            project.targetsOf(id), whole
 *   edge  [fam, childId]         every generateChangeSet edge the call before it made, whole, in call order
 * `--dump` writes the named states' full text to target/engine-parity/project-dump/<id>@<year|end>.json, which the
 * Rust side diffs path by path when the hashes differ.
 */
import module from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { plain } from './plain.mjs';

const argv = process.argv.slice(2);
const arg = (k, d) => { const i = argv.indexOf(k); return i >= 0 ? argv[i + 1] : d; };
const MODE = arg('--mode', 'full');
const YEARS = Number(arg('--years', '3'));
const DUMP = arg('--dump', '') ? new Set(arg('--dump', '').split(',')) : new Set();
const OUT = arg('--out', 'target/engine-parity/project.json');
const DUMP_DIR = 'target/engine-parity/project-dump';

// --- the changeset cache stubbed, and every generateChangeSet edge recorded ---------------------------------------
const edges = [];
globalThis.__projectEdge = (edge) => edges.push(plain(edge));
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
        let code = `import * as M from ${JSON.stringify(base + '?orig')};\n`;
        for (const f of fns) {
            code += f === 'generateChangeSet'
                ? `export function ${f}(...a) { globalThis.__projectEdge(a[0]); return M.${f}(...a); }\n`
                : `export function ${f}(...a) { return M.${f}(...a); }\n`;
        }
        for (const c of consts) code += `export const ${c} = M.${c};\n`;
        return { format: 'module', source: code, shortCircuit: true };
    },
});

const { createProject } = await import('../../js/engine/project.js');
const { worldOf, familyInputs, projectInWorld } = await import('../world.js');

/** Two FNV-1a words over the UTF-16 units, and the length (the Rust computes the same). */
function hash(text) {
    let h1 = 0x811c9dc5, h2 = 0x01000193;
    for (let i = 0; i < text.length; i++) {
        const c = text.charCodeAt(i);
        h1 = Math.imul(h1 ^ c, 16777619) >>> 0;
        h2 = Math.imul(h2 ^ c, 2246822519) >>> 0;
    }
    return `${h1.toString(36)}.${h2.toString(36)}`;
}

const w = worldOf();
const rootOfKey = (key) => {
    const n = w.byId.get(key) || w.doc.languages.find((l) => l.uid === key);
    return n ? w.rootOf(n) : null;
};
const keys = Object.keys(w.configs).filter((k) => !k.startsWith('_') && rootOfKey(k));
const sizeOf = (k) => w.doc.languages.filter((l) => w.rootOf(l).id === rootOfKey(k).id).length;
const fams = arg('--fam', '') ? arg('--fam', '').split(',') : [...keys].sort((a, b) => sizeOf(a) - sizeOf(b) || (a < b ? -1 : 1));

function donorProject(key) {
    const rootNode = rootOfKey(key);
    const tree = w.doc.languages.filter((l) => w.rootOf(l).id === rootNode.id);
    return createProject({
        tree, names: tree.map((l) => l.name),
        config: { ...w.configs[key], rootId: rootNode.id, presentYear: w.doc.config.presentYear },
        borrowings: w.doc.borrowings || [],
        ...familyInputs(key),
        resolveExternal: null, cachedEdges: {}, cachedEvents: null,
    });
}

const cases = [];
const flushEdges = (fam) => { for (const e of edges.splice(0)) cases.push({ fn: 'edge', args: [fam, e.childId], out: e }); };
fs.mkdirSync(DUMP_DIR, { recursive: true });
function record(fam, id, year, st) {
    const p = plain(st);
    const text = JSON.stringify(p);
    const keys = {};
    for (const [k, v] of Object.entries(p)) { const t = JSON.stringify(v); keys[k] = `${hash(t)}.${t.length}`; }
    cases.push({ fn: 'state', args: [fam, id, year], out: { h: hash(text), n: text.length, keys } });
    const tag = `${id}@${year ?? 'end'}`;
    if (DUMP.has('all') || DUMP.has(id) || DUMP.has(tag)) fs.writeFileSync(path.join(DUMP_DIR, `${tag}.json`), text);
}

const t0 = Date.now();
for (const fam of fams) {
    const root = rootOfKey(fam);
    const project = MODE === 'donor' ? donorProject(fam) : projectInWorld(root.id);
    const tree = w.doc.languages.filter((l) => w.rootOf(l).id === root.id);
    for (const l of tree) {
        const st = project.stateOf(l.id);
        flushEdges(fam);
        record(fam, l.id, null, st);
        cases.push({ fn: 'cs', args: [fam, l.id], out: plain(project.changeSetOf(l.id)) });
        cases.push({ fn: 'targets', args: [fam, l.id], out: plain(project.targetsOf(l.id)) });
        const cs = st.changeSet;
        if (cs && YEARS > 0) {
            for (let k = 1; k <= YEARS; k++) {
                const y = Math.round(l.born + k * (cs.to - l.born) / (YEARS + 1));
                const at = project.lineageAtYear(l.id, y);
                flushEdges(fam);
                record(fam, l.id, y, at);
            }
        }
    }
    console.log(`${fam}: ${tree.length} languages, ${((Date.now() - t0) / 1000).toFixed(0)} s`);
}
fs.mkdirSync(path.dirname(OUT), { recursive: true });
fs.writeFileSync(OUT, JSON.stringify({ module: 'project', mode: MODE, years: YEARS, families: fams, cases }));
console.log(`project: ${cases.length} cases -> ${OUT}`);
