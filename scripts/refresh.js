/**
 * After a reroll, or any change to the chart: bring every build up to date,
 * redoing only what changed (DJ, 31 Oct 2026: rerolling a language must not
 * mean hours of regenerating everything).
 *
 *   node scripts/refresh.js          (npm run refresh)
 *   node scripts/refresh.js --dry    say what would be rebuilt, and stop
 *   node scripts/refresh.js --stamp  take the builds as up to date as they are: only after a change that
 *                                    cannot touch the words or the signs (code outside the derivation)
 *
 * Each family's fingerprint (scripts/fingerprint.js) says whether anything
 * it is derived from has changed. Then:
 *   the families    every changed family worked out once, by the Rust engine on every core
 *                   (build-families.js), for the views and the gazetteer to read;
 *   the views       only the changed families (build-views.js --changed);
 *   the gazetteer   only the changed families derived, every name read
 *                   again from the cache (build-gazetteer.js);
 *   the scripts     built again if any family changed, the lock keeping
 *                   every shape it holds and locking the new signs
 *                   (build-scripts.js, lock-scripts.js --keep);
 *   the fonts       only the fonts whose contents changed (build-fonts.js).
 * The scripts and fonts are left as they are while data/scripts-keep.json
 * says so (DJ, 2 Nov 2026, rerolling every language: "keep the scripts
 * tho"): a word is then written with the nearest sign its script has, as a
 * scribe writes a sound his letters were not made for, and only `npm run
 * scripts` rebuilds them.
 * Lastnu's words are an input every family reads, built from its sources
 * once (npm run lastnu), and are not rebuilt here: rebuilding them changes
 * every family's modern words.
 *
 * The app itself needs none of this: it derives every language as it is
 * now. These are the views that compare all languages at once, the place
 * names and the scripts' signs.
 */

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { familyFingerprints } from './fingerprint.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = (rel, fallback = null) => { try { return JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8')); } catch { return fallback; } };
const doc = read('data/languages.json');
const configs = read('data/lang-config.json');
const now = familyFingerprints(doc, configs);
const started = Date.now();

const views = read('data/views.json', {});
const changed = Object.keys(now).filter((f) => views.fingerprints?.[f] !== now[f]);
// the scripts are built from every family: one fingerprint over them all, and the script engine and DJ's own hand
const scriptCode = fs.readdirSync(path.join(root, 'js/engine/script')).sort().map((f) => fs.readFileSync(path.join(root, 'js/engine/script', f), 'utf8')).join('\n')
    + fs.readFileSync(path.join(root, 'scripts/build-scripts.js'), 'utf8');
const scriptsPrint = crypto.createHash('sha1').update(JSON.stringify(now) + scriptCode + (fs.existsSync(path.join(root, 'data/scripts-own.json')) ? fs.readFileSync(path.join(root, 'data/scripts-own.json'), 'utf8') : '')).digest('hex').slice(0, 16);
const SCRIPTS_STAMP = path.join(root, 'data/cache/builds/scripts.fingerprint');
const KEEP = read('data/scripts-keep.json', {})?.keep === true;
const scriptsStale = !KEEP && (() => { try { return fs.readFileSync(SCRIPTS_STAMP, 'utf8').trim() !== scriptsPrint; } catch { return true; } })();

console.log(changed.length ? `Changed: ${changed.join(', ')}` : 'No family has changed since the views were built.');
if (scriptsStale) console.log('The scripts are out of date.');
if (KEEP) console.log('The scripts and fonts are kept as they are (data/scripts-keep.json).');
if (process.argv.includes('--dry')) process.exit(0);
if (process.argv.includes('--stamp')) {
    const file = path.join(root, 'data/views.json');
    const v = JSON.parse(fs.readFileSync(file, 'utf8'));
    v.fingerprints = now;
    fs.writeFileSync(file, JSON.stringify(v));
    const cache = path.join(root, 'data/cache/builds/gazetteer');
    for (const f of fs.existsSync(cache) ? fs.readdirSync(cache) : []) {
        const fam = f.replace(/\.json$/, '');
        if (!now[fam]) continue;
        const c = JSON.parse(fs.readFileSync(path.join(cache, f), 'utf8'));
        c.fingerprint = now[fam];
        fs.writeFileSync(path.join(cache, f), JSON.stringify(c));
    }
    fs.mkdirSync(path.dirname(SCRIPTS_STAMP), { recursive: true });
    fs.writeFileSync(SCRIPTS_STAMP, `${scriptsPrint}
`);
    console.log('Stamped: the views, the gazetteer cache and the scripts are taken as up to date.');
    process.exit(0);
}

const run = (label, args, { must = true } = {}) => {
    const t = Date.now();
    const r = spawnSync(process.execPath, ['--max-old-space-size=8000', ...args], { cwd: root, stdio: ['ignore', 'pipe', 'pipe'], encoding: 'utf8' });
    const tail = `${r.stdout || ''}${r.stderr || ''}`.trim().split('\n').slice(-2).join(' | ');
    console.log(`${label.padEnd(10)} ${r.status === 0 ? 'done' : `FAILED (exit ${r.status})`} in ${((Date.now() - t) / 1000).toFixed(0)} s  ${tail}`);
    if (r.status !== 0 && must) process.exit(r.status || 1);
};
if (changed.length) {
    // (what it could not work out, the builds derive themselves, with the JS engine)
    run('families', ['scripts/build-families.js'], { must: false });
    run('views', ['scripts/build-views.js', '--changed']);
    run('gazetteer', ['scripts/build-gazetteer.js']);
}
if (scriptsStale) {
    run('scripts', ['scripts/build-scripts.js']);
    run('lock', ['scripts/lock-scripts.js', '--keep']);
    run('fonts', ['scripts/build-fonts.js']);
    fs.mkdirSync(path.dirname(SCRIPTS_STAMP), { recursive: true });
    fs.writeFileSync(SCRIPTS_STAMP, `${scriptsPrint}\n`);
}
console.log(`Up to date in ${((Date.now() - started) / 1000).toFixed(0)} s.`);
