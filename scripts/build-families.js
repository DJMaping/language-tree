/**
 * Every changed family worked out ONCE, on every core (DJ, 21 Dec 2026: rerolling every language much faster), by the
 * Rust engine (js/engine.wasm, scripts/rust-world.js): each language derived once and what the builds read of it
 * kept, so the views and the gazetteer read it instead of each deriving every language again:
 *
 *   data/cache/builds/views/<family>.json       its share of data/views.json (scripts/views-family.js)
 *   data/cache/builds/gazetteer/<family>.json   its share of the gazetteer (scripts/gazetteer-family.js)
 *   data/cache/changesets/<family>.json         its sound changes and contact (scripts/cs-cache.js)
 *
 * Each is stamped with the family's fingerprint (scripts/fingerprint.js); a family whose files already hold its
 * fingerprint is skipped. The words are those the JS engine gives (the builds derive a family themselves, with it,
 * when this could not).
 *
 *   node scripts/build-families.js            the families whose views or gazetteer are out of date
 *   node scripts/build-families.js --all      every family
 *   node scripts/build-families.js --jobs=N   N processes (default: one per core, at most one per 4 GB of memory)
 *
 * The work is handed out a branch at a time: a family's tree is cut into branches of up to BRANCH languages, a
 * process that is free takes another branch of the family it has open (the ancestors they share are worked out
 * already), and when that family has none left, one of the family with the most left. The processes run below normal
 * priority, so the app stays quick beside them.
 */

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fork } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { engineFingerprint, familyFingerprints } from './fingerprint.js';
import { mergeFamilyCache } from './cs-cache.js';
import { familyOf, viewsOfLanguage } from './views-family.js';
import { gazetteerOfLanguage, livingFor } from './gazetteer-family.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const self = fileURLToPath(import.meta.url);
const read = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));
const doc = read('data/languages.json');
const byId = new Map(doc.languages.map((l) => [l.id, l]));

if (process.argv[2] === '--worker') await worker(); else await main();

/**
 * A process: `{ open }` first (the stamps the stores are kept under), then `{ fam, ids, trade, edges }` for each branch (what the
 * others worked out meanwhile: trade words and sound changes),
 * answered with `{ done: true, languages: [{ id, view, sounds, gazetteer }], character, trade, edges, bytes }`; `{ close }`
 * when its family is done with here, answered with what it adds to the stores.
 */
async function worker() {
    try { os.setPriority(os.constants.priority.PRIORITY_BELOW_NORMAL); } catch { /* the priority is a courtesy */ }
    const { openRustWorld } = await import('./rust-world.js');
    const living = livingFor(doc);
    const familyNames = new Map((doc.families || []).map((f) => [f.rootId, f.name]));
    let world;
    const project = () => world.project();
    const handle = async (m) => {
        if (m.open) { world = await openRustWorld({ stamps: m.open }); return { ready: true }; }
        if (m.close) {
            const updates = world.engine.call('world.storeUpdates', null) || {};
            world.engine.call('world.release', { id: m.close });
            return { updates };
        }
        world.engine.call('world.giveTradeWords', m.trade);
        world.engine.call('world.giveEdges', m.edges);
        const languages = [];
        let character;
        for (const id of m.ids) {
            if (id === m.fam) character = project().foundingOf(id)?.character ?? null;
            let st;
            // a language that will not derive is left out, as the builds leave it; a trap (its memory run out) leaves a
            // fresh engine with no world in it, and ends the process
            const inst = world.engine.instance();
            try { st = project().stateOf(id); } catch (e) { if (world.engine.instance() !== inst) throw e; continue; }
            if (!st) continue;
            const { view, sounds } = viewsOfLanguage(m.fam, st);
            const l = byId.get(id);
            languages.push({ id, view, sounds, gazetteer: living(l) ? gazetteerOfLanguage({ fam: m.fam, l, st, familyName: familyNames.get(m.fam) }) : null });
        }
        return { done: true, languages, character, trade: world.engine.call('world.tradeWords', null),
            edges: world.engine.call('world.freshEdges', null), bytes: world.engine.memoryBytes() };
    };
    process.on('message', (m) => handle(m).then((r) => process.send(r), (e) => { console.error(e?.message || e); process.exit(1); }));
    process.on('disconnect', () => process.exit(0));
}

