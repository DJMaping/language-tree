/**
 * Andah's sign languages (DJ, 19 Dec 2026): `npm run signs`.
 *
 * Writes data/sim/signs/<id>.json for each language, index.json,
 * comparison.json (the same forty meanings across all of them, with the
 * cognate and similarity matrices and iconicity by age) and lineage.json (the
 * school lineages, every date a proposal). The generator is
 * js/engine/sign/generate.js; this script only gathers its inputs from what
 * the app already holds, and reads no spoken-language derivation:
 *
 *   spoken words (for mouthings and initialised signs)  data/views.json, data/lastnu.json
 *   each national script in 1765                        data/scripts.json + the script history
 *   states, populations, capitals                       data/canon/*.json
 *
 * Sign languages are not derived from the spoken ones; the spoken words are
 * read only to show mouthings and to initialise some signs from a letter.
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildSignLanguages } from '../js/engine/sign/generate.js';
import { NATIONS, SPEC } from '../js/engine/sign/languages.js';
import { CONCEPTS } from '../js/engine/sign/concepts.js';
import { scriptOf } from '../js/engine/script/use.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));
const OUT = path.join(root, 'data/sim/signs');
const YEAR = 1776;               // config.presentYear
const SCRIPT_YEAR = 1765;        // the year the app shows scripts in
const SEED = 'andah-signs';

const doc = read('data/languages.json');
const atlas = read('data/canon/people-atlas-languages.json');
const currencies = read('data/canon/currencies.json').countries;
const colonial = read('data/canon/colonial-ties.json').pairs;
const cities = read('data/canon/cities-by-state.json').states;
const views = read('data/views.json');
const lastnu = read('data/lastnu.json').language;
const scripts = read('data/scripts.json');
scripts.history = read('data/history/script-history.json');
const by = new Map(doc.languages.map((l) => [l.id, l]));
const parentOf = (id) => by.get(id)?.parentId;

// ── spoken words, for mouthings ───────────────────────────────────────────
const spoken = {};
for (const n of NATIONS) {
    if (!n.spoken) continue;
    spoken[n.spoken] = {};
    if (n.spoken === 'lastnu') {
        for (const c of CONCEPTS) { const e = lastnu.entries.find((x) => x.gloss === c.gloss); if (e) spoken.lastnu[c.key] = e.ipa; }
    } else {
        const lang = views.languages[n.spoken];
        for (const c of CONCEPTS) { const i = views.glosses.indexOf(c.gloss); const w = i >= 0 ? lang.words[i] : null; if (w && typeof w === 'string') spoken[n.spoken][c.key] = w; }
    }
}

// ── each script in outline ────────────────────────────────────────────────
const consonantsOf = (id) => (views.languages[id]?.phonemes || []).filter((p) => !/^[aeiouɨəɛɔɪʊɐɜɯøyæɑ]/.test(p) && !/[\u02e5-\u02e9]/.test(p));
const scriptSummary = {};
const freq = {};
for (const n of NATIONS) {
    if (!n.spoken) continue;
    const r = scriptOf(scripts, n.spoken, SCRIPT_YEAR, parentOf);
    if (!r) continue;
    const st = r.stage;
    let letters = [];
    if (st.type === 'alphabet' || st.type === 'abjad' || st.type === 'abugida') {
        const seen = new Set();
        for (const s of st.signs) {
            const v = s.value;
            if (!v?.sound || !['C', 'V'].includes(v.kind) || seen.has(v.sound)) continue;
            seen.add(v.sound); letters.push({ key: v.sound, kind: v.kind, glyph: s.path });
        }
    } else if (st.type === 'hieroglyphic') {
        const byId = new Map(st.signs.map((s) => [s.id, s]));
        for (const [k, sid] of Object.entries(st.consonantSigns || {})) { const s = byId.get(sid); if (s) letters.push({ key: k, kind: 'C', glyph: s.path }); }
    } else letters = consonantsOf(n.spoken).map((k) => ({ key: k, kind: 'C', glyph: null }));
    scriptSummary[n.spoken] = {
        type: st.type, stage: st.id, name: st.name, direction: st.direction, letters, via: r.via, reason: r.reason,
        ...(st.type === 'abugida' ? { vowelMarks: Object.keys(st.marks || {}).map((key) => ({ key })), inherent: st.inherent ?? null } : {}),
    };
    // letter frequency in the spoken words, to share the easy handshapes out
    const counts = {};
    const words = n.spoken === 'lastnu' ? lastnu.entries.slice(0, 600).map((e) => e.ipa) : (views.languages[n.spoken]?.words || []).filter((w) => typeof w === 'string');
    const keys = letters.map((l) => l.key).sort((a, b) => b.length - a.length);
    for (const w of words) { let i = 0; const x = w.replace(/[\u02e5-\u02e9\u02d0\u02d1\u02c8\u02cc.]/g, ''); while (i < x.length) { const k = keys.find((key) => x.startsWith(key, i)); if (k) { counts[k] = (counts[k] || 0) + 1; i += k.length; } else i += 1; } }
    freq[n.spoken] = counts;
}

// ── facts: states, capitals, estimated signers (all proposals) ────────────
const DEAF_PER_PERSON = 0.0007;   // about 7 in 10,000 are born or become deaf early (an Earth-like estimate)
const facts = {};
const sumPop = (states) => states.reduce((s, k) => s + (atlas.states[k]?.pop1765 || 0), 0);
const powersOf = (power) => colonial.filter((p) => p[1] === power).map((p) => p[0]);
for (const n of NATIONS) {
    const f = { schoolReach: [] };
    if (n.nation && atlas.states[n.nation]) {
        const st = atlas.states[n.nation];
        f.country = n.nation; f.continent = st.c; f.pop1765 = st.pop1765; f.capital = currencies[n.nation]?.capital ?? null;
        f.deafSignersEstimate = Math.round(st.pop1765 * 1e6 * DEAF_PER_PERSON * 0.8);
        f.cities = (cities[n.nation]?.cities || []).slice(0, 6);
    }
    facts[n.id] = f;
}
facts['estijan-sl'].schoolReach = powersOf('Estijan');
facts['emaran-sl'].schoolReach = powersOf('Emara');
facts['lurvani-sign'].village = { state: 'Tvecoca', continent: atlas.states.Tvecoca.c, pop1765: atlas.states.Tvecoca.pop1765, place: (cities.Tvecoca?.cities || ['Lurvani'])[0] };
facts['lurvani-sign'].country = 'Tvecoca'; facts['lurvani-sign'].continent = atlas.states.Tvecoca.c; facts['lurvani-sign'].capital = facts['lurvani-sign'].village.place;
facts['lurvani-sign'].pop1765 = atlas.states.Tvecoca.pop1765;
facts['lurvani-sign'].deafSignersEstimate = Math.round(atlas.states.Tvecoca.pop1765 * 1e6 * 0.025);
facts['lurvani-sign'].allSignersEstimate = Math.round(atlas.states.Tvecoca.pop1765 * 1e6 * 0.9);
const lastnuLang = atlas.langs.find((l) => l.name === 'Lastnu');
facts['lastnu-sl'].states = lastnuLang.states;
facts['lastnu-sl'].pop1765 = +sumPop(lastnuLang.states).toFixed(2);
facts['lastnu-sl'].deafSignersEstimate = Math.round(sumPop(lastnuLang.states) * 1e6 * DEAF_PER_PERSON * 0.8);
facts['lastnu-sl'].l2Estimate = 'used between nations: the working language of Deaf congresses, schools and the federation, as Lastnu is of the hearing';

const result = buildSignLanguages({ spec: SPEC, nations: NATIONS, seed: SEED, year: YEAR, spoken, scripts: scriptSummary, freq, facts });

// ── lineage ────────────────────────────────────────────────────────────────
const nameOf = (id) => NATIONS.find((n) => n.id === id)?.name ?? (id === 'old-shabiran-sign' ? 'Old Shabiran Sign (before the school)' : id);
const lineage = { proposed: true, note: 'Every date and link is a proposal for DJ to change. Dates follow Earth\u2019s Deaf-school history minus 250 years (docs in js/engine/sign/languages.js).', nodes: [], edges: [] };
for (const id of Object.keys(SPEC)) {
    const sp = SPEC[id];
    lineage.nodes.push({ id, name: nameOf(id), year: sp.origin.year, kind: id === 'old-shabiran-sign' ? 'ancestor' : (NATIONS.find((n) => n.id === id)?.kind ?? 'national'), note: sp.origin.note, proposed: true });
    if (sp.origin.type === 'descends') lineage.edges.push({ from: sp.origin.from, to: id, year: sp.origin.year, weight: 1 - sp.origin.local, type: 'descends', proposed: true });
    if (sp.origin.type === 'merges') for (const s of sp.origin.from) lineage.edges.push({ from: s.id, to: id, year: sp.origin.year, weight: s.weight, type: sp.origin.koine ? 'koine' : 'merges', proposed: true });
}
for (const n of NATIONS) if (n.id !== 'lastnu-sl' && SPEC[n.id].lastnuInfluence > 0) lineage.edges.push({ from: 'lastnu-sl', to: n.id, year: 1725, weight: SPEC[n.id].lastnuInfluence, type: 'borrowing', proposed: true });

// ── write ──────────────────────────────────────────────────────────────────
fs.mkdirSync(OUT, { recursive: true });
const write = (name, obj) => fs.writeFileSync(path.join(OUT, name), JSON.stringify(obj));
const meta = { _sources: result.sources, _note: 'Every nation choice, date, link, population estimate and village is a proposal for DJ. Sign languages are not derived from the spoken language around them.', year: YEAR, seed: SEED };
for (const [id, l] of Object.entries(result.languages)) write(`${id}.json`, { ...meta, ...l });
write('comparison.json', { ...meta, ...result.comparison });
write('lineage.json', { ...meta, ...lineage });
write('index.json', {
    ...meta, generatedFor: 'DJ, 19 Dec 2026',
    languages: Object.values(result.languages).map((l) => ({ id: l.id, name: l.name, kind: l.kind, nation: l.nation, capital: l.capital ?? null, spokenLanguage: l.spokenLanguage, script: scriptSummary[l.spokenLanguage]?.type ?? null, handed: l.handed, stats: l.stats })),
    files: ['comparison.json', 'lineage.json'],
});
console.log(`Wrote ${Object.keys(result.languages).length} sign languages to data/sim/signs/`);
for (const l of Object.values(result.languages)) console.log(`  ${l.name.padEnd(28)} iconicity ${l.stats.iconicity}, two-handed ${l.stats.twoHanded}, unmarked ${l.stats.unmarkedHandshapes}, mouthed ${l.stats.mouthed}, borrowed ${l.stats.borrowed}, initialised ${l.stats.initialised}`);
console.log('cognates:'); for (const a of result.comparison.ids) console.log(' ', a.padEnd(16), result.comparison.ids.map((b) => String(Math.round(result.comparison.cognate[a][b] * 100)).padStart(4)).join(''));
console.log('iconicity by age:', JSON.stringify(result.comparison.byAge));
