/**
 * `node --max-old-space-size=12000 scripts/lang-customs.js [--quick]`:
 * Andah's living languages against Earth on four customs (DJ, 19 Dec 2026):
 *
 *   number bases      WALS 131A (js/engine/lexicon/numbase.js)
 *   colour terms      WALS 133A, Berlin and Kay (js/engine/lexicon/colour.js)
 *   naming customs    Ethnographic Atlas descent and the engine's estimates
 *                     (js/engine/lexicon/naming.js)
 *   script direction  the Earth table of adoptions (js/engine/script/direction.js)
 *
 * Each share is printed over languages and over families (one vote per
 * family, as WALS samples one language a genus), beside Earth's. `--quick`
 * reads every fourth language; `--no-words` skips the words (naming and scripts only). Takes several minutes: every family is derived.
 */
import fs from 'node:fs';
import { stateInWorld } from './world.js';
import { colourTerms } from '../js/engine/lexicon/colour.js';
import { numberBaseOf, quinaryDigits, EARTH_131A } from '../js/engine/lexicon/numbase.js';
import { colexValues } from '../js/engine/lexicon/colexify.js';
import { customsOf, DESCENT } from '../js/engine/lexicon/naming.js';
import { RATES, EARTH_CASES, turnOnAdoption, eraOf } from '../js/engine/script/direction.js';
import { TURN_SEED } from '../js/engine/script/use.js';
import { buildModel } from '../js/model.js';

