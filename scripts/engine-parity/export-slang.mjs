/**
 * Parity export for js/engine/lexicon/slang.js and js/engine/text/proto-texts.js (engine/README.md), over every
 * living language as scripts/world.js derives it (and Lastnu, as built), and every proto-language the Proto texts
 * view offers (reconstructed, not generated, `proto-*`, with living leaves), each with its living leaves.
 *
 *   node scripts/engine-parity/export-slang.mjs [--of 8] [--jobs 4]
 *       parent: splits the families into `--of` batches (a family is never split, so a proto and its leaves are in
 *       one) and runs them `--jobs` at a time, each a child process writing
 *       target/engine-parity/slang/slang-<k>.json and target/engine-parity/slang/proto-texts-<k>.json.
 *   cargo run -p andah-engine --release -- parity slang target/engine-parity/slang/slang-0.json   (and so on)
 *
 * Cases (args name states by id: a `$state` case comes first, kept by the Rust side):
 *   $state     [id, {langId, entries (packed: pack.mjs), phonotactics, romanisation, syntax, vowels}]
 *   $say       [id, {english: plain(translate(state, english)) | {$throw}}]   the translator's answers, replayed in Rust
 *   slang: tables; swearingCulture (real: lang-config seed, the faith from the script history, taboosAvoided; and
 *     generated); taboosAvoided; swearing (the real culture and one per archetype, so every domain); slang (3 seeds);
 *     mince (each headword and a sample of words, 2 seeds each, batched per language).
 *   proto-texts: tables; protoTexts (the real call, `say` replayed; `proto.state` written as "$state:<id>" and
 *     `concepts` as indices into the proto's entries); fateOf over a spread of the proto's content words in every leaf
 *     (batched per proto and leaf).
 */
import fs from 'node:fs';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { plain, write, YEAR } from './plain.mjs';
import { Phonemes } from './pack.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const arg = (n, d = null) => { const k = process.argv.indexOf(n); return k >= 0 ? process.argv[k + 1] : d; };
const OF = +arg('--of', 8), JOBS = +arg('--jobs', 4);
const OUT_DIR = path.join(root, YEAR === undefined ? 'target/engine-parity/slang' : `target/engine-parity/slang-y${YEAR}`);
const readJson = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));

const doc = readJson('data/languages.json');
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (l) => { while (l.parentId && byId.has(l.parentId)) l = byId.get(l.parentId); return l.id; };

/** Families in chart order: root -> its living languages (chart order); Lastnu on its own if the chart lacks it. */
function families() {
    const fams = new Map();
    for (const l of doc.languages) {
        const r = rootOf(l);
        if (!fams.has(r)) fams.set(r, []);
        if (l.died == null && !l.diverged) fams.get(r).push(l.id);
    }
    if (![...fams.values()].flat().includes('lastnu')) fams.set('lastnu', ['lastnu']);
    return [...fams].filter(([, ids]) => ids.length);
}
/** Batch k of n: whole families, greedily by count of living languages. */
function batchOf(fams, k, n) {
    const total = fams.reduce((a, [, ids]) => a + ids.length, 0);
    const size = Math.ceil(total / n);
    let acc = 0;
    const out = [];
    for (const f of fams) { const b = Math.min(n - 1, Math.floor(acc / size)); if (b === k) out.push(f); acc += f[1].length; }
    return out;
}

