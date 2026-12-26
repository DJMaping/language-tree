/**
 * Parity export for lexicon/academy.js, lexicon/court.js, calendar.js oldMonths, text/land-sayings.js and
 * text/lessons.js (engine/README.md), over the languages named, each as the app has it in 1765 with its loans.
 *
 *   node scripts/engine-parity/export-living.mjs aram ealdorii ...  -> target/engine-parity/living-<first>.json
 *   target/release/andah-engine parity living target/engine-parity/living-aram.json
 *
 * Court speech is also run on eight more family seeds, so every kind of court is met.
 */
import fs from 'node:fs';
import { plain, write } from './plain.mjs';
import { pack } from './pack.mjs';
import { stateInWorld } from '../world.js';
import { translate } from '../../js/engine/text/translate.js';
import { rulings, oneWordFor } from '../../js/engine/lexicon/academy.js';
import { courtSpeech, DOINGS } from '../../js/engine/lexicon/court.js';
import { oldMonths } from '../../js/engine/lexicon/calendar.js';
import { landSayings } from '../../js/engine/text/land-sayings.js';
import { lessons } from '../../js/engine/text/lessons.js';

const ids = process.argv.slice(2);
const env = JSON.parse(fs.readFileSync('data/canon/environment.json', 'utf8')).languages;
const cases = [];
for (const id of ids) {
    const st = stateInWorld(id, 1765);
    const rec = {};
    // what these modules read of an answer, and no more
    const say = (en) => {
        if (!rec[en]) {
            try { const r = plain(translate(st, en)); rec[en] = { missing: r.missing, sentences: r.sentences.map((s) => ({ spelling: s.spelling, ipa: s.ipa, gloss: s.gloss, words: s.words.map((w) => ({ spelling: w.spelling, gloss: w.gloss })) })) }; } catch (e) { rec[en] = { $throw: e.message }; }
        }
        if (rec[en].$throw) throw new Error(rec[en].$throw);
        return rec[en];
    };
    const said = new Set(st.entries.filter((e) => DOINGS.some(([g]) => g === e.gloss)).map((e) => e.id));
    const state = {
        entries: pack(plain(st.entries)), phonotactics: st.phonotactics, romanisation: st.romanisation, syntax: st.syntax, spellings: st.spellings ?? null,
        histories: [...(st.histories ?? [])].filter(([k]) => said.has(k)), categories: st.paradigm?.categories ?? null, consonants: st.inventory.consonants, vowels: st.inventory.vowels, say: rec,
    };
    const out = [];
    const add = (fn, args, v) => out.push({ fn, args: [id, ...args], out: plain(v) });
    for (const since of [1200, 1600]) add('rulings', [since], rulings(st, since).map((r) => [r.foreign.id, r.year, r.ruling, ...(r.entry ? [r.entry.id] : r.form ? [r.ipa, r.parts.map((p) => p.id), r.analogue] : [])]));
    const same = new Map();
    for (const e of st.entries) if (!e.loan && !e.retired && !e.paradigm && e.form?.length) same.set(e.ipa, [...(same.get(e.ipa) ?? []), e.gloss]);
    const twins = [...same.values()].filter((g) => new Set(g).size > 1).slice(0, 20);
    for (const g of [...twins, ['king', 'abolish'], ['sun', 'moon']]) { const r = oneWordFor(st, g); add('oneWordFor', [g], r && [r.ipa, r.entries.map((e) => e.id)]); }
    for (let k = 0; k < 9; k++) add('courtSpeech', [`fam/${k}`, id, 1765], courtSpeech(st, `fam/${k}`, id, 1765));
    for (let k = 0; k < 8; k++) add('oldMonths', [`fam/${k}`, k % 2 === 0], oldMonths(st, `fam/${k}`, { tropical: k % 2 === 0 }));
    for (const lands of [env[id] ?? {}, { coast: true, cold: true }, { dry: true }, { tropical: true, polar: true }, {}]) add('landSayings', [`${id}/s`, lands, 8], landSayings(say, `${id}/s`, lands));
    for (const seed of [id, 'b']) add('lessons', [seed], lessons(st, say, seed));
    cases.push({ fn: '$state', args: [id, plain(state)], out: null }, ...out);
}
write('living', cases, `target/engine-parity/living-${ids[0]}.json`);
