/**
 * Parity export for js/engine/lexicon/toponyms.js (engine/README.md):
 *
 *   node --max-old-space-size=8000 scripts/engine-parity/export-toponyms.mjs [--lang a,b,...]
 *
 * On the real families of the languages given (recorded through projrec.mjs): the archaic name layer of every
 * language with a lineage (several seeds, counts and kind lists; the rng's next two draws after each), each
 * name's description and the layer's CLI block, carryForward of real words from every ancestor (with and without
 * wear and phonotactics), analyseOpacity of made-up names, lineageOf and STRATA.
 */
import fs from 'node:fs';
import * as T from '../../js/engine/lexicon/toponyms.js';
import { derive } from '../../js/engine/rng.js';
import { plain } from './plain.mjs';
import { Recorder } from './projrec.mjs';
import { projectInWorld } from '../world.js';

const li = process.argv.indexOf('--lang');
const LANGS = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'old-dahen', 'marame', 'hyian', 'duhmi', 'lycroan', 'trian', 'standard-dahen'];
const R = new Recorder();
const cases = [];
const g = derive('parity', 'toponyms', 'inputs');
const after = (rng) => [rng.gaussian(0, 1), rng.next()];
const nameJson = (n) => ({ ...plain(n), form: R.form(n.form), elements: n.elements.map((e) => ({ ...e, form: R.form(e.form) })) });
for (const lang of LANGS) {
    const raw = projectInWorld(lang);
    const proj = R.record(raw);
    const pid = proj.pid;
    const ids = [...new Set([lang, ...Object.keys(raw.serialise().edges || {}).map((k) => raw.nodeOf(k)?.id).filter(Boolean)])];
    for (const id of ids.slice(0, 6)) {
        const chain = T.lineageOf(proj, id);
        cases.push({ fn: 'lineageOf', args: [pid, id], out: chain.map((n) => n.id) });
        for (const [k, opts] of [{}, { count: 30 }, { count: 8, kinds: ['river', 'person'] }, { count: 6, kinds: ['town', 'mountain'] }].entries()) {
            const parts = ['parity', 'toponyms', id, k];
            const rng = derive(...parts);
            let out;
            try {
                const names = T.coinArchaicLayer(proj, id, rng, opts);
                out = { names: names.map(nameJson), describe: names.map(T.describeName), layer: T.formatNameLayer(names), after: after(rng) };
            } catch (e) { out = { $throw: e.message }; }
            cases.push({ fn: 'coinArchaicLayer', args: [pid, id, parts, opts], out });
        }
        // words carried down from each ancestor
        const target = proj.stateOf(id);
        for (const anc of chain) {
            const ast = proj.stateOf(anc.id);
            if (!ast) continue;
            const words = g.sample(ast.entries.filter((e) => e.form?.length), 25);
            for (const [k, w] of words.entries()) {
                const opts = { rootId: `c:${w.id}`, ...(k % 3 ? { phonotactics: ast.phonotactics } : {}), wear: k % 2 === 0 };
                let out;
                try { const c = T.carryForward(proj, w.form, anc.id, id, opts); out = { ...plain(c), form: R.form(c.form) }; } catch (e) { out = { $throw: e.message }; }
                cases.push({ fn: 'carryForward', args: [pid, R.form(w.form), anc.id, id, { ...opts, phonotactics: opts.phonotactics ? true : undefined }], out });
            }
            // a made-up name of two of its words, read against the target
            const els = words.slice(0, 2).map((e) => ({ id: e.id, gloss: e.gloss, form: e.form }));
            const ipa = k2ipa(target, g);
            const out = plain(T.analyseOpacity(proj, { ipa, elements: els }, anc.id, id));
            cases.push({ fn: 'analyseOpacity', args: [pid, { ipa, elements: els.map((e) => ({ ...e, form: R.form(e.form) })) }, anc.id, id], out });
            // recoverable elements whose word is gone (renamed, or a gloss the target retired or restricted)
            const gone = target.entries.filter((e) => e.retiredGloss || e.restrictedFrom).map((e) => e.retiredGloss || e.restrictedFrom);
            const ipa2 = els.map((e) => T.carryForward(proj, e.form, anc.id, id, { phonotactics: ast.phonotactics }).ipa).join();
            for (const [k, els2] of [els.map((e, i) => ({ ...e, gloss: i ? e.gloss : 'zz ' + e.gloss })), els.map((e) => ({ ...e, gloss: gone.length ? gone[g.int(0, gone.length - 1)] : e.gloss })), els].entries()) {
                const out2 = plain(T.analyseOpacity(proj, { ipa: ipa2, elements: els2 }, anc.id, id));
                cases.push({ fn: 'analyseOpacity', args: [pid, { ipa: ipa2, elements: els2.map((e) => ({ ...e, form: R.form(e.form) })) }, anc.id, id], out: out2 });
            }
        }
    }
}
function k2ipa(st, g) { const e = st.entries[g.int(0, st.entries.length - 1)]; return e.ipa + (g.bool(0.5) ? st.entries[g.int(0, st.entries.length - 1)].ipa : ''); }
cases.push({ fn: 'STRATA', args: [], out: plain(T.STRATA) });
cases.push({ fn: 'formatNameLayer', args: [[]], out: T.formatNameLayer([]) });
const all = [R.dump(), ...cases];
const file = 'target/engine-parity/toponyms.json';
fs.writeFileSync(file, JSON.stringify({ module: 'toponyms', cases: all }));
const layers = cases.filter((c) => c.fn === 'coinArchaicLayer' && c.out.names);
const readings = {};
for (const c of layers) for (const n of c.out.names) readings[n.opacity?.reading] = (readings[n.opacity?.reading] || 0) + 1;
const rd = {}; for (const c of cases) if (c.fn === 'analyseOpacity' && c.out) rd[c.out.reading] = (rd[c.out.reading] || 0) + 1;
console.log('opacity readings', JSON.stringify(rd));
console.log(`toponyms: ${all.length} cases -> ${file} (${(fs.statSync(file).size / 1e6).toFixed(0)} MB, ${R.states.length} states); names ${JSON.stringify(readings)}`);
