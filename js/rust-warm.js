/**
 * Deriving in the background (speed plan, 21 Dec 2026): while the app is open, a few workers open every language
 * the way the side panel does (js/rust-warm-worker.js), so the Rust engine works each one out once and the
 * finished-state store keeps it (js/rust-project.js); a language clicked later is then read in a fraction of a
 * second instead of derived. It starts a short while after the chart loads or changes (a new chart means a new
 * stamp, and the old store no longer answers), starts over on every change, and skips what is already kept.
 *
 * The work runs in this browser, not in Node, on purpose: the engine takes its maths from the host, and a state
 * worked out under Node's maths could differ from the one this browser would work out.
 *
 * Living languages first (the ones opened most), then their ancestors, then the rest; within that, a family at a
 * time per worker, so each worker's world stays on one family. `?warm=0` in the address turns it off (kept in
 * localStorage until `?warm=1`); `warmInfo()` in the console says how far it has got.
 */

import { rustWanted, storeStampFor } from './rust-project.js';

const DELAY_MS = 15000;
let timer = null;
let run = null;          // { serial, workers, queue, done, failed, started, total }
let serial = 0;

export function warmWanted() {
    try {
        const q = new URLSearchParams(globalThis.location?.search || '').get('warm');
        if (q === '0') localStorage.setItem('andah-warm', '0');
        if (q === '1') localStorage.removeItem('andah-warm');
        return localStorage.getItem('andah-warm') !== '0';
    } catch { return true; }
}

/**
 * How many workers: half the cores less one, at most 2, and one where memory is short. A worker is replaced after
 * RECYCLE languages, so each stays near 2 GB; kept for the whole run it grew past 10 GB in five minutes and took
 * the tab with it.
 */
function workerCount() {
    const cores = navigator.hardwareConcurrency || 2;
    const mem = navigator.deviceMemory || 8;
    if (mem <= 4) return 1;
    return Math.max(1, Math.min(2, Math.floor(cores / 2) - 1));
}
const RECYCLE = 10;

export const warmInfo = () => (run ? { total: run.total, done: run.done, failed: run.failed, left: run.queue.length, workers: run.workers.length, seconds: Math.round((performance.now() - run.started) / 1000) } : null);
globalThis.warmInfo = warmInfo;

/** The chart changed (or loaded): start over a while after it settles. */
export function warmSoon(model, doc) {
    clearTimeout(timer);
    stop();
    if (typeof Worker === 'undefined' || !rustWanted() || !warmWanted() || !model || model.rev == null) return;
    timer = setTimeout(() => start(model, doc), DELAY_MS);
}

function stop() {
    if (!run) return;
    for (const w of run.workers) { try { w.terminate(); } catch { /* gone */ } }
    run = null;
}

/** The order to open them in: living languages, then ancestors of living ones, then the rest; grouped by family. */
function order(model) {
    const rootOf = (l) => { let c = l; while (c.parentId && model.byId.has(c.parentId)) c = model.byId.get(c.parentId); return c.id; };
    const kids = new Set(model.languages.map((l) => l.parentId).filter(Boolean));
    const living = model.languages.filter((l) => !kids.has(l.id) && model.diedOf(l) == null);
    const ancestors = new Set();
    for (const l of living) for (let n = model.byId.get(l.parentId); n && !ancestors.has(n.id); n = model.byId.get(n.parentId)) ancestors.add(n.id);
    const rank = (l) => (living.includes(l) ? 0 : ancestors.has(l.id) ? 1 : 2);
    const byFamily = new Map();
    for (const l of model.languages) {
        const r = rootOf(l);
        if (!byFamily.has(r)) byFamily.set(r, []);
        byFamily.get(r).push(l);
    }
    // per tier, families biggest first, so the long ones start early
    const out = [];
    for (const tier of [0, 1, 2]) {
        const fams = [...byFamily].map(([r, ls]) => [r, ls.filter((l) => rank(l) === tier)]).filter(([, ls]) => ls.length).sort((a, b) => b[1].length - a[1].length);
        for (const [r, ls] of fams) for (const l of ls) out.push({ id: l.id, family: r });
    }
    return out;
}

async function start(model, doc) {
    const my = ++serial;
    const store = storeStampFor(model);
    if (!store) return;
    // what is already kept under this stamp: a language whose panel was opened in full is skipped
    let kept = {};
    try { kept = await (await fetch(`/api/rust/state?s=${store}&list=1`, { cache: 'no-store' })).json(); } catch { kept = {}; }
    if (my !== serial) return;
    const queue = order(model).filter(({ id }) => !(kept[`${id}@end`] || []).includes('panel'));
    if (!queue.length) return;
    const presentYear = doc?.config?.presentYear ?? null;
    const plain = { languages: model.languages, borrowings: model.borrowings, events: model.events, groups: model.groups };
    run = { serial: my, workers: [], queue, done: 0, failed: 0, started: performance.now(), total: queue.length };
    const r = run;
    const spawn = (family) => {
        let w;
        try { w = new Worker(new URL('./rust-warm-worker.js', import.meta.url), { type: 'module' }); } catch { return; }
        r.workers.push(w);
        let opened = 0;
        const retire = () => { w.terminate(); r.workers = r.workers.filter((x) => x !== w); };
        const next = () => {
            if (run !== r) return;
            // a worker's memory only grows: hand its place, and its family, to a fresh one
            if (opened >= RECYCLE && r.queue.length) { retire(); spawn(family); return; }
            // stay on this worker's family while it has languages left, else take the next
            let k = family == null ? -1 : r.queue.findIndex((q) => q.family === family);
            if (k < 0) k = 0;
            const item = r.queue.splice(k, 1)[0];
            if (!item) { retire(); return; }
            family = item.family;
            opened++;
            w.postMessage({ id: item.id });
        };
        w.onmessage = (e) => {
            const m = e.data;
            if ('ready' in m) { if (m.ready) next(); else retire(); return; }
            if (m.error) { r.failed++; console.warn(`Background deriving ${m.id}: ${m.error}`); }
            else {
                r.done++;
                // a marker that this language's whole panel is kept, so the next session skips it
                fetch(`/api/rust/state?s=${store}&id=${encodeURIComponent(m.id)}&at=end&part=panel`, { method: 'PUT', body: 'null' }).catch(() => {});
            }
            next();
        };
        w.onerror = () => { r.failed++; retire(); };
        w.postMessage({ doc: plain, rev: model.rev, presentYear });
    };
    const n = Math.min(workerCount(), queue.length);
    for (let i = 0; i < n; i++) spawn(null);
}
