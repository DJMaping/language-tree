/**
 * Parity export for js/engine/lexicon/therapy.js: node scripts/engine-parity/export-therapy.mjs [--lang a,b]
 * planTherapy on real states as project.js calls it (the older words, the wider ones apart), past and present
 * (thorough, pileup), at several budgets, and on the states with their forms collapsed (one phoneme, or the first
 * vowel dropped) so that clashes are many; planWiderTherapy on the whole lexicons the same way; the next draw after each; formatTherapy of each result; the constants.
 */
import * as T from '../../js/engine/lexicon/therapy.js';
import { derive } from '../../js/engine/rng.js';
import { write, plain, YEAR } from './plain.mjs';
import { stateInWorld } from '../world.js';

const li = process.argv.indexOf('--lang');
const langs = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'trian', 'old-dahen', 'marame', 'anymnan', 'hyian', 'mylanese', 'pifanobi', 'duhmi'];
const g = derive('parity', 'therapy', 'inputs');
const cases = [{ fn: 'table:constants', args: [], out: { CLOSED_POS: [...T.CLOSED_POS], REPAIR_THRESHOLD: T.REPAIR_THRESHOLD } }];
for (const id of langs) {
    const st = stateInWorld(id, YEAR);
    const variants = {
        real: st.entries,
        short: st.entries.map((e) => ({ ...e, form: e.form.slice(0, 2) })),
        one: st.entries.map((e) => ({ ...e, form: e.form.slice(-1) })),
    };
    for (const [name, all] of Object.entries(variants)) {
        const older = all.filter((e) => !e.wider), wider = all.filter((e) => e.wider);
        const runs = [];
        for (let k = 0; k < 8; k++) {
            const present = k % 2 === 1;
            const o = { year: g.pick([undefined, 1765, g.int(-2000, 1700)]), thorough: present, wider: present ? wider : [], pileup: present };
            if (k >= 4) o.budget = g.pick([0, 0.01, 0.12, 0.5, 1]);
            if (k === 6) { o.thorough = true; o.pileup = false; }
            if (k === 7) { o.thorough = false; o.pileup = true; }
            const rng = derive('parity', 'therapy', id, name, k);
            const ev = T.planTherapy(older, rng, o);
            runs.push({ o: { ...o, wider: o.wider.length > 0 }, out: { events: ev, next: rng.next(), log: T.formatTherapy(ev) } });
        }
        cases.push({ fn: 'planTherapy', args: plain([id, name, older, wider, runs.map((r) => r.o)]), out: plain(runs.map((r) => r.out)) });
        // the wider words' clashes (planWiderTherapy), over the whole lexicon as project.js calls it
        const wruns = [];
        for (let k = 0; k < 4; k++) {
            const o = { year: g.pick([undefined, 1765, g.int(-2000, 1700)]) };
            if (k >= 2) o.budget = g.pick([0, 0.05, 0.12, 0.5]);
            const rng = derive('parity', 'therapy-wider', id, name, k);
            const ev = T.planWiderTherapy(all, rng, o);
            wruns.push({ o, out: { events: ev, next: rng.next() } });
        }
        cases.push({ fn: 'planWiderTherapy', args: plain([id, name, all, wruns.map((r) => r.o)]), out: plain(wruns.map((r) => r.out)) });
    }
    // too few words
    cases.push({ fn: 'planTherapy', args: plain([id, 'tiny', st.entries.slice(0, 1), [], [{ wider: false }]]), out: plain([{ events: T.planTherapy(st.entries.slice(0, 1), derive('parity', 'therapy', id, 'tiny', 0), {}), next: derive('parity', 'therapy', id, 'tiny', 0).next(), log: [] }]) });
}
write('therapy', cases);
