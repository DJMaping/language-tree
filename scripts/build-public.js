/**
 * The public, view-only copy: everything the app reads in the browser, in one
 * folder that any static web host can serve. With no server behind it the app
 * already opens read-only (js/api.js). This only gathers the files and leaves
 * out what the browser never reads. It publishes nothing.
 *
 *   node scripts/build-public.js [out]     (default: exports/public)
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');
const out = path.resolve(process.argv[2] ?? path.join(root, 'exports', 'public'));

/** Paths under the repository that stay behind: working files of the builds, and scans of DJ's originals. */
const LEAVE = ['data/cache/rust', 'data/cache/changesets', 'data/cache/builds', 'data/cache/speech', 'data/cache/measures',
    'data/cache/years/orig', 'data/cache/years/ocr', 'data/cache/years/kf', 'data/cache/years/terrain.npz',
    'data/sim/blind', 'data/sim/steered/maps', 'data/sim/report', 'data/sim/voices', 'data/earth-src'];

// refuse a target that holds something else: it is emptied first
if (fs.existsSync(out) && fs.readdirSync(out).length && !fs.existsSync(path.join(out, '.public-copy'))) {
    console.error(`${out} is not empty and is not a copy made by this script. Choose another folder.`);
    process.exit(1);
}
fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(out, { recursive: true });
fs.writeFileSync(path.join(out, '.public-copy'), '');

let files = 0, bytes = 0;
const keep = (src) => {
    const rel = path.relative(root, src).split(path.sep).join('/');
    if (LEAVE.includes(rel)) return false;
    const st = fs.statSync(src);
    if (st.isFile()) { files++; bytes += st.size; }
    return true;
};
for (const item of ['index.html', 'css', 'js', 'data']) {
    fs.cpSync(path.join(root, item), path.join(out, item), { recursive: true, filter: keep });
}
console.log(`${out}: ${files} files, ${(bytes / 1e6).toFixed(0)} MB`);