const read = (rel) => JSON.parse(fs.readFileSync(new URL(`../${rel}`, import.meta.url), 'utf8'));
const doc = read('data/languages.json');
const configs = read('data/lang-config.json');
const model = buildModel(doc);
const year = doc.config.presentYear;
const living = doc.languages.filter((l) => l.died == null && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu' && configs[model.familyRootOf.get(l.id)]);
const only = process.argv.includes('--quick') ? living.filter((_, i) => i % 4 === 0) : living;
const pct = (n, d) => `${(100 * n / Math.max(1, d)).toFixed(1)}%`;
const famOf = (id) => model.familyRootOf.get(id);

/** Shares over languages and over families (each family's languages split its one vote). */
function tally(label, rows, earth, earthTotal) {
    console.log(`\n${label}`);
    const fams = new Map();
    for (const r of rows) { if (!fams.has(r.fam)) fams.set(r.fam, []); fams.get(r.fam).push(r.v); }
    const famShare = (k) => [...fams.values()].reduce((s, vs) => s + vs.filter((v) => v === k).length / vs.length, 0) / Math.max(1, fams.size);
    console.log(`  ${''.padEnd(26)} ${'langs'.padStart(7)} ${'families'.padStart(9)} ${'Earth'.padStart(7)}   (${rows.length} languages, ${fams.size} families)`);
    for (const [k, e] of earth) console.log(`  ${k.padEnd(26)} ${pct(rows.filter((r) => r.v === k).length, rows.length).padStart(7)} ${pct(famShare(k), 1).padStart(9)} ${e == null ? '      -' : pct(e, earthTotal).padStart(7)}`);
}

const colours = [], grue = [], bases = [], quinary = [], order = [], names = { descent: [], second: [], order: [], marriage: [] };
const genitiveFirst = new Map();
const seedOf = (id) => configs[famOf(id)]?.seed ?? famOf(id);
for (const l of process.argv.includes('--no-words') ? [] : only) {
    let st = null;
    try { st = stateInWorld(l.id, year); } catch { st = null; }
    if (!st) continue;
    const fam = famOf(l.id);
    const n = colourTerms(st.entries).count;
    colours.push({ fam, v: n <= 4 ? '3-4' : n <= 5 ? '4.5-5.5' : n <= 6 ? '6-6.5' : n <= 7 ? '7-7.5' : n <= 8 ? '8-8.5' : n <= 10 ? '9-10' : '11' });
    bases.push({ fam, v: numberBaseOf(st.entries) });
    quinary.push({ fam, v: quinaryDigits(st.entries) ? 'six to nine on five' : 'six to nine words of their own' });
    const gb = colexValues(st.entries).greenBlue;
    if (gb) grue.push({ fam, v: gb });
    genitiveFirst.set(l.id, st.syntax?.genitive === 'GenN');
}
for (const l of living) {
    // a possessor first is read from the language where its words were derived (as the People's names view does), else not
    const c = customsOf(model, l.id, year, { seedOf, possessorFirst: (id) => genitiveFirst.get(id) ?? false });
    const fam = famOf(l.id);
    names.descent.push({ fam, v: c.descent });
    names.second.push({ fam, v: c.second });
    names.order.push({ fam, v: ['inherited', 'clan'].includes(c.second) ? (c.familyFirst ? 'family first' : 'given first') : 'no family name' });
    names.marriage.push({ fam, v: ['inherited', 'clan'].includes(c.second) ? c.marriage : 'no family name' });
}

tally('Basic colour terms (WALS 133A, 119 languages)', colours, [['3-4', 20], ['4.5-5.5', 26], ['6-6.5', 34], ['7-7.5', 14], ['8-8.5', 6], ['9-10', 8], ['11', 11]], 119);
// WALS 134A (Kay and Maffi), 120 languages: green and blue 30, one word for both 68, black/green/blue 15, other 7 (black/blue vs green and yellow/green/blue: "other" here)
tally('Green and blue (WALS 134A, 120 languages)', grue, [['green vs. blue', 30], ['green/blue', 68], ['other', 22]], 120);
// restricted and body-part systems have no counterpart in Andah, so Earth's shares are of the 172 with a base
tally('Number bases (WALS 131A, of the 172 with a base)', bases, [['decimal', EARTH_131A.decimal], ['hybrid vigesimal-decimal', 22], ['pure vigesimal', 20], ['other base', 5]], 172);
tally('Digits six to nine (no survey; WALS counts both as decimal)', quinary, [['six to nine on five', null], ['six to nine words of their own', null]], 1);
tally('Descent (Ethnographic Atlas, shares)', names.descent, DESCENT.map(([k, p]) => [k, p * 100]), 100);
tally('Second name in 1765 (no Earth survey: the engine\'s estimates)', names.second, [['none', null], ['parent', null], ['clan', null], ['inherited', null]], 1);
tally('Name order where there are family names', names.order, [['given first', null], ['family first', null], ['no family name', null]], 1);
tally('A wife\'s name at marriage', names.marriage, [['keep', null], ['husband', null], ['both', null], ['wife', null], ['no family name', null]], 1);

// script direction: Earth's table, and Andah's adoptions in the script history
console.log('\nScript direction on adoption (Earth: the table in direction.js)');
for (const [era, r] of Object.entries(RATES)) console.log(`  Earth ${era.padEnd(11)} ${r.mirror + r.rotate} of ${r.n} turned (${pct(r.mirror + r.rotate, r.n)}): ${r.mirror} mirrored, ${r.rotate} rotated`);
let scripts = null, history = null;
try { scripts = read('data/scripts.json'); history = read('data/history/script-history.json'); } catch { /* none built */ }
if (scripts && history) {
    const byId = new Map(scripts.stages.map((s) => [s.id, s]));
    const out = {};
    for (const [lang, evs] of Object.entries(history.languages || {})) {
        for (const ev of evs) {
            if (!['rule', 'neighbour', 'colony', 'religion'].includes(ev.reason)) continue;
            let s = byId.get(ev.tip);
            while (s && s.year > ev.year && byId.get(s.parent)) s = byId.get(s.parent);
            if (!s || s.logographic || !['alphabet', 'abjad', 'abugida'].includes(s.type)) continue;
            const era = eraOf(s);
            const o = (out[era] ??= { n: 0, turned: 0, examples: [] });
            o.n += 1;
            const t = turnOnAdoption(s, `${ev.line}|${lang}`, TURN_SEED);
            if (t) { o.turned += 1; if (o.examples.length < 4) o.examples.push(`${model.byId.get(lang)?.name ?? lang} took the ${s.name} (${ev.reason}, ${ev.year}): ${t.turn}`); }
        }
    }
    for (const [era, o] of Object.entries(out)) console.log(`  Andah ${era.padEnd(11)} ${o.turned} of ${o.n} adoptions turned (${pct(o.turned, o.n)})${o.examples.length ? `\n    ${o.examples.join('\n    ')}` : ''}`);
}
console.log(`\n(${EARTH_CASES.length} Earth cases in the direction table.)`);
