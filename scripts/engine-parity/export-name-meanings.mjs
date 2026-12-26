/**
 * Parity export for js/engine/text/name-meanings.js: node scripts/engine-parity/export-name-meanings.mjs [out.json] [--lang a,b]
 * Real languages (scripts/world.js): every canon city read in the language (places.js readName, as the view does),
 * and names made of the language's own words of place (whole, clipped, a sound changed, a linking sound, an English
 * word put into the language's own, too many words), each through nameMeaning and meaningText (the language's own
 * order and both orders). Entries go packed (pack.mjs); a piece's entry is written as its index in the lexicon.
 */
import fs from 'node:fs';
import { nameMeaning, meaningText } from '../../js/engine/text/name-meanings.js';
import { readerJson, readerFrom, readName } from '../../js/engine/text/places.js';
import { derive } from '../../js/engine/rng.js';
import { run, write, plain, YEAR } from './plain.mjs';
import { Phonemes, pack } from './pack.mjs';

const li = process.argv.indexOf('--lang');
const langs = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'dorimian', 'sakernlesi', 'ukhdari', 'threch', 'old-dahen', 'verstian', 'ayrean'];
const { stateInWorld } = await import('../world.js');
const cities = JSON.parse(fs.readFileSync('data/canon/cities.json', 'utf8')).cities.map((c) => c.name);
const PLACEY = ['hill', 'mountain', 'river', 'lake', 'sea', 'bay', 'island', 'stone', 'rock', 'field', 'forest', 'town', 'village', 'city', 'bridge', 'gate', 'tower',
    'white', 'black', 'red', 'green', 'big', 'small', 'old', 'new', 'high', 'long', 'cold', 'holy', 'north', 'south', 'east', 'west', 'sun', 'moon', 'tree', 'wolf', 'king', 'god',
    'mouth', 'head', 'water', 'land', 'harbour', 'spring', 'well', 'valley', 'oak', 'eagle', 'horse', 'golden', 'iron', 'deep', 'dark', 'bright', 'first', 'middle'];
const cases = [];
let names = 0;
for (const id of langs) {
    const st = stateInWorld(id, YEAR);
    const g = derive('parity', 'name-meanings', id);
    const reader = readerFrom(readerJson(st));
    const table = new Phonemes();
    const entries = plain(st.entries);
    const packed = pack(entries, table);
    const parts = [];
    for (const c of cities) parts.push(readName(c, reader).parts);
    const placey = st.entries.filter((e) => ['n', 'adj'].includes(e.pos) && PLACEY.includes(e.gloss.replace(/\s*\(.*\)$/, '')) && e.form?.length >= 2);
    const any = st.entries.filter((e) => e.form?.length >= 2);
    const sounds = [...st.inventory.consonants, ...st.inventory.vowels];
    for (let i = 0; i < 1500; i++) {
        const ps = [];
        for (let w = 0; w < g.int(1, 3); w++) {
            const form = [];
            for (let k = 0; k < g.int(1, 4); k++) {
                const e = g.bool(0.85) && placey.length ? g.pick(placey) : g.pick(any);
                let f = e.form.slice();
                if (g.bool(0.3)) f = f.slice(0, g.int(2, f.length));
                if (g.bool(0.2)) f[g.int(0, f.length - 1)] = g.pick(sounds);
                form.push(...f);
                if (g.bool(0.2)) form.push(g.pick(st.inventory.vowels));
            }
            if (g.bool(0.08)) ps.push({ text: 'New', form, foreign: [], translated: g.pick(['new', 'port', '']) });
            else ps.push({ text: `w${w}`, form, foreign: [] });
        }
        if (g.bool(0.03)) ps.push({ text: 'empty', form: [], foreign: [] });
        parts.push(ps);
    }
    if (true) parts.push([], [{ text: 'x', form: [], foreign: [] }]);
    names += parts.length;
    const slim = parts.map((ps) => ps.map((p) => ({ text: p.text, form: table.form(plain(p.form)), ...(p.translated !== undefined ? { translated: p.translated } : {}) })));
    const syntax = plain(st.syntax);
    cases.push(run('nameMeanings', [packed, syntax, slim], (pk, syn, all) => {
        const es = pk.entries.map((e) => (Array.isArray(e.form) ? { ...e, form: e.form.map((x) => pk.phonemes[x]) } : e));
        const state = { entries: es, syntax: syn };
        return all.map((ps) => {
            const m = nameMeaning(ps.map((p) => ({ ...p, form: p.form.map((x) => pk.phonemes[x]) })), state);
            if (!m) return null;
            return {
                pieces: m.pieces.map((x) => (x.entry ? { ...x, entry: es.indexOf(x.entry) } : x)), score: m.score, covered: m.covered,
                text: meaningText(m, state), nadj: meaningText(m, { syntax: { adjective: 'NAdj' } }), none: meaningText(m, {}),
            };
        });
    }));
}
write('name-meanings', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
console.log(`${names} names`);