if (arg('--batch') == null) {
    const fams = families();
    console.log(`${fams.length} families, ${fams.reduce((a, [, x]) => a + x.length, 0)} living languages, in ${OF} batches, ${JOBS} at a time`);
    const t0 = Date.now();
    fs.mkdirSync(OUT_DIR, { recursive: true });
    const queue = [...Array(OF).keys()];
    const runOne = (k) => new Promise((resolve) => {
        const p = spawn(process.execPath, ['--max-old-space-size=14000', fileURLToPath(import.meta.url), ...process.argv.slice(2).filter((a) => a.startsWith('--year=')), '--batch', String(k), '--of', String(OF)], { cwd: root, stdio: ['ignore', 'pipe', 'pipe'] });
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
const S = await import('../../js/engine/lexicon/slang.js');
const P = await import('../../js/engine/text/proto-texts.js');
const { translate } = await import('../../js/engine/text/translate.js');
const { derive } = await import('../../js/engine/rng.js');

const configs = readJson('data/lang-config.json');
const FAITHS = (() => { try { return readJson('data/history/script-history.json').faiths || null; } catch { return null; } })();
/** js/views/slang.js faithOf, copied: the language's own faith, else its nearest ancestor's, if taken up by the year. */
function faithOf(langId, year) {
    for (let n = byId.get(langId); n; n = n.parentId ? byId.get(n.parentId) : null) {
        const f = FAITHS?.[n.id];
        if (f && f.year <= year) return { name: f.faith, year: f.year };
    }
    return null;
}
const presentYear = doc.config?.presentYear ?? 1776;

const slangCases = [], protoCases = [];
const g = derive('parity-slang', K);
const t0 = Date.now();
const log = (...a) => console.log(`[${((Date.now() - t0) / 1000).toFixed(0)} s]`, ...a);

/** What slang and proto-texts read of a state. */
function slim(id, st) {
    const p = plain({ entries: st.entries });
    const table = new Phonemes();
    const entries = p.entries.map((e) => (Array.isArray(e.form) ? { ...e, form: table.form(e.form) } : e));
    return { langId: st.langId ?? id, entries: { phonemes: table.list, entries }, phonotactics: plain(st.phonotactics), romanisation: plain(st.romanisation), syntax: plain(st.syntax) ?? null, vowels: st.inventory?.vowels ? plain(st.inventory.vowels) : null };
}
/** The translator bound to a state, recording each answer (plain, so `missing` is an array, as both sides then see it). */
function recorder() {
    const rec = {};
    const say = (st, en) => {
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

const mine = batchOf(families(), K, OF);
log(`batch ${K}: ${mine.length} families, ${mine.reduce((a, [, x]) => a + x.length, 0)} living`);

if (K === 0) {
    slangCases.push({ fn: 'tables', args: [], out: plain({ DOMAINS: S.DOMAINS, ARCHETYPES: S.ARCHETYPES, SOURCES: S.SOURCES, USES: S.USES }) });
    protoCases.push({ fn: 'tables', args: [], out: plain({ SHORT_TEXTS: P.SHORT_TEXTS, LONG_TEXTS: P.LONG_TEXTS }) });
    // swearingCulture over generated seeds, faiths and avoided domains
    const TAB = ['god', 'disease', 'death', 'sacred', 'die', 'sickness'];
    for (let k = 0; k < 3000; k++) {
        const seed = g.bool(0.3) ? g.int(0, 99999) : g.bool(0.1) ? g.float(-10, 10) : `fam/${k % 300}`;
        const lang = g.bool(0.1) ? g.int(0, 99) : `lang-${k}`;
        const faith = g.bool(0.5) ? { name: g.pick(['Ahrin', 'Tavic', 'the Old', '']), year: g.int(-500, 1700) } : null;
        const tabooed = TAB.filter(() => g.bool(0.35));
        const opts = g.bool(0.05) ? undefined : { faith, tabooed: new Set(tabooed) };
        runCase(slangCases, 'swearingCulture', [seed, lang, opts === undefined ? null : { faith, tabooed }], () => S.swearingCulture(seed, lang, opts));
    }
}

const states = new Map();   // id -> state, in this batch
const stateOf = (cases, id, getter) => {
    if (!states.has(id)) {
        let st = null;
        try { st = getter(); } catch (e) { log(`${id}: ${e.message}`); }
        states.set(id, st);
    }
    return states.get(id);
};
const written = { slang: new Set(), proto: new Set() };
const protoLeaves = [];   // [protoId, leaf ids], as protoTexts was given them
const emitState = (cases, which, id, st) => { if (!written[which].has(id)) { written[which].add(id); cases.push({ fn: '$state', args: [id, slim(id, st)], out: null }); } };

for (const [rootId, living] of mine) {
    const seed = configs[rootId]?.seed ?? rootId;
    for (const id of living) {
        const st = stateOf(slangCases, id, () => stateInWorld(id, YEAR));
        if (!st) continue;
        emitState(slangCases, 'slang', id, st);
        const { rec, say } = recorder();
        const sayHere = (en) => say(st, en);
        // the real call, as the view makes it
        const tabooed = S.taboosAvoided(st);
        slangCases.push({ fn: 'taboosAvoided', args: [id], out: [...tabooed] });
        const faith = faithOf(id, presentYear);
        const culture = S.swearingCulture(seed, id, { faith, tabooed });
        slangCases.push({ fn: 'swearingCulture', args: [seed, id, { faith, tabooed: [...tabooed] }], out: plain(culture) });
        const swSeed = `${seed}|${id}`;
        const cultures = [culture, ...S.ARCHETYPES.map((a) => ({ archetype: a, domains: [...a.domains], own: false, why: 'x' }))];
        const sw = [];
        for (const c of cultures) { try { sw.push(plain(S.swearing(st, c, sayHere, swSeed))); } catch (e) { sw.push({ $throw: e.message }); } }
        // a culture whose second domain is the sacred (the faith branch)
        try { sw.push(plain(S.swearing(st, { archetype: S.ARCHETYPES[2], domains: ['kin', 'sacred'], own: true, why: 'y' }, sayHere, swSeed + '/2'))); } catch (e) { sw.push({ $throw: e.message }); }
        slangCases.push({ fn: '$say', args: [id, rec], out: null });
        slangCases.push({ fn: 'swearing', args: [id, cultures.map(plain).concat([{ archetype: plain(S.ARCHETYPES[2]), domains: ['kin', 'sacred'], own: true, why: 'y' }]), [...cultures.map(() => swSeed), swSeed + '/2']], out: sw });
        for (const s of [swSeed, `${id}/b`, g.int(0, 99999)]) runCase(slangCases, 'slang', [id, s], () => S.slang(st, s));
        // mince: each headword, and a sample of the language's words
        const live = st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
        const idx = new Map(st.entries.map((e, i) => [e, i]));
        const heads = ['god', 'hell', 'spirit', 'dung', 'bottom', 'mother', 'plague', 'fever', 'corpse', 'die', 'pig', 'dog', 'fool'];
        const words = [];
        for (const h of heads) { const e = live.find((x) => x.gloss === h && x.core) || live.find((x) => x.gloss === h); if (e) words.push(e); }
        for (let j = 0; j < 40 && live.length; j++) words.push(live[g.int(0, live.length - 1)]);
        const seeds = [swSeed, `m/${g.int(0, 999)}`];
        const m = [];
        for (const w of words) for (const s of seeds) { try { m.push(plain(S.mince(st, w, s))); } catch (e) { m.push({ $throw: e.message }); } }
        slangCases.push({ fn: 'mince', args: [id, words.map((w) => idx.get(w)), seeds], out: m });
        log(id, `${Object.keys(rec).length} said`);
    }
    // proto-texts: the protos of this family the view offers
    const kids = new Map();
    for (const l of doc.languages) if (l.parentId) (kids.get(l.parentId) || kids.set(l.parentId, []).get(l.parentId)).push(l);
    const leavesOf = (id) => {
        const out = [];
        const walk = (n) => { const k = kids.get(n.id) || []; if (!k.length) { if (!n.died && !n.diverged && !n.generated && n.id !== id) out.push(n); } else k.forEach(walk); };
        walk(byId.get(id));
        return out;
    };
    const protos = doc.languages.filter((l) => l.reconstructed && !l.generated && /^proto-/.test(l.id) && rootOf(l) === rootId).map((l) => ({ lang: l, leaves: leavesOf(l.id) })).filter((x) => x.leaves.length);
    for (const { lang, leaves } of protos) {
        let pst = null;
        try { pst = projectInWorld(lang.id)?.stateOf(lang.id); } catch (e) { log(`${lang.id}: ${e.message}`); }
        if (!pst) continue;
        const ls = leaves.map((l) => ({ id: l.id, name: l.name, state: stateOf(protoCases, l.id, () => projectInWorld(l.id)?.stateOf(l.id)) })).filter((l) => l.state);
        emitState(protoCases, 'proto', lang.id, pst);
        for (const l of ls) emitState(protoCases, 'proto', l.id, l.state);
        states.set(`proto:${lang.id}`, pst);
        protoLeaves.push([lang.id, ls.map((l) => l.id)]);
        const recs = new Map();
        const say = (st, en) => {
            const id = st === pst ? lang.id : ls.find((l) => l.state === st).id;
            if (!recs.has(id)) recs.set(id, recorder());
            return recs.get(id).say(st, en);
        };
        let out;
        try {
            const r = P.protoTexts(pst, ls, say);
            const idx = new Map(pst.entries.map((e, i) => [e, i]));
            for (const part of [r.short, r.long]) if (part) { part.proto.state = `$state:${lang.id}`; part.concepts = part.concepts.map((e) => idx.get(e)); }
            out = plain(r);
        } catch (e) { out = { $throw: e.message }; }
        protoCases.push({ fn: '$say', args: [lang.id, Object.fromEntries([...recs].map(([id, r]) => [id, r.rec]))], out: null });
        protoCases.push({ fn: 'protoTexts', args: [lang.id, ls.map((l) => ({ id: l.id, name: l.name }))], out });
        // fateOf: a spread of the proto's content words in every leaf
        const content = pst.entries.map((e, i) => [e, i]).filter(([e]) => ['n', 'v', 'adj', 'adv'].includes(e.pos) && e.gloss !== 'be');
        const step = Math.max(1, Math.floor(content.length / 150));
        const pick = content.filter((_, j) => j % step === 0).map(([, i]) => i);
        for (const l of ls) {
            const fates = pick.map((i) => { try { return plain(P.fateOf(pst, l.state, pst.entries[i])); } catch (e) { return { $throw: e.message }; } });
            protoCases.push({ fn: 'fateOf', args: [lang.id, l.id, pick], out: fates });
        }
        log(lang.id, `${ls.length} leaves, ${pick.length} words`);
    }
}

// Loans. The world's states carry none now (contact and modern words leave no `loan` on an entry), so slang's
// borrowing and fateOf's "replaced by a loan" are reached on copies of a few real states with loans put in.
if (K === 0) {
    const loanVariant = (st, k, rename) => ({
        ...st,
        entries: st.entries.map((e, i) => {
            if (i % k !== 0 || (rename ? false : !['n', 'adj'].includes(e.pos))) return e;
            const j = Math.floor(i / k);
            const loan = { from: j % 9 === 0 ? '' : `donor-${j % 4}`, kind: 'loan', year: j % 5 === 0 ? undefined : j % 2 ? -(j * 37) : j * 11 };
            if (j % 6 === 1) loan.learned = true;
            const out = { ...e, id: rename ? `loan:${e.id}` : e.id, loan };
            if (j % 7 === 3) out.faith = 'Ahrin';
            if (j % 8 === 5) out.core = true;
            return out;
        }),
    });
    const ids = mine.flatMap(([, living]) => living).filter((id) => states.get(id)).slice(0, 4);
    for (const id of ids) {
        const vid = `${id}#loans`;
        const st = loanVariant(states.get(id), 5, false);
        emitState(slangCases, 'slang', vid, st);
        for (const s of [`${id}|v`, g.int(0, 99999), 'x']) runCase(slangCases, 'slang', [vid, s], () => S.slang(st, s));
        slangCases.push({ fn: 'taboosAvoided', args: [vid], out: [...S.taboosAvoided(st)] });
    }
    for (const [pid, leafIds] of protoLeaves.slice(0, 2)) {
        const pst = states.get(`proto:${pid}`);
        for (const lid of leafIds.slice(0, 2)) {
            const vid = `${lid}#loans`;
            const st = loanVariant(states.get(lid), 3, true);
            emitState(protoCases, 'proto', vid, st);
            const content = pst.entries.map((e, i) => [e, i]).filter(([e]) => ['n', 'v', 'adj', 'adv'].includes(e.pos) && e.gloss !== 'be');
            const pick = content.filter((_, j) => j % 9 === 0).map(([, i]) => i);
            protoCases.push({ fn: 'fateOf', args: [pid, vid, pick], out: pick.map((i) => { try { return plain(P.fateOf(pst, st, pst.entries[i])); } catch (e) { return { $throw: e.message }; } }) });
        }
    }
}

write('slang', slangCases, path.join(OUT_DIR, `slang-${K}.json`));
write('proto-texts', protoCases, path.join(OUT_DIR, `proto-texts-${K}.json`));
log('done');
