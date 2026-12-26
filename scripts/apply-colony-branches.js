/**
 * Puts the proposed colonial daughters on the chart (DJ, 20 Dec 2026: "the
 * colonies that branched off before 1615 drawn on the chart at their
 * independence year"). Reads data/sim/colonies/branch-proposals.json (written
 * by scripts/colony-branch-proposals.js) and adds each proposal with
 * include: true to data/languages.json, then validates.
 *
 *   node scripts/apply-colony-branches.js [--dry-run] [--only id,id] [--all]
 *
 * --dry-run  print what would be added, write nothing
 * --only     just these proposal ids
 * --all      the proposals left out by default too (small, thin evidence)
 *
 * Safe to run twice: a proposal whose id is already on the chart is skipped.
 * Each parent is looked up again first (a rename reslugs ids): where the
 * proposed parent is gone, the language the mother speaks in 1765 is walked up
 * to the one alive in the independence year. With the app open (port 4177) it
 * saves through the server (PUT /api/data with baseRev, so the app's undo and
 * backups stay right); otherwise it writes the file as the server does (a
 * backup in backups/, a temporary file, a rename), runs the validator, and puts
 * the backup back if the validator fails.
 */

import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { validateDoc } from '../js/validate.js';
import { buildModel } from '../js/model.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const DATA = path.join(root, 'data', 'languages.json');
const argv = process.argv.slice(2);
const DRY = argv.includes('--dry-run');
const ALL = argv.includes('--all');
const oi = argv.indexOf('--only');
const ONLY = oi >= 0 ? new Set(argv[oi + 1].split(',')) : null;

const proposals = JSON.parse(fs.readFileSync(path.join(root, 'data/sim/colonies/branch-proposals.json'), 'utf8')).proposals;

/** The chart as it is now: from the running app when there is one (its rev for the save), else the file. */
async function load() {
    try {
        const r = await fetch('http://localhost:4177/api/data', { signal: AbortSignal.timeout(1500) });
        if (r.ok) { const { rev, doc } = await r.json(); return { doc, rev, server: true }; }
    } catch { /* the app is not running */ }
    return { doc: JSON.parse(fs.readFileSync(DATA, 'utf8')), rev: null, server: false };
}

const { doc, rev, server } = await load();
const model = buildModel(doc);
const PRESENT = doc.config?.presentYear ?? 1765;
const byName = new Map(model.languages.map((l) => [l.name.toLowerCase(), l]));
const endOf = (l) => model.diedOf(l) ?? PRESENT;
const aliveOnLine = (l, year) => { for (let n = l; n; n = n.parentId ? model.byId.get(n.parentId) : null) if (n.born <= year && year < endOf(n)) return n; return null; };

const added = [], skipped = [];
for (const p of proposals) {
    const e = p.entry;
    if (!e) { skipped.push(`${p.colony}: no entry (${p.flags[0] ?? 'no parent'})`); continue; }
    if (ONLY ? !ONLY.has(e.id) : !(p.include || ALL)) { skipped.push(`${e.id}: not included`); continue; }
    if (model.byId.has(e.id)) { skipped.push(`${e.id}: already on the chart`); continue; }
    let parent = model.byId.get(e.parentId);
    if (!parent || !(parent.born <= e.born && e.born < endOf(parent))) {
        const m = p.motherLanguage1765 && byName.get(p.motherLanguage1765.toLowerCase());
        parent = m ? aliveOnLine(m, e.born) : null;
        if (!parent) { skipped.push(`${e.id}: its parent ${e.parentId} is not on the chart alive in ${e.born}, and none was found`); continue; }
    }
    const entry = { ...e, parentId: parent.id };
    doc.languages.push(entry);
    model.byId.set(entry.id, entry);
    added.push(`${entry.id} (${entry.name}, ${entry.born}) <- ${parent.id}`);
}

console.log(added.length ? `adding ${added.length}:\n  ${added.join('\n  ')}` : 'nothing to add');
if (skipped.length) console.log(`skipped ${skipped.length}:\n  ${skipped.join('\n  ')}`);
if (!added.length) process.exit(0);

const errors = validateDoc(doc);
if (errors.length) {
    console.error(`x the chart would not validate; nothing written:\n  ${errors.map((x) => `${x.path}: ${x.message}`).join('\n  ')}`);
    process.exit(1);
}
if (DRY) { console.log('dry run: the chart with these added validates; nothing written'); process.exit(0); }
let backup = null;

if (server) {
    const r = await fetch('http://localhost:4177/api/data', { method: 'PUT', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ baseRev: rev, doc }) });
    if (!r.ok) { console.error(`x the app refused the save (${r.status}): ${await r.text()}`); process.exit(1); }
    console.log(`saved through the app (rev ${(await r.json()).rev})`);
} else {
    // as server.js writeDocAtomic: a backup, a temporary file, a rename
    const dir = path.join(root, 'backups');
    fs.mkdirSync(dir, { recursive: true });
    const d = new Date(), pad = (n, l = 2) => String(n).padStart(l, '0');
    backup = path.join(dir, `languages-${d.getFullYear()}${pad(d.getMonth() + 1)}${pad(d.getDate())}-${pad(d.getHours())}${pad(d.getMinutes())}${pad(d.getSeconds())}-${pad(d.getMilliseconds(), 3)}.json`);
    fs.copyFileSync(DATA, backup);
    fs.writeFileSync(DATA + '.tmp', JSON.stringify(doc, null, 2) + '\n');
    fs.renameSync(DATA + '.tmp', DATA);
    console.log(`written; backup ${path.relative(root, backup)}`);
}
try {
    execFileSync(process.execPath, [path.join(root, 'scripts', 'validate.js')], { stdio: 'inherit' });
} catch {
    if (!server) {
        fs.copyFileSync(backup, DATA);
        console.error('x validation failed: the chart is put back as it was');
    }
    process.exit(1);
}
console.log('Rerun after this: npm run views, npm run gazetteer (or let the app refresh by itself).');
