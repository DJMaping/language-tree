/**
 * Precompute what the Views window shows about every language at once.
 *
 *   node scripts/build-views.js        (npm run views; about a minute and a half)
 *   node scripts/build-views.js --changed
 *                                       only the families whose fingerprint changed since the
 *                                       last build (a reroll, a moved box: scripts/fingerprint.js),
 *                                       merged into the views as they are; npm run refresh uses it
 *   node scripts/build-views.js --seed=2 --out=views-2.json
 *                                       every family re-rolled with another seed, written
 *                                       elsewhere: for judging an engine change over
 *                                       several worlds (npm run typology -- --views=...)
 *
 * The chart and the panel derive one language when it is opened, which is
 * fast. The views compare all 383 at once (maps, the family dashboard, a word
 * across the whole tree, measured relatedness), and deriving every family takes
 * half a minute, too slow to do on opening a tab. So it is done here and saved
 * to data/views.json; the window says when that was and whether the chart has
 * changed since.
 *
 * For every language in a family with an engine:
 *   features  sound system, tone, word order, morphology, word length;
 *   words     its form for each of the 207 Swadesh meanings, with the id of the
 *             word it descends from, so cognates can be coloured together.
 * For every family: its character, and the distances between its living
 * languages measured from those words (shared cognates and sound divergence),
 * with a tree built from them (UPGMA) to set beside the drawn one.
 */

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { createProject } from '../js/engine/project.js';
import { familyInputs } from './world.js';
import { familyFingerprints } from './fingerprint.js';
import { GLOSSES, viewsOfFamily } from './views-family.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const raw = fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8');
const doc = JSON.parse(raw);
const configs = JSON.parse(fs.readFileSync(path.join(root, 'data/lang-config.json'), 'utf8'));
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (l) => { let c = l; while (c.parentId && byId.has(c.parentId)) c = byId.get(c.parentId); return c.id; };
const started = Date.now();

const arg = (name) => process.argv.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3);
const SEED = arg('seed'), OUT = arg('out') || 'data/views.json';

/**
 * Only what changed (--changed): each family's fingerprint is kept in the
 * views, and a family whose fingerprint is the same is left as it was.
 */
const FINGERPRINTS = SEED ? null : familyFingerprints(doc, configs);
let PREVIOUS = null;
if (process.argv.includes('--changed') && !SEED) {
    try { PREVIOUS = JSON.parse(fs.readFileSync(path.resolve(root, OUT), 'utf8')); } catch { PREVIOUS = null; }
    if (!PREVIOUS?.fingerprints) PREVIOUS = null;   // built before fingerprints: everything
}
const ONLY = PREVIOUS ? new Set(Object.keys(FINGERPRINTS).filter((f) => PREVIOUS.fingerprints[f] !== FINGERPRINTS[f])) : null;
if (ONLY) console.log(ONLY.size ? `Changed since the last build: ${[...ONLY].join(', ')}` : 'No family has changed since the last build.');

/** A family's views as scripts/build-families.js kept them (data/cache/builds/views/<family>.json), if for this fingerprint. */
function cachedViews(fam) {
    if (SEED || !FINGERPRINTS?.[fam]) return null;
    try {
        const c = JSON.parse(fs.readFileSync(path.join(root, 'data/cache/builds/views', `${fam}.json`), 'utf8'));
        return c.fingerprint === FINGERPRINTS[fam] ? c.views : null;
    } catch { return null; }
}

const languages = {};
const families = {};
/**
 * The kinds of sound a language has that spread to its neighbours and through
 * a people's shift (data/history/contact-typology.json; project.js
 * contactDrift): retroflexes across South Asia, uvulars and ejectives across
 * the Caucasus, labial-velars across West Africa, nasal vowels, aspiration,
 * a palatalised series, front rounded vowels.
 */
