/**
 * A generated language changes nothing that was there before it (CLAUDE.md:
 * old dialects and colonial daughters are not evidence and "never change
 * existing words"). Derives the chart twice, as the app does (scripts/world.js,
 * every family's donors asked of the world), the changeset cache off: once
 * without a set of generated boxes and once with them, each in a process of its
 * own on a temporary copy of the chart, and compares every language both have,
 * its whole state at its birth, midway and at its end. Never writes the chart.
 *
 *   node scripts/check-generated-quiet.js [--colonies | --dialects] [--fam id,id | --all] [--keep dir] [--heap MB]
 *
 * --colonies  the included colonial daughters of data/sim/colonies/branch-proposals.json, added (default)
 * --dialects  the chart's own generated boxes (old dialects; not the drafted made-up ones), taken away. A dead
 *             dialect leaves words in its standard on purpose (lexicon/relics.js, data/history/dialects.json),
 *             and the maps' contact (data/history/contact.json) has it lend and borrow as a people, and both
 *             reach whoever borrows from those: that is contact, not the box. So both sides read those two
 *             files without the boxes taken away (QUIET_IDS below), and what is left to differ is the boxes
 *             being on the chart at all
 * --fam       these families (root ids); default the families the boxes are in
 * --all       every family
 *
 * Exit 1 if anything else changed.
 */

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const argv = process.argv.slice(2);
const arg = (k) => { const i = argv.indexOf(k); return i >= 0 ? argv[i + 1] : null; };
const replacer = (k, v) => (v instanceof Map ? [...v] : v instanceof Set ? [...v] : v);
const sha = (x) => crypto.createHash('sha1').update(JSON.stringify(x, replacer) ?? 'null').digest('hex').slice(0, 16);

// --- the child: one chart (ANDAH_CHART), the hashes of the families asked for -------------------------------------
if (arg('--dump')) {
    // the contact of the boxes compared (--dialects): left out of what world.js reads, on both sides alike
    const quiet = new Set(process.env.QUIET_IDS ? JSON.parse(fs.readFileSync(process.env.QUIET_IDS, 'utf8')) : []);
    if (quiet.size) {
        const read = fs.readFileSync;
        fs.readFileSync = function (file, ...rest) {
            const text = read.call(fs, file, ...rest);
            const name = String(file).replace(/\\/g, '/');
            if (name.endsWith('data/history/contact.json')) {
                const c = JSON.parse(text);
                const loud = (m) => !quiet.has(m.fromId) && !quiet.has(m.toId) && !quiet.has(m.like);
                for (const k of ['map', 'borders', 'lost']) if (Array.isArray(c[k])) c[k] = c[k].filter(loud);
                return JSON.stringify(c);
            }
            if (name.endsWith('data/history/dialects.json')) return 'null';
            return text;
        };
    }
    const { worldOf, projectInWorld } = await import('./world.js');
    const { stateAtYear } = await import('../js/engine/project.js');
    const w = worldOf();
    const fams = new Set(arg('--fam').split(','));
    const present = w.doc.config.presentYear;
    const out = {};
    for (const l of w.doc.languages) {
        if (!fams.has(w.rootOf(l).id)) continue;
        const p = projectInWorld(l.id);
        if (!p) continue;
        const end = l.died ?? present;
        for (const y of [...new Set([l.born, Math.round((l.born + end) / 2), end])]) {
            const st = stateAtYear(p, l.id, y);
            if (!st) continue;
            const water = (st.entries || []).find((e) => e.gloss === 'water' && !e.loan && !e.paradigm);
            out[`${l.id}@${y}`] = {
                all: sha(st),
                keys: Object.fromEntries(Object.keys(st).map((k) => [k, sha(st[k])])),
                entries: st.entries?.length ?? 0,
                water: water?.ipa ?? water?.form?.map((x) => x.ipa).join('') ?? null,
            };
        }
    }
    fs.writeFileSync(arg('--dump'), JSON.stringify(out));
    process.exit(0);
}

// --- the driver ---------------------------------------------------------------------------------------------------
const DIALECTS = argv.includes('--dialects');
const chart = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
let without = chart, withThem = chart;
if (DIALECTS) without = { ...chart, languages: chart.languages.filter((l) => !l.generated || l.generated === 'made-up') };
else {
    const ids = new Set(chart.languages.map((l) => l.id));
    const props = JSON.parse(fs.readFileSync(path.join(root, 'data/sim/colonies/branch-proposals.json'), 'utf8')).proposals;
    withThem = { ...chart, languages: [...chart.languages, ...props.filter((p) => p.include && p.entry && !ids.has(p.entry.id) && ids.has(p.entry.parentId)).map((p) => p.entry)] };
}
const inWithout = new Set(without.languages.map((l) => l.id));
const made = withThem.languages.filter((l) => !inWithout.has(l.id));
const byId = new Map(withThem.languages.map((l) => [l.id, l]));
const rootOf = (l) => { let c = l; while (c.parentId && byId.has(c.parentId)) c = byId.get(c.parentId); return c; };
const fams = argv.includes('--all') ? [...new Set(withThem.languages.map((l) => rootOf(l).id))]
    : arg('--fam') ? arg('--fam').split(',') : [...new Set(made.map((l) => rootOf(l).id))];
console.log(`${made.length} generated boxes ${DIALECTS ? 'taken away' : 'added'}; comparing ${fams.length} families: ${fams.join(', ')}`);

const dir = arg('--keep') || fs.mkdtempSync(path.join(os.tmpdir(), 'gen-quiet-'));
fs.mkdirSync(dir, { recursive: true });
const quietIds = path.join(dir, 'quiet-ids.json');
fs.writeFileSync(quietIds, JSON.stringify(DIALECTS ? made.map((l) => l.id) : []));
// one process a family and a side: a world of the large families does not fit in one heap
const run = (name, doc, fam) => {
    const file = path.join(dir, `${name}.chart.json`), out = path.join(dir, `${name}.${fam}.hashes.json`);
    fs.writeFileSync(file, JSON.stringify(doc));
    const t0 = Date.now();
    execFileSync(process.execPath, [`--max-old-space-size=${arg('--heap') || 20000}`, fileURLToPath(import.meta.url), '--dump', out, '--fam', fam],
        { stdio: 'inherit', env: { ...process.env, ANDAH_CHART: file, ANDAH_NO_CACHE: '1', QUIET_IDS: quietIds } });
    console.log(`  ${fam}, ${name}: ${((Date.now() - t0) / 1000).toFixed(0)} s`);
    return JSON.parse(fs.readFileSync(out, 'utf8'));
};
const A = {}, B = {};
for (const fam of fams) { Object.assign(A, run('without', without, fam)); Object.assign(B, run('with', withThem, fam)); }

let compared = 0, changed = 0;
for (const [k, a] of Object.entries(A)) {
    const b = B[k];
    if (!b) continue;
    compared += 1;
    if (a.all === b.all) continue;
    changed += 1;
    const keys = Object.keys({ ...a.keys, ...b.keys }).filter((x) => a.keys[x] !== b.keys[x]);
    console.log(`  CHANGED ${k}: ${a.entries} -> ${b.entries} entries, water ${a.water} -> ${b.water}; ${keys.join(', ')}`);
}
console.log(`${compared} states compared (${Object.keys(A).length} without, ${Object.keys(B).length} with), ${changed} changed`);
console.log(`hashes kept in ${dir}`);
process.exit(changed ? 1 : 0);
