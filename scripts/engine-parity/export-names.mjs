/**
 * Parity export for js/engine/lexicon/names.js (engine/README.md):
 *
 *   node --max-old-space-size=8000 scripts/engine-parity/export-names.mjs [--lang a,b,...]
 *
 * On the real families of the languages given (scripts/world.js projectInWorld, recorded through projrec.mjs):
 * every name kind generated at every stage of each lineage, names coined at each ancestor and carried down to the
 * leaf (coinAt, pathChangeSets, coiningState), wearName on real forms, and scoreName / identifyLanguage on the
 * canon city names, the made names and random strings. Each case that takes an rng records the next two draws
 * after it (`gaussian(0,1)`, `next()`).
 */
import fs from 'node:fs';
import * as N from '../../js/engine/lexicon/names.js';
import { derive } from '../../js/engine/rng.js';
import { plain } from './plain.mjs';
import { Recorder } from './projrec.mjs';
import { projectInWorld } from '../world.js';

const li = process.argv.indexOf('--lang');
const LANGS = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'old-dahen', 'marame', 'hyian', 'duhmi'];
const R = new Recorder();
const cases = [];
const g = derive('parity', 'names', 'inputs');
const after = (rng) => [rng.gaussian(0, 1), rng.next()];
const nameOut = (n) => (n ? { ...plain(n), form: R.form(n.form) } : null);
const KINDS = ['settlement', 'river', 'mountain', 'region', 'person', undefined, 'nonsense'];

const cities = JSON.parse(fs.readFileSync('data/canon/cities.json', 'utf8')).cities.map((c) => c.name);
const texts = [...g.sample(cities, 250), 'Zayliabao', '', 'ÀÉÎõü', "Qa'ʼtá", 'xX-ŋ 9 ÷ß', '𝒜bc', 'aaaa', 'kʰa'];

for (const lang of LANGS) {
    const proj = R.record(projectInWorld(lang));
    const pid = proj.pid;
    // the lineage, root first
    const chain = [];
    for (let n = proj.nodeOf(lang); n; n = n.parentId ? proj.nodeOf(n.parentId) : null) chain.unshift(n);
    const target = proj.stateOf(lang);
    for (const anc of chain) {
        // pathChangeSets and coiningState
        const pcs = N.pathChangeSets(proj, anc.id, lang);
        cases.push({ fn: 'pathChangeSets', args: [pid, anc.id, lang], out: pcs.map((cs) => [cs.childId, cs.rules.map((r) => r.id)]) });
        const cst = N.coiningState(proj, anc.id, lang);
        cases.push({ fn: 'coiningState', args: [pid, anc.id, lang], out: R.key(cst) });
        if (!cst) continue;
        // names generated at that stage
        for (const [k, kind] of KINDS.entries()) {
            for (let rep = 0; rep < 4; rep++) {
                const parts = ['parity', 'names', lang, anc.id, k, rep];
                const rng = derive(...parts);
                const opts = { ...(kind ? { kind } : {}), ...(rep === 3 ? { order: 'head-modifier' } : {}) };
                const n = N.generateName(cst, rng, opts);
                cases.push({ fn: 'generateName', args: [R.key(cst), parts, opts], out: { name: nameOut(n), after: after(rng) } });
            }
            const parts = ['parity', 'names', 'many', lang, anc.id, k];
            const rng = derive(...parts);
            const opts = { count: k === 0 ? 40 : 12, ...(kind ? { kind } : {}) };
            const ns = N.generateNames(cst, rng, opts);
            cases.push({ fn: 'generateNames', args: [R.key(cst), parts, opts], out: { names: ns.map(nameOut), after: after(rng) } });
            for (const nm of ns.slice(0, 4)) texts.push(nm.spelling);
        }
        // coinAt: coined here, carried to the leaf
        for (let rep = 0; rep < 12; rep++) {
            const parts = ['parity', 'names', 'coin', lang, anc.id, rep];
            const rng = derive(...parts);
            const opts = { kind: KINDS[rep % 5] };
            let out;
            try {
                const c = N.coinAt(proj, lang, anc.id, rng, opts);
                out = { name: c ? { ...plain(c), form: R.form(c.form) } : null, after: after(rng) };
            } catch (e) { out = { $throw: e.message }; }
            cases.push({ fn: 'coinAt', args: [pid, lang, anc.id, parts, opts], out });
        }
    }
    // wearName on real forms
    const ws = g.sample(target.entries.filter((e) => e.form?.length), 600);
    cases.push({ fn: 'wearName', args: [ws.map((e) => R.form(e.form))], out: ws.map((e) => R.form(N.wearName(e.form))) });
    // reading names back
    for (const t of texts) cases.push({ fn: 'scoreName', args: [t, R.key(target)], out: { ...plain(N.scoreName(t, target)), segments: R.form(N.scoreName(t, target).segments) } });
    const ids = chain.map((n) => n.id);
    for (const t of texts.slice(0, 80)) {
        const r = N.identifyLanguage(t, proj, [...ids, 'no-such-language']);
        cases.push({ fn: 'identifyLanguage', args: [t, pid, [...ids, 'no-such-language']], out: { ...plain(r), ranked: r.ranked.map((x) => ({ ...plain(x), segments: R.form(x.segments) })) } });
    }
}
cases.push({ fn: 'NAME_SOURCES', args: [], out: plain(N.NAME_SOURCES) });

const all = [R.dump(), ...cases];
fs.mkdirSync('target/engine-parity', { recursive: true });
const file = 'target/engine-parity/names.json';
fs.writeFileSync(file, JSON.stringify({ module: 'names', cases: all }));
console.log(`names: ${all.length} cases -> ${file} (${(fs.statSync(file).size / 1e6).toFixed(0)} MB, ${R.states.length} states)`);
