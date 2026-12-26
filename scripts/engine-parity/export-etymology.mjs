/**
 * Parity export for js/engine/lexicon/etymology.js: node scripts/engine-parity/export-etymology.mjs [out.json] [--lang a,b]
 * Real histories (scripts/world.js) for the readers; pushStep chains over real forms with every rule shape callers pass.
 */
import * as E from '../../js/engine/lexicon/etymology.js';
import { parseWord } from '../../js/engine/features.js';
import { derive } from '../../js/engine/rng.js';
import { run, write, plain, YEAR } from './plain.mjs';
import { stateInWorld } from '../world.js';

const li = process.argv.indexOf('--lang');
const langs = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'old-dahen'];
const g = derive('parity', 'etymology', 'inputs');
const cases = [];
const states = langs.map((id) => stateInWorld(id, YEAR));

const clone = (h) => JSON.parse(JSON.stringify(h));
for (const st of states) {
    const hs = [...st.histories.values()];
    const pick = g.sample(hs, 400);
    const names = {};
    for (const h of hs.slice(0, 50)) for (const s of h.steps) if (g.bool(0.5)) names[s.stageId] = g.bool(0.8) ? `Stage ${s.stageId.length}` : '';
    for (const h of pick) {
        cases.push(run('currentForm', [h], E.currentForm));
        cases.push(run('byStage', [h], E.byStage));
        cases.push(run('formatChain', [h, g.bool(0.5) ? { stageNames: names } : { stageNames: names, arrow: ' > ' }], E.formatChain));
        cases.push(run('formatDerivation', [h, { stageNames: g.bool(0.3) ? {} : names }], E.formatDerivation));
        cases.push(run('forkHistory', [h], E.forkHistory));
    }
    // pushStep chains
    const forms = st.entries.filter((e) => e.form?.length).map((e) => e.form);
    for (let k = 0; k < 300; k++) {
        const f0 = g.pick(forms);
        const h = E.newHistory(`r${k}`, f0, g.pick(['proto-x', 'old-x', 'x']));
        cases.push({ fn: 'newHistory', args: plain([`r${k}`, f0, h.protoStage]), out: plain(h) });
        let cur = f0;
        for (let s = 0; s < g.int(1, 6); s++) {
            const next = g.bool(0.3) ? cur : g.pick(forms);
            const rule = { id: `rule-${s}`, stageId: g.pick(['old-x', 'x', 'y']) };
            if (g.bool(0.8)) rule.year = g.int(-3000, 1800);
            if (g.bool(0.6)) rule.label = g.pick(['raising', 'apocope', 'a > e', '']);
            if (g.bool(0.4)) rule.template = g.pick(['tpl-a', 'tpl-b']);
            if (g.bool(0.5)) rule.category = g.pick(['vowel', 'lenition', 'other']);
            const applied = g.bool(0.85);
            const before = clone(h);
            E.pushStep(h, rule, cur, next, applied);
            cases.push({ fn: 'pushStep', args: plain([before, rule, cur, next, applied]), out: plain(h) });
            if (applied) cur = next;
        }
    }
    // cognate rows and false friends
    const ents = st.entries.filter((e) => !e.paradigm);
    for (let k = 0; k < 100; k++) {
        const reflexes = Array.from({ length: g.int(0, 5) }, () => {
            const e = g.pick(ents);
            const r = { stageId: g.pick(['a', 'b', 'c']) };
            if (g.bool(0.7)) r.form = g.bool(0.1) ? null : e.ipa;
            if (g.bool(0.5)) r.laws = g.bool(0.2) ? [] : ['r1', 'r2'].slice(0, g.int(1, 2));
            return r;
        });
        cases.push(run('cognateRow', [`r${k}`, g.pick(ents).gloss, g.pick(ents).ipa, reflexes], E.cognateRow));
    }
    for (let k = 0; k < 60; k++) {
        const rows = () => g.sample(ents, g.int(0, 80)).map((e) => ({ rootId: g.bool(0.5) ? e.id : `r${g.int(0, 30)}`, form: g.bool(0.9) ? e.ipa : null, gloss: g.bool(0.7) ? e.gloss : g.pick(ents).gloss }));
        cases.push(run('falseFriends', [rows(), rows()], E.falseFriends));
    }
}
write('etymology', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
