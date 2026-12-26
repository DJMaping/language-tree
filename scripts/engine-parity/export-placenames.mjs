/**
 * Parity export for js/engine/lexicon/placenames.js (engine/README.md):
 *
 *   node --max-old-space-size=8000 scripts/engine-parity/export-placenames.mjs
 *
 * As scripts/build-placenames.js makes them: countries named in their official language (recorded through
 * projrec.mjs), founders from lexicon/people.js (recorded per stage), the canon towns taken first and `taken` carried
 * from country to country, homelands before the colonies that copy their names (transfers). Each makePlaceNames
 * also at other counts, without founders, and named like another tradition; namingHabit on every stage with several
 * seeds and primaries; englishName on every canon town and every made name; and NFKD over every code point (the
 * Rust uses the unicode-normalization crate there; Node 24 is Unicode 17), both alone and as englishName's
 * per-letter pipeline.
 */
import fs from 'node:fs';
import * as P from '../../js/engine/lexicon/placenames.js';
import { namingCustoms, makePeople } from '../../js/engine/lexicon/people.js';
import { derive } from '../../js/engine/rng.js';
import { plain } from './plain.mjs';
import { Recorder } from './projrec.mjs';
import { projectInWorld, stateInWorld } from '../world.js';

const R = new Recorder();
const cases = [];
const after = (rng) => [rng.gaussian(0, 1), rng.next()];
const gaz = JSON.parse(fs.readFileSync('data/gazetteer.json', 'utf8'));
const REAL = JSON.parse(fs.readFileSync('data/real-toponymy.json', 'utf8'));
const configs = JSON.parse(fs.readFileSync('data/lang-config.json', 'utf8'));
const doc = JSON.parse(fs.readFileSync('data/languages.json', 'utf8'));
const SETTLERS = JSON.parse(fs.readFileSync('data/settlers.json', 'utf8'));
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (id) => { let n = byId.get(id); while (n?.parentId && byId.has(n.parentId)) n = byId.get(n.parentId); return n; };

const taken = new Map();
for (const s of Object.values(gaz.states)) for (const c of s.cities || []) taken.set(String(c.name).toLowerCase(), 'canon');
cases.push({ fn: '$real', args: [REAL, [...taken]], out: null });

const madeIn = new Map();
const transfersFor = (country) => {
    const col = SETTLERS.colonies[country];
    const rates = col && REAL.transfers?.[col.rates];
    if (!rates) return null;
    const sources = Object.entries(col.origins).filter(([nation]) => gaz.states[nation]).map(([nation, weight]) => {
        const home = gaz.states[nation];
        const hl = (home.official || []).find((id) => byId.has(id) && id !== 'lastnu');
        return { nation, weight,
            canon: (home.cities || []).map((c) => ({ name: String(c.name).replace(/\s*\(.*\)\s*$/, ''), ipa: (hl && c.read?.[hl]?.ipa) || '' })),
            made: (madeIn.get(nation) || []).filter((r) => !['again', 'saint', 'person', 'transfer'].includes(r.shape) && !r.sameAs && !r.alsoIn && !r.name.includes('('))
                .map((r) => ({ name: r.name, english: r.english, ipa: r.ipa, rank: r.rank, meaning: r.meaning })) };
    });
    return { ...rates, sources, ownCanon: new Set((gaz.states[country].cities || []).map((c) => String(c.name).toLowerCase())) };
};

const COUNTRIES = [['Taval', 400], ['Emara', 300], ['Lycroa', 300], ['Dahe', 200], ['Estijan', 200], ['Anymna', 150],
    ['Aetintio', 250], ['Andsaudare', 250], ['Aplasia', 250]];
