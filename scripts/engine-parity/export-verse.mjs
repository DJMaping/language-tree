/**
 * Parity export for js/engine/text/proverbs.js and js/engine/text/poetry.js (engine/README.md): the proverbs of every
 * living language as scripts/world.js derives it, and the old poem of every old language the Old poems view offers
 * (a proto, or a stage or branch spoken before 1000 AFA that has since ended or split), in its own form and in each
 * other form it could take.
 *
 *   node scripts/engine-parity/export-verse.mjs [--of 8] [--jobs 4]
 *       parent: splits the families into `--of` batches and runs them `--jobs` at a time, each a child process
 *       writing target/engine-parity/verse/proverbs-<k>.json and target/engine-parity/verse/poetry-<k>.json.
 *   cargo run -p andah-engine --release -- parity proverbs target/engine-parity/verse/proverbs-0.json   (and so on)
 *
 * Cases (args name states by id: a `$state` case comes first, kept by the Rust side):
 *   $state     [id, {entries (packed: pack.mjs), phonotactics}]
 *   $say       [id, {english: plain(translate(state, english)) | {$throw}}]   the translator's answers, replayed in Rust
 *   proverbs: tables; cultureOf (with and without a faith); proverbs (the view's call: its family seed, its faith;
 *     two other seeds; a count of 12).
 *   poetry: tables; measure; deviceFor (the view's seed and two others); rhymeKey over a spread of its words; poem in
 *     its own form and in each eligible one.
 */
import fs from 'node:fs';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { plain, write } from './plain.mjs';
import { Phonemes } from './pack.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const arg = (n, d = null) => { const k = process.argv.indexOf(n); return k >= 0 ? process.argv[k + 1] : d; };
const OF = +arg('--of', 8), JOBS = +arg('--jobs', 4);
const OUT_DIR = path.join(root, 'target/engine-parity/verse');
const readJson = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));

const doc = readJson('data/languages.json');
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (l) => { while (l.parentId && byId.has(l.parentId)) l = byId.get(l.parentId); return l.id; };
const configs = readJson('data/lang-config.json');
const isOld = (l) => !l.generated && ((l.reconstructed && /^proto-/.test(l.id)) || (l.born < 1000 && (l.died != null || l.diverged)));

/** Families in chart order: root -> [living ids, old ids]. */
function families() {
    const fams = new Map();
    for (const l of doc.languages) {
        const r = rootOf(l);
        if (r === 'lastnu' || !configs[r]) continue;
        if (!fams.has(r)) fams.set(r, [[], []]);
        if (l.died == null && !l.diverged && !l.generated) fams.get(r)[0].push(l.id);
        if (isOld(l)) fams.get(r)[1].push(l.id);
    }
    return [...fams].filter(([, [a, b]]) => a.length + b.length);
}
function batchOf(fams, k, n) {
    // largest family first, each to the lightest batch
    const size = (f) => f[1][0].length + 3 * f[1][1].length;
    const load = Array(n).fill(0), out = [];
    for (const f of [...fams].sort((a, b) => size(b) - size(a))) {
        const b = load.indexOf(Math.min(...load));
        load[b] += size(f);
        if (b === k) out.push(f);
    }
    return out;
}

if (arg('--batch') == null) {
    const fams = families();
    console.log(`${fams.length} families, ${fams.reduce((a, [, x]) => a + x[0].length, 0)} living and ${fams.reduce((a, [, x]) => a + x[1].length, 0)} old languages, in ${OF} batches, ${JOBS} at a time`);
    const t0 = Date.now();
    fs.mkdirSync(OUT_DIR, { recursive: true });
    const queue = [...Array(OF).keys()];
    const runOne = (k) => new Promise((resolve) => {
        const p = spawn(process.execPath, ['--max-old-space-size=14000', fileURLToPath(import.meta.url), '--batch', String(k), '--of', String(OF)], { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] });
        const log = fs.createWriteStream(path.join(OUT_DIR, `batch-${k}.log`));
        p.stdout.pipe(log); p.stderr.pipe(log);
        p.on('close', (code) => { console.log(`batch ${k} done (exit ${code}) at ${((Date.now() - t0) / 1000).toFixed(0)} s`); resolve(code); });
    });
    const worker = async () => { while (queue.length) await runOne(queue.shift()); };
    await Promise.all([...Array(JOBS)].map(worker));
    console.log(`all done in ${((Date.now() - t0) / 1000).toFixed(0)} s`);
    process.exit(0);
}

// ---------------------------------------------------------------------------------------------------------------
// one batch
// ---------------------------------------------------------------------------------------------------------------
const K = +arg('--batch');
const { stateInWorld, projectInWorld } = await import('../world.js');
const PV = await import('../../js/engine/text/proverbs.js');
const PO = await import('../../js/engine/text/poetry.js');
const { translate } = await import('../../js/engine/text/translate.js');

const FAITHS = (() => { try { return readJson('data/history/script-history.json').faiths || null; } catch { return null; } })();
/** js/views/slang.js faithOf, copied. */
function faithOf(langId, year) {
    for (let n = byId.get(langId); n; n = n.parentId ? byId.get(n.parentId) : null) {
        const f = FAITHS?.[n.id];
        if (f && f.year <= year) return { name: f.faith, year: f.year };
    }
    return null;
}
const presentYear = doc.config?.presentYear ?? 1776;
const LANDS = (() => { try { return readJson('data/canon/environment.json').languages || {}; } catch { return {}; } })();
/** js/views/proverbs.js landsOf, copied: the language's own land, else its nearest ancestor's. */
function landsOf(langId) {
    for (let n = byId.get(langId); n; n = n.parentId ? byId.get(n.parentId) : null) if (LANDS[n.id]) return LANDS[n.id];
    return null;
}
const t0 = Date.now();
const log = (...a) => console.log(`[${((Date.now() - t0) / 1000).toFixed(0)} s]`, ...a);

