/**
 * Parity export for js/engine/contact/pidgin.js: node scripts/engine-parity/export-pidgin.mjs
 * then: cargo run -p andah-engine --release -- parity pidgin target/engine-parity/pidgin.json
 *
 * makePidgin on every proposed port (data/sim/pidgins/ports.json, inputs as sim/node/extract-pidgin-inputs.mjs
 * wrote them from the world's states), and on 400 variants of them drawn on fixed seeds: other seeds, weights,
 * hosts, spans (jargon, stable, expanded), two to six inputs mixed across ports, word orders and adpositions
 * changed, words and codas taken away. quality and romanise over every sound; CONCEPTS and GROUPS whole.
 */
import fs from 'node:fs';
import * as P from '../../js/engine/contact/pidgin.js';
import { derive } from '../../js/engine/rng.js';
import { write } from './plain.mjs';

const ports = JSON.parse(fs.readFileSync('data/sim/pidgins/ports.json', 'utf8')).ports;
const langs = [];
const specs = [];
for (const p of ports) {
    const inputs = p.inputs.map((i) => {
        const lang = JSON.parse(fs.readFileSync(`data/sim/pidgins/inputs/${i.id}@${p.year}.json`, 'utf8'));
        langs.push(lang);
        return { lang, weight: i.weight, host: i.host };
    });
    specs.push({ id: p.id, name: p.name, seed: 'andah-pidgins', from: p.from, until: p.until, inputs });
}
const cases = [
    { fn: 'table:CONCEPTS', args: [], out: P.CONCEPTS },
    { fn: 'table:GROUPS', args: [], out: P.GROUPS },
];
const sounds = [...new Set(langs.flatMap((l) => Object.keys(l.segments)))].sort();
cases.push({ fn: 'quality', args: [sounds], out: sounds.map(P.quality) });
const segLists = langs.flatMap((l) => l.words.map((w) => w.segs));
cases.push({ fn: 'romanise', args: [segLists], out: segLists.map(P.romanise) });
for (const s of specs) cases.push({ fn: 'makePidgin', args: [s], out: JSON.parse(JSON.stringify(P.makePidgin(s))) });

const g = derive('parity', 'pidgin', 'variants');
const ORDERS = ['SOV', 'SVO', 'VSO', 'VOS', 'OVS', 'OSV', 'free', null];
for (let v = 0; v < 400; v++) {
    const n = g.int(2, 6);
    const pool = g.bool(0.5) ? specs[g.int(0, specs.length - 1)].inputs.map((i) => i.lang) : langs;
    const chosen = g.sample(pool, n);
    if (chosen.length < 2) chosen.push(...g.sample(langs, 2));
    const hostAt = g.bool(0.85) ? g.int(0, chosen.length - 1) : -1;
    const inputs = chosen.map((l, k) => {
        let lang = l;
        if (g.bool(0.3)) {
            lang = JSON.parse(JSON.stringify(l));
            lang.id = `${l.id}-v${v}-${k}`;
            if (g.bool(0.5)) lang.syntax = { ...lang.syntax, order: g.pick(ORDERS) };
            if (g.bool(0.3)) lang.syntax = { ...lang.syntax, adposition: g.pick(['postposition', 'preposition', null]) };
            if (g.bool(0.3)) lang.syntax = { ...lang.syntax, adjective: g.pick(['AdjN', 'NAdj']), demonstrative: g.pick(['DemN', 'NDem']) };
            if (g.bool(0.3)) lang.codas = g.bool(0.5) ? [] : g.sample(Object.keys(lang.segments), 6);
            if (g.bool(0.3)) lang.onsetMax = g.int(0, 3);
            if (g.bool(0.4)) lang.words = lang.words.filter(() => g.bool(0.6));
        }
        return { lang, weight: g.bool(0.2) ? g.int(1, 50) : Math.round(g.float(0.1, 40) * 1000) / 1000, host: k === hostAt };
    });
    const from = g.int(-1500, 1600);
    const until = from + g.pick([20, 60, 99, 100, 180, 249, 250, 400, 700]);
    const spec = { id: `variant-${v}`, name: g.bool(0.9) ? `Variant ${v}` : undefined, seed: g.pick(['andah-pidgins', `seed-${v}`]), from, until, inputs };
    cases.push({ fn: 'makePidgin', args: [JSON.parse(JSON.stringify(spec))], out: JSON.parse(JSON.stringify(P.makePidgin(spec))) });
}
write('pidgin', cases);
