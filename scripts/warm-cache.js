/**
 * Every family's derivations worked out ahead (2 Nov 2026), so the app opens a
 * language at once even the first time: each living language derived once,
 * which keeps its family's sound changes and contact in data/cache/changesets
 * (scripts/world.js, scripts/cs-cache.js). One family to a process, so a big
 * run stays within the laptop's memory; a family already kept takes a moment.
 *
 *   node scripts/warm-cache.js            every family
 *   node scripts/warm-cache.js kutone ... the families of these languages
 */

import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const self = fileURLToPath(import.meta.url);

if (process.argv[2] === '--family') {
    // a child: derive these languages (one family's), then exit (world.js keeps what was made)
    const { stateInWorld } = await import('./world.js');
    for (const id of process.argv.slice(3)) { try { stateInWorld(id, 1765); } catch (e) { console.error(`${id}: ${e.message}`); } }
    process.exit(0);
}

const doc = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
const configs = JSON.parse(fs.readFileSync(path.join(root, 'data/lang-config.json'), 'utf8'));
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (l) => { let c = l; while (c.parentId && byId.has(c.parentId)) c = byId.get(c.parentId); return c; };
const kids = new Set(doc.languages.map((l) => l.parentId).filter(Boolean));
const living = doc.languages.filter((l) => !kids.has(l.id) && (l.born ?? 0) <= 1765 && !(l.died && l.died < 1765) && l.id !== 'lastnu');
const wanted = process.argv.slice(2);
const families = new Map();
for (const l of living) {
    const r = rootOf(l);
    if (!configs[r.id] && !configs[r.uid]) continue;
    if (wanted.length && !wanted.some((w) => rootOf(byId.get(w) ?? {})?.id === r.id)) continue;
    if (!families.has(r.id)) families.set(r.id, []);
    families.get(r.id).push(l.id);
}
const t0 = Date.now();
for (const [fam, ids] of families) {
    const t = Date.now();
    const r = spawnSync(process.execPath, ['--max-old-space-size=6000', self, '--family', ...ids], { cwd: root, encoding: 'utf8' });
    console.log(`${fam}: ${ids.length} languages, ${((Date.now() - t) / 1000).toFixed(0)} s${r.status ? ` (failed: ${(r.stderr || '').split('\n').filter(Boolean).pop()})` : ''}`);
}
console.log(`${families.size} families in ${((Date.now() - t0) / 60000).toFixed(1)} min`);
