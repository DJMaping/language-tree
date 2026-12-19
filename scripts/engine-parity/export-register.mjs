/**
 * Parity export for js/engine/lexicon/register.js (engine/README.md):
 *
 *   node --max-old-space-size=8000 scripts/engine-parity/export-register.mjs [--lang a,b,...]
 *
 * On the real families of the languages given (recorded through projrec.mjs): the colloquial register of every
 * language in each family (several seeds and limits; the rng's next two draws after each), the formal register,
 * dialectVariants for every language (several `held` and `limit`), and formatRegisters.
 */
import fs from 'node:fs';
import * as G from '../../js/engine/lexicon/register.js';
import { derive } from '../../js/engine/rng.js';
import { plain } from './plain.mjs';
import { Recorder } from './projrec.mjs';
import { projectInWorld } from '../world.js';

const li = process.argv.indexOf('--lang');
const LANGS = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'old-dahen', 'marame', 'hyian', 'duhmi', 'lycroan', 'trian', 'anymnan', 'mylanese', 'pifanobi', 'standard-dahen', 'pelugrotoan'];
const R = new Recorder();
const cases = [];
const after = (rng) => [rng.gaussian(0, 1), rng.next()];
const seen = new Set();
for (const lang of LANGS) {
    const raw = projectInWorld(lang);
    const proj = R.record(raw);
    const pid = proj.pid;
    const ids = Object.keys(raw.serialise().edges || {}).map((k) => raw.nodeOf(k)?.id).filter(Boolean);
    for (const id of new Set([lang, ...ids])) {
        if (seen.has(id)) continue;
        seen.add(id);
        const st = proj.stateOf(id);
        if (!st) continue;
        const key = R.key(st);
        for (const [k, limit] of [400, 400, 120, 2000].entries()) {
            const parts = ['parity', 'register', id, k];
            const rng = derive(...parts);
            const out = G.colloquialForms(st, rng, k === 0 ? {} : { limit });
            cases.push({ fn: 'colloquialForms', args: [key, parts, k === 0 ? {} : { limit }], out: { forms: plain(out), after: after(rng) } });
            if (k === 1) {
                const formal = G.formalRegister(st);
                cases.push({ fn: 'formalRegister', args: [key], out: plain(formal) });
                cases.push({ fn: 'formatRegisters', args: [key, parts, {}], out: G.formatRegisters(G.colloquialForms(st, derive(...parts), { limit }), formal) });
                cases.push({ fn: 'formatRegisters', args: [key, parts, { limit: 3 }], out: G.formatRegisters([], formal.slice(0, 2), { limit: 3 }) });
            }
        }
        for (const [held, limit] of [[2, 300], [undefined, undefined], [1, 800], [5, 150], [0, 50]]) {
            const opts = { ...(held !== undefined ? { held } : {}), ...(limit !== undefined ? { limit } : {}) };
            let out;
            try { out = plain(G.dialectVariants(proj, id, opts)); } catch (e) { out = { $throw: e.message }; }
            cases.push({ fn: 'dialectVariants', args: [pid, id, opts], out });
        }
    }
}
cases.push({ fn: 'formatRegisters', args: [null, null, {}], out: G.formatRegisters([], []) });
const all = [R.dump(), ...cases];
const file = 'target/engine-parity/register.json';
fs.mkdirSync('target/engine-parity', { recursive: true });
fs.writeFileSync(file, JSON.stringify({ module: 'register', cases: all }));
const nz = (fn, f) => cases.filter((c) => c.fn === fn && f(c.out)).length;
console.log(`register: ${all.length} cases -> ${file} (${(fs.statSync(file).size / 1e6).toFixed(0)} MB, ${R.states.length} states); colloquial non-empty ${nz('colloquialForms', (o) => o.forms.length)}, formal ${nz('formalRegister', (o) => o.length)}, dialects ${nz('dialectVariants', (o) => o?.variants?.length)}`);