async function main() {
    const BRANCH = 12;
    // a process this full is replaced by a fresh one (WebAssembly's memory only grows, to 4 GB at most)
    const FULL = 2.6e9;
    const VIEWS = path.join(root, 'data/cache/builds/views');
    const GAZ = path.join(root, 'data/cache/builds/gazetteer');
    const stampOf = (file) => { try { return JSON.parse(fs.readFileSync(file, 'utf8')).fingerprint ?? null; } catch { return null; } };
    const writeAtomic = (file, text) => { fs.mkdirSync(path.dirname(file), { recursive: true }); const tmp = `${file}.${process.pid}.tmp`; fs.writeFileSync(tmp, text); fs.renameSync(tmp, file); };
    const configs = read('data/lang-config.json');
    const FP = familyFingerprints(doc, configs);
    const stamps = { engine: engineFingerprint(), families: FP };
    const ALL = process.argv.includes('--all');
    const jobsArg = Number((process.argv.find((a) => a.startsWith('--jobs=')) || '').slice(7));
    const cores = os.availableParallelism?.() ?? os.cpus().length;
    const t0 = Date.now();
    const secs = (t) => ((Date.now() - t) / 1000).toFixed(0);

    const kids = new Map();
    for (const l of doc.languages) if (byId.has(l.parentId)) { if (!kids.has(l.parentId)) kids.set(l.parentId, []); kids.get(l.parentId).push(l.id); }
    const under = (id) => [id, ...(kids.get(id) || []).flatMap(under)];
    /** A tree cut into branches: small ones whole (neighbours together), a big one's own languages down to where it parts. */
    const branchesOf = (id) => {
        const out = [];
        let some = [];
        const flush = () => { if (some.length) out.push(some); some = []; };
        const visit = (x) => {
            const all = under(x);
            if (all.length <= BRANCH) {
                if (some.length + all.length > BRANCH) flush();
                some.push(...all);
                return;
            }
            if (some.length >= BRANCH) flush();
            some.push(x);
            for (const k of kids.get(x) || []) visit(k);
        };
        visit(id);
        flush();
        return out;
    };

    const families = new Map();
    for (const fam of Object.keys(configs)) {
        if (fam.startsWith('_') || !byId.has(fam) || byId.has(byId.get(fam).parentId) || !FP[fam]) continue;
        if (!ALL && stampOf(path.join(VIEWS, `${fam}.json`)) === FP[fam] && stampOf(path.join(GAZ, `${fam}.json`)) === FP[fam]) continue;
        const left = branchesOf(fam);
        families.set(fam, { fam, left, size: left.flat().length, out: left.length, got: new Map(), character: null, failed: false, t: 0 });
    }
    if (!families.size) { console.log('Every family is worked out already.'); return; }
    const branches = [...families.values()].reduce((n, f) => n + f.left.length, 0);
    const jobs = Math.min(branches, jobsArg > 0 ? jobsArg : Math.max(1, Math.min(cores, Math.floor(os.totalmem() / 4e9))));
    console.log(`${families.size} famil${families.size === 1 ? 'y' : 'ies'} to work out, on ${jobs} core${jobs === 1 ? '' : 's'}.`);

    // what the processes worked out that others need too: the trade languages' words, and every sound change with who made it
    const trade = {};
    const edges = [];
    const updates = new Map();
    const keepUpdates = (all) => {
        for (const [fam, { edges = {}, events = {} }] of Object.entries(all)) {
            if (!updates.has(fam)) updates.set(fam, { edges: {}, events: {} });
            Object.assign(updates.get(fam).edges, edges);
            Object.assign(updates.get(fam).events, events);
        }
    };
    let failed = 0;
    const finish = (f) => {
        if (f.failed) { failed++; console.log(`${String(configs[f.fam].name || f.fam).padEnd(18)} FAILED: ${f.failed}`); return; }
        // in the chart's order, as the builds go through a family
        const tree = under(f.fam).sort((a, b) => order.get(a) - order.get(b)).map((id) => byId.get(id));
        const languages = {}, soundsOf = {}, gazetteer = [];
        for (const l of tree) {
            const g = f.got.get(l.id);
            if (!g) continue;
            languages[l.id] = g.view;
            soundsOf[l.id] = g.sounds;
            if (g.gazetteer) gazetteer.push(g.gazetteer);
        }
        const views = { languages, family: familyOf({ cfg: configs[f.fam], tree, languages, character: f.character }), soundsOf };
        writeAtomic(path.join(VIEWS, `${f.fam}.json`), JSON.stringify({ fingerprint: FP[f.fam], views }));
        writeAtomic(path.join(GAZ, `${f.fam}.json`), JSON.stringify({ fingerprint: FP[f.fam], languages: gazetteer }));
        console.log(`${String(configs[f.fam].name || f.fam).padEnd(18)} ${String(f.size).padStart(3)} languages  done at ${secs(t0)} s`);
    };
    const order = new Map(doc.languages.map((l, i) => [l.id, i]));
    /** The next branch for a process whose open family is `at`: that family's, else of the one with the most left. */
    const next = (at) => {
        const f = families.get(at)?.left.length ? families.get(at) : [...families.values()].filter((x) => x.left.length)
            .sort((a, b) => b.left.length / (1 + b.on) - a.left.length / (1 + a.on))[0];
        if (!f) return null;
        // (counted here, before anything is waited for: the processes start together, and are to start on different families)
        if (f.fam !== at) { if (at) families.get(at).on--; f.on++; }
        return { f, ids: f.left.shift() };
    };
    for (const f of families.values()) f.on = 0;

    /** One line of work: a process, replaced when it is full or fails, until nothing is left. */
    const line = async () => {
        let child = null, err = '', at = null, open = null, told = 0;   // `at`: the family it has been given; `open`: the one its process holds; `told`: how many of `edges`
        const ask = (m) => new Promise((ok, no) => {
            const gone = (code) => no(new Error(err.trim().split('\n').pop() || `the process ended (${code})`));
            child.once('exit', gone);
            child.once('message', (r) => { child.off('exit', gone); ok(r); });
            child.send(m);
        });
        const close = async () => { const was = open; open = null; if (was) keepUpdates((await ask({ close: was })).updates); };
        const end = async () => { if (child) { const c = child; await close(); c.disconnect(); child = null; } };
        for (let job; (job = next(at));) {
            at = job.f.fam;
            for (let tries = 0; ; tries++) {
                try {
                    if (!child) {
                        err = '';
                        told = 0;
                        child = fork(self, ['--worker'], { cwd: root, stdio: ['ignore', 'ignore', 'pipe', 'ipc'], serialization: 'advanced' });
                        child.stderr.on('data', (d) => { err += d; });
                        await ask({ open: stamps });
                    }
                    if (open !== at) { await close(); open = at; }
                    const who = child, news = edges.slice(told).filter((e) => e.who !== who).map((e) => e.edge);
                    told = edges.length;
                    const r = await ask({ fam: job.f.fam, ids: job.ids, trade, edges: news });
                    for (const edge of r.edges) edges.push({ who, edge });
                    for (const l of r.languages) job.f.got.set(l.id, l);
                    if (r.character !== undefined) job.f.character = r.character;
                    Object.assign(trade, r.trade);
                    if (process.env.ANDAH_PROFILE) console.log(`  ${secs(t0)} s  ${job.f.fam} ${job.ids[0]} +${job.ids.length - 1}  ${(r.bytes / 1e6).toFixed(0)} MB`);
                    if (r.bytes > FULL) await end();
                    break;
                } catch (e) {
                    child = null;
                    open = null;
                    // once more in a fresh process: a full one can run out of memory on a branch that fits in an empty one
                    if (tries) { job.f.failed = e.message; break; }
                }
            }
            if (--job.f.out === 0) finish(job.f);
        }
        // (only what it would have added to the stores is lost with it)
        await end().catch((e) => console.log(`a process ended early: ${e.message}`));
    };
    await Promise.all(Array.from({ length: jobs }, line));
    const t1 = Date.now();
    for (const [fam, u] of updates) mergeFamilyCache(fam, stamps.engine, FP[fam] ?? null, u);
    console.log(`Done in ${secs(t0)} s (${secs(t1)} s of it keeping the sound changes)${failed ? `, ${failed} failed (the builds derive those themselves)` : ''}.`);
    process.exitCode = failed ? 1 : 0;
}