const soundsOf = {};
for (const fam of Object.keys(configs).filter((k) => !k.startsWith('_'))) {
    if (ONLY && !ONLY.has(fam)) continue;
    const cfg = configs[fam];
    const tree = doc.languages.filter((l) => rootOf(l) === fam);
    if (!tree.length) continue;
    const makeProject = () => createProject({
        tree, names: tree.map((l) => l.name),
        config: { ...cfg, rootId: fam, presentYear: doc.config.presentYear, ...(SEED ? { seed: `${cfg.seed}/${SEED}` } : {}) },
        borrowings: doc.borrowings || [], ...familyInputs(fam),
    });
    // worked out already by scripts/build-families.js (in parallel, for this very fingerprint): read, not derived again
    const cached = cachedViews(fam);
    const got = cached || viewsOfFamily({ fam, cfg, tree, project: makeProject() });
    Object.assign(languages, got.languages);
    Object.assign(soundsOf, got.soundsOf);
    families[fam] = got.family;
    console.log(`${String(cfg.name).padEnd(16)} ${tree.length} languages`);
}

// with --changed, the families left alone keep what the last build found for them
if (PREVIOUS) {
    for (const [id, l] of Object.entries(PREVIOUS.languages)) if (!ONLY.has(l.family) && !languages[id]) languages[id] = l;
    for (const [f, v] of Object.entries(PREVIOUS.families)) if (!ONLY.has(f) && !families[f]) families[f] = v;
}
const out = {
    _readme: 'Built by scripts/build-views.js (npm run views) for the Views window. Regenerate after editing the chart; the window warns when it is stale.',
    generatedAt: new Date().toISOString(),
    docHash: crypto.createHash('sha1').update(raw.replace(/\r/g, '')).digest('hex').slice(0, 12),
    // what each family was built from (scripts/fingerprint.js), so the next build can leave the unchanged ones alone
    ...(FINGERPRINTS ? { fingerprints: FINGERPRINTS } : {}),
    glosses: GLOSSES,
    languages,
    families,
};
fs.writeFileSync(path.resolve(root, OUT), JSON.stringify(out));
console.log(`Wrote ${OUT} (${Math.round(fs.statSync(path.resolve(root, OUT)).size / 1024)} KB) in ${((Date.now() - started) / 1000).toFixed(0)}s.`);

/**
 * What each language's grammar is like, for the languages it is in contact
 * with (data/history/contact-typology.json, read by the engine: project.js
 * contactPressureOf). Tone, counting words and endings spread through
 * contact, but a language's changes are planned before its contact is worked
 * out, so the donors are read from the last build instead, and the
 * world settles over builds. Written only by a default build asked to settle
 * (--settle), never by a seeded one (--seed, --out): rewriting it re-rolls
 * nearly every word, so it is kept fixed unless DJ wants the world re-settled.
 */
// Only with --settle (30 Oct 2026): the engine is so sensitive to its donors' typology that rewriting it after a
// build re-rolled 96% of the words of every language (.probe/churn.mjs), so a plain rebuild leaves it as it is
if (!SEED && !arg('out') && !ONLY && process.argv.includes('--settle')) {
    const typ = {};
    for (const [id, l] of Object.entries(languages)) {
        const f = l.features || {};
        typ[id] = { tone: (f.toneLevels ?? 0) > 1 || undefined, classifiers: f.classifiers && f.classifiers !== 'none' ? f.classifiers : undefined, type: f.morphologyMeasured ?? undefined,
            sounds: soundsOf[id]?.length ? soundsOf[id] : undefined };
    }
    const file = path.resolve(root, 'data/history/contact-typology.json');
    fs.writeFileSync(file, JSON.stringify({ _readme: 'Each language\'s tone, counting words and type as the last default build of the views found them (scripts/build-views.js): what its contact passes on (js/engine/project.js contactPressureOf).', languages: typ }, null, 0) + '\n');
    console.log(`Wrote data/history/contact-typology.json (${Object.keys(typ).length} languages).`);
}
