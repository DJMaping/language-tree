/**
 * Parity export for js/engine/lexicon/swadesh.js, wider.js and relabel.js (three modules: swadesh, wider, relabel):
 *   node scripts/engine-parity/export-swadesh.mjs
 * Every table whole; conceptList at many sizes (default, 0, fractional, past the end); shownGloss over every
 * concept gloss and crafted strings (word boundaries, case, Unicode); readGloss over every name and others.
 */
import * as SW from '../../js/engine/lexicon/swadesh.js';
import * as WI from '../../js/engine/lexicon/wider.js';
import * as RL from '../../js/engine/lexicon/relabel.js';
import { derive } from '../../js/engine/rng.js';
import { run, write, plain } from './plain.mjs';

const g = derive('parity', 'swadesh', 'inputs');

// swadesh
{
    const cases = [];
    cases.push({ fn: 'table:POS', args: [], out: SW.POS });
    cases.push({ fn: 'table:SWADESH_207', args: [], out: SW.SWADESH_207 });
    cases.push({ fn: 'table:EXTENDED', args: [], out: SW.EXTENDED });
    cases.push({ fn: 'table:EVERYDAY', args: [], out: SW.EVERYDAY });
    cases.push({ fn: 'table:counts', args: [], out: [SW.SWADESH_COUNT, SW.EXTENDED_COUNT] });
    cases.push(run('conceptList', [], () => SW.conceptList()));
    for (const n of [0, 1, 100, 206, 207, 208, 300.7, 600, 760, 1000, 1400, 1832, 2000, 2379, 2380, 2381, 5000, -5, ...Array.from({ length: 40 }, () => g.int(0, 2600))]) {
        cases.push(run('conceptList', [n], SW.conceptList));
    }
    write('swadesh', cases);
}
// wider
{
    const cases = [];
    cases.push({ fn: 'table:WIDER', args: [], out: WI.WIDER });
    cases.push({ fn: 'table:WIDER_COLEX', args: [], out: WI.WIDER_COLEX });
    cases.push({ fn: 'table:WIDER_SHIFTS', args: [], out: WI.WIDER_SHIFTS });
    write('wider', cases);
}
// relabel
{
    const cases = [];
    cases.push({ fn: 'table:RELABEL', args: [], out: RL.RELABEL });
    cases.push({ fn: 'table:RELABELLED', args: [], out: [...RL.RELABELLED] });
    const glosses = [...new Set(SW.conceptList(5000).map((c) => c.gloss))];
    const keys = Object.keys(RL.RELABEL);
    const crafted = ['dog', 'dogs', 'hotdog', 'dog-house', 'little dog', 'Dog', 'DOG', 'dog_x', 'dog1', 'the cow and the bull', 'bullock', 'pig iron', 'guinea pig',
        'riceé', 'éwheat', 'wheat ', ' rice', '', 'chicken (hen)', 'horse,horse', 'sheep\u00a0goat', 'goat’s milk', 'dog\u0301', 'barley-water', 'cowcow', 'cow cow cow'];
    for (let k = 0; k < 300; k++) {
        const parts = [];
        for (let q = 0; q < g.int(1, 5); q++) parts.push(g.bool(0.5) ? g.pick(keys) : g.pick(glosses));
        crafted.push(parts.join(g.pick([' ', '-', '', ', ', '/', 'é', '_'])));
    }
    for (const x of [...glosses, ...crafted]) cases.push(run('shownGloss', [x], RL.shownGloss));
    for (const x of [...Object.values(RL.RELABEL), ...Object.values(RL.RELABEL).map((v) => v.toUpperCase()), 'farl', 'FARL', 'verr bull', 'Verr Bull', 'dog', 'nope', '', 'Taletana ', 'kenio']) {
        cases.push(run('readGloss', [x], RL.readGloss));
    }
    write('relabel', cases);
}
