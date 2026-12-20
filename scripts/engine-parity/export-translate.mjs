/**
 * Parity export for js/engine/text/translate.js and js/engine/text/readback.js (engine/README.md): every living
 * language on the chart (`died == null && !diverged`, Lastnu included, as scripts/world.js derives them) translates
 * a corpus (translate-corpus.mjs) and reads each translation back.
 *
 *   node scripts/engine-parity/export-translate.mjs [--of 10] [--jobs 5] [--per-lang 500] [--full-langs a,b,c]
 *       parent: splits the languages (in family order) into `--of` batches and runs them `--jobs` at a time, each a
 *       node process of its own (--max-old-space-size=14000) writing target/engine-parity/translate-<k>.json
 *   node --max-old-space-size=14000 scripts/engine-parity/export-translate.mjs --batch k --of 10 [...same options]
 *       one batch only.
 *   then: cargo run -p andah-engine --release -- parity translate target/engine-parity/translate-<k>.json
 *
 * Each file is self-contained, as a fresh JS process is: translate.js keeps module state (the derived words read off
 * English, first writer wins; caches by state), so the Rust side replays a file's cases IN ORDER in a fresh process.
 * File: { module: 'translate', cases: [{fn, args, out}], phonemes: [...] }. Every object shaped like a phoneme (a
 * string `ipa`, `type` 'C' or 'V', an object `f`) in args and in full outputs is written {"$ph": i} into `phonemes`
 * (engine/src/parity/mod.rs run_file decodes args and encodes outputs by the same rule). A JS throw is
 * out: {"$throw": message}.
 *
 * HASHED outputs: where a case says hashed, out is { hash, len }: hash = rng.js hashString (cyrb53) of
 * JSON.stringify(plain(output)) with phonemes NOT encoded (the raw output), len = that string's .length (UTF-16 units).
 * Otherwise out is the full plain output (phonemes encoded). plain = plain.mjs (Maps as [k, v] pairs, functions dropped).
 *
 * Cases, in the order written:
 *   batch 0 only, first (language independent):
 *     analyseEnglish  [text]           -> full plain output ({sentences, missing}; non-enumerable verbForm/finite absent)
 *     then, word by word over corpus().words: englishPast [w], englishPlural [w], englishWord [w], shortGloss [w] (full)
 *   per language, in order:
 *     $state            [state]               -> index of the state in this file (0, 1, ...). state = plain(stateInWorld(id, YEAR))
 *                                                 without its `histories` (translate/readback never read them);
 *                                                 Maps are [k, v] pairs (spellings), romanisation's functions dropped.
 *     grammarNotes      [stateIdx]            -> full (array of strings)
 *     relativeStrategy  [stateIdx]            -> full
 *     complementiserFor [stateIdx]            -> full
 *     classFor          [stateIdx, entryId]   -> full; the entry is state.entries.find(e => e.id === entryId) (40 a language)
 *     formIndex         [stateIdx]            -> { hash, len, size, sample } where the plain form is
 *                                                 P = plain(formIndex(st)) = { forms: [[spelling, readings], ...] (Map order),
 *                                                 bound: [...] }; hash/len of JSON.stringify(P) as above; size =
 *                                                 P.forms.length; sample = P.forms.slice(0, 20) (full, phonemes encoded)
 *     then for each sentence i of the language's slice (the corpus rotated by (index * 137) % N, `--per-lang` long;
 *     the whole corpus for --full-langs):
 *       translate   [stateIdx, text, options]  -> full when the language is a full one or i % 25 == 0, else hashed.
 *                    options (JS object, passed as is): i % 17 == 5 {polite:true}, 9 {we:'inclusive'},
 *                    12 {we:'exclusive'}, 14 {addressee:'several'}, 15 {evidence:'reported'}, 16 {evidence:'inferred'},
 *                    else {}.
 *       readBack    [stateIdx, spelling]       -> spelling = the translation's sentences' .spelling joined by ' ' (only
 *                    where translate did not throw); full/hashed as translate.
 *       readBack    [stateIdx, text]           -> where i % 20 == 7: the English itself read as the language; hashed
 *                    unless i % 25 == 0 or full language.
 *       readingGloss [reading]                 -> where i % 40 == 0: the first reading of each of the first 3 words of the
 *                    readBack of the spelling that has one (reading = {entry, cell, inflected}, plain, phonemes encoded); full.
 */