function slim(st) {
    const p = plain({ entries: st.entries });
    const table = new Phonemes();
    const entries = p.entries.map((e) => (Array.isArray(e.form) ? { ...e, form: table.form(e.form) } : e));
    return { entries: { phonemes: table.list, entries }, phonotactics: plain(st.phonotactics) };
}
function recorder(st) {
    const rec = {};
    const say = (en) => {
        if (!Object.hasOwn(rec, en)) {
            try { rec[en] = plain(translate(st, en)); } catch (e) { rec[en] = { $throw: e.message }; }
        }
        const r = rec[en];
        if (r && r.$throw !== undefined) throw new Error(r.$throw);
        return r;
    };
    return { rec, say };
}
const runCase = (cases, fn, args, f) => {
    try { cases.push({ fn, args, out: plain(f()) }); } catch (e) { cases.push({ fn, args, out: { $throw: e.message } }); }
};

const pvCases = [], poCases = [];
if (K === 0) {
    pvCases.push({ fn: 'tables', args: [], out: plain({ TYPES: PV.TYPES, SLOTS: PV.SLOTS, PROVERBS: PV.PROVERBS, SOURCES: PV.SOURCES }) });
    poCases.push({ fn: 'tables', args: [], out: plain({ DEVICES: PO.DEVICES, SOURCES: PO.SOURCES, THEMES: PO.THEMES, DYADS: PO.DYADS }) });
}

const mine = batchOf(families(), K, OF);
log(`batch ${K}: ${mine.length} families`);
for (const [rootId, [living, old]] of mine) {
    const seed = configs[rootId]?.seed ?? rootId;
    // proverbs: every living language, as the Proverbs view says them, and every old one
    for (const id of [...living, ...old]) {
        let st = null;
        try { st = living.includes(id) ? stateInWorld(id) : projectInWorld(id)?.stateOf(id); } catch (e) { log(`${id}: ${e.message}`); }
        if (!st) continue;
        const year = byId.get(id).died ?? presentYear;
        pvCases.push({ fn: '$state', args: [id, slim(st)], out: null });
        poCases.push({ fn: '$state', args: [id, slim(st)], out: null });
        const faith = faithOf(id, year);
        const { rec, say } = recorder(st);
        const lands = landsOf(id);
        runCase(pvCases, 'cultureOf', [id, null, null], () => PV.cultureOf(st));
        if (faith || lands) runCase(pvCases, 'cultureOf', [id, faith, lands], () => PV.cultureOf(st, faith, lands));
        const calls = [[`${seed}|${id}`, faith, lands, 6], [`${id}/b`, null, null, 6], [`${seed}|${id}|c`, { name: 'Tzinalli', year: 0 }, { dry: true, coast: true }, 12]];
        const outs = calls.map(([s, f, l, n]) => { try { return plain(PV.proverbs(st, say, s, { faith: f, lands: l, count: n })); } catch (e) { return { $throw: e.message }; } });
        pvCases.push({ fn: '$say', args: [id, rec], out: null });
        calls.forEach(([s, f, l, n], k) => pvCases.push({ fn: 'proverbs', args: [id, s, f, l, n], out: outs[k] }));
        if (!old.includes(id)) { log(id, 'proverbs'); continue; }
        // poetry: the old languages
        const ps = recorder(st);
        runCase(poCases, 'measure', [id], () => PO.measure(st));
        for (const s of [`${seed}|${id}`, `${id}/b`, `${id}/c`]) runCase(poCases, 'deviceFor', [id, s], () => PO.deviceFor(st, s));
        const idx = st.entries.map((e, i) => [e, i]).filter(([e]) => e.form?.length);
        const step = Math.max(1, Math.floor(idx.length / 200));
        const pick = idx.filter((_, j) => j % step === 0).map(([, i]) => i);
        const rule = st.phonotactics?.stress?.rule || 'penultimate';
        poCases.push({ fn: 'rhymeKey', args: [id, pick], out: pick.map((i) => PO.rhymeKey(st.entries[i].form, st.phonotactics, rule)) });
        const vSeed = `${seed}|${id}`;
        const info = PO.deviceFor(st, vSeed);
        const devs = [null, ...info.eligible.filter((d) => d !== info.device)];
        const poems = devs.map((d) => { try { return plain(PO.poem(st, ps.say, vSeed, d)); } catch (e) { return { $throw: e.message }; } });
        // a second seed, its own form
        const other = (() => { try { return plain(PO.poem(st, ps.say, `${id}/b`)); } catch (e) { return { $throw: e.message }; } })();
        poCases.push({ fn: '$say', args: [id, ps.rec], out: null });
        devs.forEach((d, k) => poCases.push({ fn: 'poem', args: [id, vSeed, d], out: poems[k] }));
        poCases.push({ fn: 'poem', args: [id, `${id}/b`, null], out: other });
        log(id, `proverbs, poem in ${devs.length} forms, ${Object.keys(ps.rec).length} lines said`);
    }
}

write('proverbs', pvCases, path.join(OUT_DIR, `proverbs-${K}.json`));
write('poetry', poCases, path.join(OUT_DIR, `poetry-${K}.json`));
log('done');
