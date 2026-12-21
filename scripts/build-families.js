/**
 * Every changed family worked out ONCE, on every core (DJ, 21 Dec 2026: rerolling every language much faster):
 * a child process per family, several at a time, each deriving its family's languages once and keeping what the
 * builds read of them, so the views and the gazetteer read it instead of each deriving every language again:
 *
 *   data/cache/builds/views/<family>.json       its share of data/views.json (scripts/views-family.js)
 *   data/cache/builds/gazetteer/<family>.json   its share of the gazetteer (scripts/gazetteer-family.js)
 *   data/cache/changesets/<family>.json         its sound changes and contact (scripts/world.js, on exit)
 *
 * Each is stamped with the family's fingerprint (scripts/fingerprint.js); a family whose files already hold its
 * fingerprint is skipped. The words are the same as a build deriving alone: the same project (scripts/world.js, as
 * the app derives), only with the stores it keeps.
 *
 *   node scripts/build-families.js            the families whose views or gazetteer are out of date
 *   node scripts/build-families.js --all      every family
 *   node scripts/build-families.js --jobs=N   N at a time (default: the cores less one, at most one per 3 GB of memory)
 */

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { familyFingerprints } from './fingerprint.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const self = fileURLToPath(import.meta.url);
const read = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));
const VIEWS = path.join(root, 'data/cache/builds/views');
const GAZ = path.join(root, 'data/cache/builds/gazetteer');
const stampOf = (file) => { try { return JSON.parse(fs.readFileSync(file, 'utf8')).fingerprint ?? null; } catch { return null; } };
const writeAtomic = (file, text) => { fs.mkdirSync(path.dirname(file), { recursive: true }); const tmp = `${file}.${process.pid}.tmp`; fs.writeFileSync(tmp, text); fs.renameSync(tmp, file); };

const doc = read('data/languages.json');
const configs = read('data/lang-config.json');
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (l) => { let c = l; while (c.parentId && byId.has(c.parentId)) c = byId.get(c.parentId); return c.id; };

if (process.argv[2] === '--family') {
    // a child: one family, derived once, both builds' shares written; world.js keeps the stores on exit
    const fam = process.argv[3];
    const fingerprint = process.argv[4];
    const { projectInWorld } = await import('./world.js');
    const { viewsOfFamily } = await import('./views-family.js');
    const { gazetteerOfFamily } = await import('./gazetteer-family.js');
    const tree = doc.languages.filter((l) => rootOf(l) === fam);
    const project = projectInWorld(fam);
    if (!tree.length || !project) process.exit(0);
    const views = viewsOfFamily({ fam, cfg: configs[fam], tree, project });
    writeAtomic(path.join(VIEWS, `${fam}.json`), JSON.stringify({ fingerprint, views }));
    const languages = gazetteerOfFamily({ fam, tree, project, doc });
    writeAtomic(path.join(GAZ, `${fam}.json`), JSON.stringify({ fingerprint, languages }));
    process.exit(0);
}

const FP = familyFingerprints(doc, configs);
const ALL = process.argv.includes('--all');
const jobsArg = Number((process.argv.find((a) => a.startsWith('--jobs=')) || '').slice(7));
const cores = os.availableParallelism?.() ?? os.cpus().length;
const JOBS = jobsArg > 0 ? jobsArg : Math.max(1, Math.min(cores - 1, Math.floor(os.totalmem() / 3e9)));

// the families with boxes on the chart, biggest first (the longest start first, so the last to finish is short)
const size = new Map();
for (const l of doc.languages) { const r = rootOf(l); size.set(r, (size.get(r) || 0) + 1); }
const todo = Object.keys(configs).filter((k) => !k.startsWith('_') && size.get(k) && FP[k])
    .filter((f) => ALL || stampOf(path.join(VIEWS, `${f}.json`)) !== FP[f] || stampOf(path.join(GAZ, `${f}.json`)) !== FP[f])
    .sort((a, b) => size.get(b) - size.get(a));
if (!todo.length) { console.log('Every family is worked out already.'); process.exit(0); }
console.log(`${todo.length} famil${todo.length === 1 ? 'y' : 'ies'} to work out, ${JOBS} at a time.`);

const t0 = Date.now();
let failed = 0;
await new Promise((done) => {
    let running = 0;
    const next = () => {
        if (!todo.length && !running) return done();
        while (running < JOBS && todo.length) {
            const fam = todo.shift();
            const t = Date.now();
            running++;
            const child = spawn(process.execPath, ['--max-old-space-size=6000', self, '--family', fam, FP[fam]], { cwd: root, stdio: ['ignore', 'ignore', 'pipe'] });
            let err = '';
            child.stderr.on('data', (d) => { err += d; });
            child.on('exit', (code) => {
                running--;
                if (code) failed++;
                console.log(`${String(configs[fam]?.name || fam).padEnd(18)} ${String(size.get(fam)).padStart(3)} languages  ${((Date.now() - t) / 1000).toFixed(0)} s${code ? `  FAILED: ${err.trim().split('\n').pop()}` : ''}`);
                next();
            });
        }
    };
    next();
});
console.log(`Done in ${((Date.now() - t0) / 1000).toFixed(0)} s${failed ? `, ${failed} failed (the builds derive those themselves)` : ''}.`);
process.exit(failed ? 1 : 0);