import fs from 'node:fs';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { plain, YEAR } from './plain.mjs';
import { Phonemes } from './pack.mjs';
import { corpus } from './translate-corpus.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const arg = (n, d = null) => { const k = process.argv.indexOf(n); return k >= 0 ? process.argv[k + 1] : d; };
const OF = +arg('--of', 10), JOBS = +arg('--jobs', 5), PER_LANG = +arg('--per-lang', 500);
const FULL_LANGS = new Set((arg('--full-langs', 'arten,standard-dahen,ocunese,lastnu') || '').split(',').filter(Boolean));
const OUT_DIR = path.join(root, 'target/engine-parity');

/** The living languages, family by family (each family's in chart order). */
function languages() {
    const doc = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
    const by = new Map(doc.languages.map((l) => [l.id, l]));
    const rootOf = (l) => { while (l.parentId && by.has(l.parentId)) l = by.get(l.parentId); return l.id; };
    const fams = new Map();
    for (const l of doc.languages) if (l.died == null && !l.diverged) { const r = rootOf(l); if (!fams.has(r)) fams.set(r, []); fams.get(r).push(l.id); }
    const all = [...fams.values()].flat();
    if (!all.includes('lastnu')) all.push('lastnu');
    return all;
}
/** Batch k of n: a contiguous run, so a family is mostly derived in one process. */
function batchOf(all, k, n) { const size = Math.ceil(all.length / n); return all.slice(k * size, (k + 1) * size).map((id) => ({ id, index: all.indexOf(id) })); }

// ---------------------------------------------------------------------------------------------------------------
// parent: run the batches
// ---------------------------------------------------------------------------------------------------------------
if (arg('--batch') == null) {
    const all = languages();
    console.log(`${all.length} languages in ${OF} batches, ${JOBS} at a time`);
    const t0 = Date.now();
    const queue = [...Array(OF).keys()];
    const passOn = process.argv.slice(2);
    const runOne = (k) => new Promise((resolve) => {
        const p = spawn(process.execPath, ['--max-old-space-size=14000', fileURLToPath(import.meta.url), ...passOn, '--batch', String(k), '--of', String(OF)], { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] });
        const log = fs.createWriteStream(path.join(OUT_DIR, `translate${YEAR === undefined ? '' : '-y' + YEAR}-${k}.log`));
        p.stdout.pipe(log); p.stderr.pipe(log);
        p.on('close', (code) => { console.log(`batch ${k} done (exit ${code}) at ${((Date.now() - t0) / 1000).toFixed(0)} s`); resolve(code); });
    });
    fs.mkdirSync(OUT_DIR, { recursive: true });
    const worker = async () => { while (queue.length) await runOne(queue.shift()); };
    await Promise.all([...Array(JOBS)].map(worker));
    console.log(`all done in ${((Date.now() - t0) / 1000).toFixed(0)} s`);
    process.exit(0);
}

// ---------------------------------------------------------------------------------------------------------------
// one batch
// ---------------------------------------------------------------------------------------------------------------
const { stateInWorld } = await import('../world.js');
const T = await import('../../js/engine/text/translate.js');
const R = await import('../../js/engine/text/readback.js');
const { hashString } = await import('../../js/engine/rng.js');

const K = +arg('--batch');
const table = new Phonemes();
const isPh = (o) => typeof o.ipa === 'string' && (o.type === 'C' || o.type === 'V') && o.f && typeof o.f === 'object' && !Array.isArray(o.f);
/** Phonemes as {$ph: i}, in a value already plain. */
function enc(v) {
    if (Array.isArray(v)) return v.map(enc);
    if (v && typeof v === 'object') {
        if (isPh(v)) return { $ph: table.at(v) };
        const o = {};
        for (const [k, x] of Object.entries(v)) o[k] = enc(x);
        return o;
    }
    return v;
}
const hashed = (p) => { const s = JSON.stringify(p); return { hash: hashString(s), len: s.length }; };

const file = path.join(OUT_DIR, `translate${YEAR === undefined ? '' : '-y' + YEAR}-${K}.json`);
fs.mkdirSync(OUT_DIR, { recursive: true });
const tmp = `${file}.tmp`;
const fd = fs.openSync(tmp, 'w');
fs.writeSync(fd, '{"module":"translate","cases":[');
let n = 0;
const counts = {};
const throws = [];
function emit(fn, args, out) {
    fs.writeSync(fd, (n++ ? ',' : '') + JSON.stringify({ fn, args, out }));
    counts[fn] = (counts[fn] || 0) + 1;
    if (out && out.$throw !== undefined) throws.push(`${fn} ${JSON.stringify(args).slice(0, 160)}: ${out.$throw}`);
}
/** Run f; out full (encoded) or hashed. Returns the raw result (or undefined on a throw). */
function call(fn, args, f, full) {
    let r;
    try { r = f(); } catch (e) { emit(fn, args, { $throw: e.message }); return undefined; }
    const p = plain(r);
    emit(fn, args, full ? enc(p) : hashed(p));
    return r;
}

