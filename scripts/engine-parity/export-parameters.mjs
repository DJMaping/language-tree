/**
 * Parity export for js/engine/syntax/parameters.js: node scripts/engine-parity/export-parameters.mjs [out.json] [--lang a,b]
 * The tables; generateSyntax on many seeds, case counts and configs (declared, partial, isolating), with the stream's
 * next draw after it; and coherence, describeSyntax, formatSyntax, orderOf and stiffen on real languages' syntax
 * (scripts/world.js), generated ones and mutated ones ('mixed', the older order kept, no dominant order).
 */
import * as P from '../../js/engine/syntax/parameters.js';
import { derive } from '../../js/engine/rng.js';
import { run, write, YEAR } from './plain.mjs';

const cases = [];
cases.push(run('BASIC_ORDERS', [], () => Object.entries(P.BASIC_ORDERS)));
cases.push(run('CORRELATES', [], () => Object.entries(P.CORRELATES)));
cases.push(run('FREEDOM', [], () => Object.entries(P.FREEDOM)));
cases.push(run('AFFIXAL', [], () => [...P.AFFIXAL]));
cases.push(run('NEGATION', [], () => Object.entries(P.NEGATION)));
cases.push(run('QUESTION', [], () => Object.entries(P.QUESTION)));
cases.push(run('PRAGMATIC_ALTERNATIVES', [], () => Object.entries(P.PRAGMATIC_ALTERNATIVES)));
for (const k of Object.keys(P.CORRELATES)) for (const hf of [true, false]) cases.push(run('harmonicP', [k, hf], (key, h) => P.harmonicP(P.CORRELATES[key], h)));

const g = derive('parity', 'parameters', 'inputs');
const syntaxes = [];
const gen = (seed, mc, config) => { const rng = derive(...seed); const s = P.generateSyntax(rng, { morphologyCases: mc, config }); return { syntax: s, after: rng.next() }; };
const pickSome = (o) => Object.fromEntries(Object.entries(o).filter(() => g.bool(0.3)));
for (let i = 0; i < 3000; i++) {
    const seed = ['parity', 'syntax', String(i)];
    const mc = g.pick([0, 0, 1, 2, 3, 4, 5, 6, 12]);
    let config = {};
    const r = g.next();
    if (r < 0.15) config = { morphology: { type: 'isolating' } };
    else if (r < 0.25) config = { morphology: { type: 'fusional' } };
    else if (r < 0.45) {
        const full = {
            order: g.pick(Object.keys(P.BASIC_ORDERS)), freedom: g.pick(['free', 'flexible', 'rigid', '']),
            negation: g.pick([...Object.keys(P.NEGATION), '']), polar: g.pick([...Object.keys(P.QUESTION), '']),
            adposition: g.pick(['postposition', 'preposition', 'mixed', '']), adjective: g.pick(['AdjN', 'NAdj', '']),
            numeral: g.pick(['NumN', 'NNum', '']), demonstrative: g.pick(['DemN', 'NDem', '']), relative: 'RelN', manner: '',
        };
        config = { syntax: pickSome(full), morphology: g.bool(0.3) ? { type: 'isolating' } : undefined };
    } else if (r < 0.5) config = { syntax: null };
    const c = run('generateSyntax', [seed, mc, config], gen);
    cases.push(c);
    syntaxes.push(c.out.syntax);
}
// real languages
const li = process.argv.indexOf('--lang');
const langs = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'rterrider', 'sakernlesi', 'dorimian', 'ayrean', 'mintarchesee', 'threch', 'old-dahen', 'verstian', 'ocunese', 'tabber', 'paasseh', 'lastnu'];
const { stateInWorld } = await import('../world.js');
for (const id of langs) { const s = stateInWorld(id, YEAR)?.syntax; if (s) syntaxes.push(JSON.parse(JSON.stringify(s))); }
// mutated
const base = syntaxes.slice();
for (let i = 0; i < 2000; i++) {
    const s = JSON.parse(JSON.stringify(g.pick(base)));
    for (const [k, spec] of Object.entries(P.CORRELATES)) {
        if (g.bool(0.3)) s[k] = g.pick([spec.ov, spec.vo, 'mixed', 'mixed', 'odd']);
        if (s[k] === 'mixed' && g.bool(0.7)) s[`${k}Was`] = g.pick([spec.ov, spec.vo, null]);
    }
    if (g.bool(0.2)) s.order = g.pick([...Object.keys(P.BASIC_ORDERS), 'XYZ']);
    if (g.bool(0.2)) s.headFinal = !s.headFinal;
    if (g.bool(0.2)) s.dominant = !s.dominant;
    if (g.bool(0.2)) s.freedom = g.pick(['free', 'flexible', 'rigid', 'loose']);
    if (g.bool(0.2)) s.negation = g.pick([...Object.keys(P.NEGATION), 'none']);
    if (g.bool(0.2)) s.polar = g.pick([...Object.keys(P.QUESTION), 'none']);
    if (g.bool(0.2)) s.numeral = g.pick(['NumN', 'NNum', '', 'mixed']);
    if (g.bool(0.2)) s.demonstrative = g.pick(['DemN', 'NDem', '', 'mixed']);
    syntaxes.push(s);
}
for (const s of [null, ...syntaxes]) {
    cases.push(run('coherence', [s], P.coherence));
    cases.push(run('describeSyntax', [s], P.describeSyntax));
    cases.push(run('formatSyntax', [s], P.formatSyntax));
}
const KEYS = [...Object.keys(P.CORRELATES), 'order', 'numeral', 'demonstrative', 'freedom', 'nothing'];
for (const s of [null, ...syntaxes]) cases.push(run('orderOf', [s, KEYS], (x, ks) => ks.map((k) => P.orderOf(x, k) ?? null)));
for (const f of ['free', 'flexible', 'rigid', 'loose', '']) for (const st of [undefined, -3, -2, -1, 0, 1, 2, 3, 0.5, 1.5, -0.5]) cases.push(run('stiffen', [f, st ?? null], (a, b) => (b == null ? P.stiffen(a) : P.stiffen(a, b)) ?? null));
write('parameters', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
