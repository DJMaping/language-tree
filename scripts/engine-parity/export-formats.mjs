/**
 * Parity export for js/engine/export/formats.js (engine/README.md):
 *   node --max-old-space-size=10000 scripts/engine-parity/export-formats.mjs   (about 2 min)
 *
 * writes target/engine-parity/formats.json: real language states (scripts/world.js, derived exactly as the app
 * does: protos, stages, branches, a frozen orthography, Lastnu), each once as `$state` (plain JSON), then every
 * export of it under several options, compared as text (the .pgd and zip bytes as hex). And zip on made-up files.
 */
import module from 'node:module';
import { plain, write, YEAR } from './plain.mjs';

// the changeset cache (scripts/cs-cache.js) neither read nor written: nothing under data/ is touched
module.registerHooks({
    load(url, ctx, next) {
        if (!url.endsWith('/scripts/cs-cache.js')) return next(url, ctx);
        return { format: 'module', shortCircuit: true, source: `import path from 'node:path';
export const CS_DIR = path.join(process.cwd(), 'target', 'engine-parity', 'no-cache');
export function readFamilyCache() { return { edges: {}, events: {} }; }
export function mergeFamilyCache() {}` };
    },
});
const { stateInWorld } = await import('../world.js');
const FM = await import('../../js/engine/export/formats.js');

const LANGS = YEAR !== undefined
    // a state at a year carries thousands of loans, and every export of it is in the file: a few languages fit one JSON string
    ? ['casan', 'old-dahen', 'qefih', 'lastnu']
    : ['casan', 'old-dahen', 'proto-dahen-kino', 'lastnu', 'proto-alzuria-ayuman', 'western-alzurian', 'qefih', 'hujan', 'lycroan',
    'jathuan', 'kovasi-misosn', 'iarevan', 'tyrnotean'];
const hex = (u8) => Buffer.from(u8).toString('hex');
const cases = [];
const push = (fn, args, f) => { let out; try { out = f(); } catch (e) { out = { $throw: e.message }; } cases.push({ fn, args, out }); };
/**
 * A state with what the real ones here lack: loans, replaced words (some displaced by a shift), the edge's
 * replacements and meaning shifts, and speakers' levellings and grammaticalisations (one undated).
 */
function enriched(st, n) {
    const entries = st.entries.map((e, i) => {
        if (e.paradigm) return e;
        if (i % 7 === n) return { ...e, loan: { from: `donor-${i % 3}`, year: 400 + i, kind: i % 2 ? 'loan' : 'superstrate' } };
        if (i % 11 === n) return { ...e, replaced: { of: 'r0001', strategy: i % 2 ? 'neighbour' : 'compound', year: 900 + i }, formerGloss: `old ${e.gloss}, "quoted"` };
        if (i % 13 === n) return { ...e, retired: true };
        return e;
    });
    const cs = st.changeSet ? {
        ...st.changeSet,
        replacements: Array.from({ length: 15 }, (_, i) => ({ year: 100 * i, meaning: `m${i}`, strategy: i % 2 ? 'loan' : 'neighbour', ...(i % 3 ? {} : { shift: { type: 'metaphor', from: `f${i}` } }) })),
        shifts: Array.from({ length: 14 }, (_, i) => ({ year: 50 * i, fromGloss: `a${i}`, toGloss: `b${i}`, type: 'narrowing', attested: 'English deer' })),
    } : st.changeSet;
    return {
        ...st, entries, changeSet: cs,
        levellings: [{ year: 700, note: 'levelled' }, { year: null, note: 'undated' }, { year: 300, note: 'early' }],
        grammaticalisations: [{ year: 300, note: 'same year as one levelling' }, { note: 'no year' }],
    };
}
const states = [];
for (const id of LANGS) {
    let st;
    try { st = stateInWorld(id, YEAR); } catch (e) { console.log(`${id}: ${e.message}`); continue; }
    if (st) states.push([id, st]);
}
for (const [i, id] of [[0, 'casan'], [7, 'hujan'], [3, 'lastnu']]) { const s = states.find(([x]) => x === id); if (s) states.push([`${id}+`, enriched(s[1], i % 7)]); }
let k = 0;
for (const [id, st] of states) {
    cases.push({ fn: '$state', args: [k, plain(st)], out: null });
    push('lexiconCsv', [k, {}], () => FM.lexiconCsv(st));
    push('lexiconCsv', [k, { includeArchaic: true }], () => FM.lexiconCsv(st, { includeArchaic: true }));
    push('polyglotXml', [k, {}], () => FM.polyglotXml(st));
    push('polyglotXml', [k, { name: 'Tést & <Name>' }], () => FM.polyglotXml(st, { name: 'Tést & <Name>' }));
    push('polyglotPgd', [k, {}], () => hex(FM.polyglotPgd(st)));
    push('grammarSketch', [k, {}], () => FM.grammarSketch(st).split('\n'));
    push('grammarSketch', [k, { name: 'X', lineage: ['Proto-A', 'Old A', id], lexiconLimit: 7 }], () => FM.grammarSketch(st, { name: 'X', lineage: ['Proto-A', 'Old A', id], lexiconLimit: 7 }).split('\n'));
    push('grammarSketch', [k, { lineage: [], lexiconLimit: -5 }], () => FM.grammarSketch(st, { lineage: [], lexiconLimit: -5 }).split('\n'));
    push('stageJson', [k, {}], () => FM.stageJson(st));
    console.log(`${id}: orthographyFrozen ${!!st.orthographyFrozen}, changeSet ${!!st.changeSet}, loans ${st.entries.filter((e) => e.loan).length}`);
    k += 1;
}
for (const files of [{}, { 'a.txt': '' }, { 'PGDictionary.xml': '<x>ü€😀</x>' }, { 'b.txt': 'one', '2': 'two', 'a/c.txt': 'three\nfour', '1': '' }, { 'big.txt': 'z'.repeat(70000) }]) {
    push('zip', [files], () => hex(FM.zip(files)));
}
write('formats', cases);
