/**
 * Parity export for js/engine/phonology/phonemes.js: node scripts/engine-parity/export-phonemes.mjs [out.json] [--lang <id>]
 * Synthetic lexicons (random words over random inventories), and with --lang a real language's lexicon (scripts/world.js).
 */
import { alike, phonemicConsonants } from '../../js/engine/phonology/phonemes.js';
import * as F from '../../js/engine/features.js';
import { derive } from '../../js/engine/rng.js';
import { run, write, plain, YEAR } from './plain.mjs';

const cases = [];
const g = derive('parity', 'phonemes', 'inputs');
const cons = [];
for (const place of F.PLACES) for (const manner of F.MANNERS) for (const voice of [false, true]) for (const lateral of [false, true]) {
    const c = F.consonant({ place, manner, voice, lateral, aspirated: g.bool(0.1), palatalised: g.bool(0.1), labialised: g.bool(0.05), long: g.bool(0.05) });
    if (!cons.some((x) => x.ipa === c.ipa)) cons.push(c);
}
const vows = [];
for (let h = 1; h <= 5; h++) for (let b = 1; b <= 3; b++) vows.push(F.vowel({ height: h, back: b, round: b === 3 }));
for (const a of cons) for (const b of cons) if (g.bool(0.25)) cases.push(run('alike', [a, b], alike));
cases.push(run('alike', [vows[0], cons[0]], alike));

for (let k = 0; k < 150; k++) {
    const C = g.sample(cons, g.int(6, 30)), V = g.sample(vows, g.int(3, 9));
    const entries = [];
    for (let i = 0; i < g.int(20, 400); i++) {
        const form = [];
        for (let j = 0; j < g.int(1, 8); j++) form.push(g.bool(0.55) ? g.pickWeighted(C, (x) => 1 + C.indexOf(x) % 4) : g.pick(V));
        entries.push(g.bool(0.03) ? { retired: true, form } : { form });
    }
    cases.push(run('phonemicConsonants', [entries], phonemicConsonants));
}
const li = process.argv.indexOf('--lang');
if (li > 0) {
    const { stateInWorld } = await import('../world.js');
    for (const id of process.argv[li + 1].split(',')) {
        const st = stateInWorld(id, YEAR);
        cases.push(run('phonemicConsonants', [st.entries.map((e) => (e.retired ? { retired: true, form: e.form } : { form: e.form }))], phonemicConsonants));
    }
}
write('phonemes', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