const C = await corpus();
const t0 = Date.now();
if (K === 0) {
    for (const s of C.sentences) call('analyseEnglish', [s], () => T.analyseEnglish(s), true);
    for (const w of C.words) {
        call('englishPast', [w], () => T.englishPast(w), true);
        call('englishPlural', [w], () => T.englishPlural(w), true);
        call('englishWord', [w], () => T.englishWord(w), true);
        call('shortGloss', [w], () => T.shortGloss(w), true);
    }
    console.log(`language independent: ${n} cases, ${((Date.now() - t0) / 1000).toFixed(0)} s`);
}

const N = C.sentences.length;
const OPTIONS = { 5: { polite: true }, 9: { we: 'inclusive' }, 12: { we: 'exclusive' }, 14: { addressee: 'several' }, 15: { evidence: 'reported' }, 16: { evidence: 'inferred' } };
let stateCount = 0;
const skipped = [];
for (const { id, index } of batchOf(languages(), K, OF)) {
    const tl = Date.now();
    let st;
    try { st = stateInWorld(id, YEAR); } catch (e) { skipped.push(`${id}: ${e.message}`); continue; }
    if (!st) { skipped.push(`${id}: no state`); continue; }
    const p = plain(st);
    delete p.histories;
    emit('$state', [enc(p)], stateCount);
    const si = stateCount++;
    const full = FULL_LANGS.has(id);
    call('grammarNotes', [si], () => T.grammarNotes(st), true);
    call('relativeStrategy', [si], () => T.relativeStrategy(st), true);
    call('complementiserFor', [si], () => T.complementiserFor(st), true);
    const step = Math.max(1, Math.floor(st.entries.length / 40));
    for (let k = 0; k < st.entries.length; k += step) {
        const eid = st.entries[k].id;
        call('classFor', [si, eid], () => T.classFor(st, st.entries.find((e) => e.id === eid)), true);
    }
    try {
        const P = plain(R.formIndex(st));
        emit('formIndex', [si], { ...hashed(P), size: P.forms.length, sample: enc(P.forms.slice(0, 20)) });
    } catch (e) { emit('formIndex', [si], { $throw: e.message }); }
    const slice = full ? C.sentences : Array.from({ length: Math.min(PER_LANG, N) }, (_, j) => C.sentences[((index * 137) + j) % N]);
    slice.forEach((s, i) => {
        const opts = OPTIONS[i % 17] ?? {};
        const show = full || i % 25 === 0;
        const r = call('translate', [si, s, opts], () => T.translate(st, s, opts), show);
        if (r) {
            const sp = r.sentences.map((x) => x.spelling).join(' ');
            const rb = call('readBack', [si, sp], () => R.readBack(st, sp), show);
            if (rb && i % 40 === 0) {
                for (const w of rb.sentences.flatMap((x) => x.words).filter((w) => w.readings.length).slice(0, 3)) {
                    const reading = w.readings[0];
                    call('readingGloss', [enc(plain(reading))], () => R.readingGloss(reading), true);
                }
            }
        }
        if (i % 20 === 7) call('readBack', [si, s], () => R.readBack(st, s), show);
    });
    console.log(`${id}: state ${stateCount - 1}, ${slice.length} sentences, ${((Date.now() - tl) / 1000).toFixed(1)} s, heap ${(process.memoryUsage().heapUsed / 1e9).toFixed(1)} GB`);
}
fs.writeSync(fd, '],"phonemes":' + JSON.stringify(table.list) + '}');
fs.closeSync(fd);
fs.renameSync(tmp, file);
console.log(`translate-${K}: ${n} cases, ${stateCount} states, ${table.list.length} phonemes, ${(fs.statSync(file).size / 1e6).toFixed(0)} MB, ${((Date.now() - t0) / 1000).toFixed(0)} s`);
console.log('counts', JSON.stringify(counts));
if (skipped.length) console.log('skipped', JSON.stringify(skipped));
console.log(`throws ${throws.length}`);
for (const t of throws.slice(0, 200)) console.log('  THROW', t);