const englishIn = new Set();
let nfkdBad = 0;
for (const [country, count] of COUNTRIES) {
    const st = gaz.states[country];
    if (!st) { console.log(`no ${country}`); continue; }
    let lang = (st.official || []).find((id) => byId.has(id) && id !== 'lastnu');
    if (!lang) {
        const votes = new Map();
        for (const c of st.cities || []) (c.best || []).slice(0, 3).forEach(([id], k) => { if (id !== 'lastnu' && byId.has(id)) votes.set(id, (votes.get(id) || 0) + (3 - k)); });
        lang = [...votes.entries()].sort((a, b) => b[1] - a[1])[0]?.[0];
    }
    if (!lang) { console.log(`${country}: no language`); continue; }
    const raw = projectInWorld(lang);
    const now = stateInWorld(lang, 1765);
    const proj = R.record(raw);
    const fam = rootOf(lang);
    const seed = configs[fam?.id]?.seed ?? configs[fam?.uid]?.seed ?? fam?.id ?? lang;
    const customs = namingCustoms(seed, lang, now);
    const run = (label, cnt, withFounders, namedLike, useTransfers, keep) => {
        const founders = [];
        const foundersAt = withFounders ? (state) => {
            const list = makePeople(state, customs, { count: 500, seed: `founders:${country}:${state.langId}` })
                .map((p) => ({ form: p.given?.form, spelling: p.given?.spelling, family: p.family ? { spelling: p.family.spelling, ipa: p.family.ipa } : null }))
                .filter((p) => p.form?.length);
            founders.push([R.key(state), list.map((p) => ({ form: R.form(p.form), formId: R.formId(p.form), spelling: p.spelling, family: p.family }))]);
            return list;
        } : null;
        const transfers = useTransfers ? transfersFor(country) : null;
        const before = new Set(taken.keys());
        const parts = ['placenames', country, lang, label];
        const rng = derive(...parts);
        const opts = { count: cnt, real: REAL, taken, country, foundersAt, transfers, namedLike };
        let out;
        try {
            const made = P.makePlaceNames(proj, lang, rng, opts);
            if (keep) madeIn.set(country, made.names);
            for (const n of made.names) englishIn.add(n.name);
            for (const r of made.rivers) englishIn.add(r.name);
            out = { ...plain(made), added: [...taken].filter(([k]) => !before.has(k)), after: after(rng) };
        } catch (e) { out = { $throw: e.message }; }
        if (!keep) for (const k of [...taken.keys()]) if (!before.has(k)) taken.delete(k);
        const tr = transfers ? { ...transfers, ownCanon: [...transfers.ownCanon] } : null;
        cases.push({ fn: 'makePlaceNames', args: [proj.pid, lang, parts, { count: cnt, country, namedLike, founders: withFounders ? founders : null, transfers: tr, reset: !keep }], out });
        return out;
    };
    const named = SETTLERS.colonies[country]?.namedLike || null;
    const main = run('main', count, true, named, true, true);
    run('small', 40, true, named, true, false);
    run('nofounders', 120, false, null, false, false);
    run('like', 120, true, 'Japanese', false, false);
    console.log(`${country} (${lang}): ${main.names?.length ?? main.$throw} names, ${main.rivers?.length} rivers; shapes ${JSON.stringify(Object.fromEntries(Object.entries((main.names || []).reduce((m, n) => (m[n.shape] = (m[n.shape] || 0) + 1, m), {}))))}`);
    // namingHabit on every stage the project gave
    for (const [k, s] of R.states.entries()) {
        if (s.__habitDone) continue;
        s.__habitDone = true;
        for (const [j, primary] of [null, 'American', 'Spanish', 'Nowhere', 'Malay'].entries()) {
            const parts = ['habit', k, j];
            const rng = derive(...parts);
            cases.push({ fn: 'namingHabit', args: [k, parts, primary], out: { habit: plain(P.namingHabit(REAL, s, rng, primary)), after: after(rng) } });
        }
    }
}
cases.push({ fn: 'makePlaceNames', args: [null, 'no-such-language', ['placenames', 'none'], { count: 10, country: 'x', namedLike: null, founders: null, transfers: null, reset: true }],
    out: (() => { const rng = derive('placenames', 'none'); const proj = { stateOf: () => null, nodeOf: () => null }; return { ...plain(P.makePlaceNames(proj, 'no-such-language', rng, { real: REAL })), added: [], after: after(rng) }; })() });

// englishName
const names = [...new Set([...Object.values(gaz.states).flatMap((s) => (s.cities || []).map((c) => String(c.name))), ...englishIn,
    'São Paulo', 'Malmö', 'Łódź', 'Ŋgaaa (Þing)', '  two  words ', '', 'ǅemal ǈubljana', 'ﬃx', 'Ⅻ ½', 'Straße', 'İstanbul', 'ΣΟΦΟΣ', 'a\u00a0b\u2003c', 'ʃʃʃaaaa', 'x(y)z'])];
for (let i = 0; i < names.length; i += 500) { const chunk = names.slice(i, i + 500); cases.push({ fn: 'englishName', args: [chunk], out: chunk.map(P.englishName) }); }

// NFKD over every code point, alone and as englishName's per-letter pipeline
const EL = { 'ŋ': 'ng', 'ð': 'th', 'þ': 'th', 'θ': 'th', 'ʃ': 'sh', 'ʒ': 'zh', 'æ': 'ae', 'ø': 'o', 'œ': 'oe', 'ß': 'ss', 'ł': 'l', 'đ': 'd',
    'ħ': 'h', 'ı': 'i', 'ɛ': 'e', 'ɔ': 'o', 'ə': 'e', 'ɨ': 'i', 'ʉ': 'u', 'ɯ': 'u', 'ɑ': 'a', 'ɐ': 'a', 'χ': 'kh', 'ɣ': 'gh', 'ʁ': 'r', 'ɾ': 'r', 'ɹ': 'r',
    'ʎ': 'ly', 'ɲ': 'ny', 'ʋ': 'v', 'β': 'v', 'ɸ': 'f', 'ç': 'h', 'ɟ': 'j', 'ɡ': 'g', 'ɫ': 'l', 'ɬ': 'hl', 'ʂ': 'sh', 'ʐ': 'zh', 'ɕ': 'sh', 'ʑ': 'zh' };
const nfkd = [], word = [];
for (let cp = 0; cp <= 0x10ffff; cp++) {
    if (cp >= 0xd800 && cp <= 0xdfff) continue;
    const c = String.fromCodePoint(cp);
    const n = c.normalize('NFKD');
    if (n !== c) nfkd.push([cp, n]);
    const w = [...c.toLowerCase()].map((x) => EL[x] ?? x).join('').normalize('NFKD').replace(/[\u0300-\u036f]/g, '').replace(/[^a-z]/g, '').replace(/(.)\1\1+/g, '$1$1');
    if (w !== (c >= 'a' && c <= 'z' ? c : '')) word.push([cp, w]);
}
cases.push({ fn: 'nfkd', args: [], out: nfkd });
cases.push({ fn: 'englishLetter', args: [], out: word });

const all = [cases[0], R.dump(), ...cases.slice(1)];
const file = 'target/engine-parity/placenames.json';
fs.writeFileSync(file, JSON.stringify({ module: 'placenames', cases: all }));
const cnt = {};
for (const c of cases) cnt[c.fn] = (cnt[c.fn] || 0) + 1;
console.log(`placenames: ${all.length} cases -> ${file} (${(fs.statSync(file).size / 1e6).toFixed(0)} MB, ${R.states.length} states) ${JSON.stringify(cnt)}; nfkd ${nfkd.length} code points change, ${word.length} letters give a-z`);
