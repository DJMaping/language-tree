// Read-only: derives each language spoken at a proposed trade-pidgin port (data/sim/pidgins/ports.json) with the
// word engine as the app does, at the port's middle year, and writes the small input the pidgin maker reads
// (engine/src/contact/pidgin.rs) to data/sim/pidgins/inputs/<id>@<year>.json. Changes nothing else.
//   node --max-old-space-size=12000 sim/node/extract-pidgin-inputs.mjs [--only id@year,...]
import fs from 'node:fs';
import { stateInWorld } from '../../scripts/world.js';
import { PIDGIN_CONCEPTS as CONCEPTS } from '../../js/rust.js';

const OUT = 'data/sim/pidgins/inputs';
const ports = JSON.parse(fs.readFileSync('data/sim/pidgins/ports.json', 'utf8')).ports;
const oi = process.argv.indexOf('--only');
const only = oi > 0 ? new Set(process.argv[oi + 1].split(',')) : null;
fs.mkdirSync(OUT, { recursive: true });

/** One language's state as the pidgin maker reads it. */
export function pidginInput(st, meta) {
    const segments = {};
    const add = (p) => {
        if (!p || segments[p.ipa]) return;
        const f = p.f || {};
        segments[p.ipa] = p.type === 'V'
            ? { type: 'V', height: f.height ?? 3, back: f.back ?? 2, round: !!f.round }
            : { type: 'C', place: f.place ?? 'alveolar', manner: f.manner ?? 'stop', voice: !!f.voice, lateral: !!f.lateral,
                marked: ['aspirated', 'glottalised', 'palatalised', 'labialised', 'long'].filter((k) => f[k]).length };
    };
    for (const p of st.inventory.consonants) add(p);
    for (const p of st.inventory.vowels) add(p);
    const byGloss = new Map();
    for (const e of st.entries) {
        if (e.retired || e.paradigm || !e.gloss || !e.form?.length) continue;
        if (!byGloss.has(e.gloss)) byGloss.set(e.gloss, []);
        byGloss.get(e.gloss).push(e);
    }
    const words = [];
    for (const g of CONCEPTS) {
        const c = (byGloss.get(g) || []).slice().sort((a, b) => (b.core ? 1 : 0) - (a.core ? 1 : 0) || (a.rank ?? 1e9) - (b.rank ?? 1e9))[0];
        if (!c) continue;
        for (const p of c.form) add(p);
        words.push({ gloss: g, pos: c.pos ?? 'x', domain: c.domain ?? 'other', segs: c.form.map((p) => p.ipa) });
    }
    const pt = st.phonotactics || {};
    const syn = st.syntax || {};
    return {
        id: meta.id, name: meta.name, family: meta.family, year: meta.year,
        segments,
        codas: pt.coda?.max === 0 ? [] : (pt.coda?.allowed || []),
        onsetMax: pt.onset?.max ?? 1,
        syntax: Object.fromEntries(['order', 'adjective', 'demonstrative', 'adposition', 'genitive'].map((k) => [k, syn[k] ?? null])),
        words,
    };
}

for (const p of ports) {
    for (const i of p.inputs) {
        const key = `${i.id}@${p.year}`;
        if (only && !only.has(key)) continue;
        const file = `${OUT}/${key}.json`;
        if (!only && fs.existsSync(file)) continue;
        const t = Date.now();
        const st = stateInWorld(i.id, p.year);
        if (!st) { console.error('no state', key); continue; }
        const out = pidginInput(st, { id: i.id, name: i.name, family: i.family, year: p.year });
        fs.writeFileSync(file, JSON.stringify(out));
        console.error(key, out.words.length, 'words', Object.keys(out.segments).length, 'sounds', ((Date.now() - t) / 1000).toFixed(0) + 's');
    }
}
