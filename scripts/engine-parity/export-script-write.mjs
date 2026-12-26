/**
 * Parity export for js/engine/script/{adopt,write,adapt,use}.js (engine/README.md):
 *
 *   node --max-old-space-size=12000 scripts/engine-parity/export-script-write.mjs [--full] [--no-build]
 *
 * writes target/engine-parity/script-write.json (cases "<module>.<function>") and script-write-data.json (the
 * scripts and their history, as the app loads them). Inputs:
 *   - the build itself: scripts/build-scripts.js runs with adopt.js and write.js wrapped (its one write, to
 *     data/scripts.json, is swallowed), and every inventScript and adoptScript it makes (real donors, real states
 *     at the stage's year), and the writeWord calls it makes, are recorded;
 *   - the app's side: data/scripts.json with data/history/script-history.json, every language's script by year,
 *     and real states (scripts/world.js) for every family, each written whole: every entry of its lexicon in the
 *     script it writes (adapted to it), wordSvg for each, whole passages, and every alphabet, abjad and abugida
 *     adapted to it.
 * Big outputs (an adapted stage, an SVG) are compared by hashString of their JSON (cyrb53, rng.js) and in full on a
 * fixed sample; --full writes them all in full.
 */
import module from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { plain, YEAR } from './plain.mjs';
import { Phonemes } from './pack.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const FULL = process.argv.includes('--full');
const NO_BUILD = process.argv.includes('--no-build');
const cases = [];
const copy = (x) => JSON.parse(JSON.stringify(plain(x)));
const T0 = Date.now();
const log = (...a) => console.log(`[${((Date.now() - T0) / 1000).toFixed(0)}s]`, ...a);

// ---------------------------------------------------------------------------------------------------------------
// Wrap adopt.js and write.js (as capture.mjs does): record the calls the build makes
// ---------------------------------------------------------------------------------------------------------------
const rec = { inventScript: [], adoptScript: [], writeWord: [], firstSyllable: [] };
let recording = false;
globalThis.__swRecord = (fn, args, call) => {
    if (!recording || !rec[fn]) return call();
    const out = call();
    // a written sign as its index in the stage as it stood (the build replaces the stage's signs later)
    rec[fn].push({ args, out: fn === 'writeWord' ? out.map((x) => ({ ...x, sign: args[5].signs.indexOf(x.sign) })) : copy(out) });
    return out;
};
// snapshot the arguments BEFORE the call where they are mutated later (the build pushes signs into a stage)
const snapBefore = { adoptScript: (a) => [{ ...a[0], donor: copy(a[0].donor) }], writeWord: (a) => [slimWStage(a[0]), copy(a[1]), a[2] ?? null, a[3] ? copy(a[3]) : null, a[4] ? copy(a[4]) : null, a[0]] };
globalThis.__swSnap = (fn, args) => (recording && snapBefore[fn] ? snapBefore[fn](args) : args);
module.registerHooks({
    resolve(spec, ctx, next) {
        const r = next(spec, ctx);
        const want = !r.url.includes('?') && (r.url.endsWith('/js/engine/script/adopt.js') || r.url.endsWith('/js/engine/script/write.js'));
        return want ? { ...r, url: r.url + '?sw-wrap', shortCircuit: true } : r;
    },
    load(url, ctx, next) {
        if (!url.endsWith('?sw-wrap')) return next(url, ctx);
        const base = url.slice(0, -'?sw-wrap'.length);
        const src = fs.readFileSync(fileURLToPath(base), 'utf8');
        const fns = [...src.matchAll(/^export function (\w+)/gm)].map((m) => m[1]);
        const consts = [...src.matchAll(/^export const (\w+)/gm)].map((m) => m[1]);
        let code = `import * as M from ${JSON.stringify(base + '?orig')};\nconst R = globalThis.__swRecord, S = globalThis.__swSnap;\n`;
        for (const f of fns) code += `export function ${f}(...a) { const s = S(${JSON.stringify(f)}, a); return R(${JSON.stringify(f)}, s, () => M.${f}(...a)); }\n`;
        for (const c of consts) code += `export const ${c} = M.${c};\n`;
        if (/^export \{ similarity \}/m.test(src)) code += 'export const similarity = M.similarity;\n';
        if (/^export \{ wordSvg \}/m.test(src)) code += 'export const wordSvg = M.wordSvg;\n';
        return { format: 'module', source: code, shortCircuit: true };
    },
});

const { derive, hashString } = await import('../../js/engine/rng.js');
const AD = await import('../../js/engine/script/adopt.js');
const WR = await import('../../js/engine/script/write.js');
const AP = await import('../../js/engine/script/adapt.js');
const US = await import('../../js/engine/script/use.js');
const DI = await import('../../js/engine/script/direction.js');
const { hydrate } = await import('../../js/engine/script/strokes.js');
const { parseWord } = await import('../../js/engine/features.js');
const { stateInWorld } = await import('../world.js');

// ---------------------------------------------------------------------------------------------------------------
// States, sent once each (packed: each phoneme once)
// ---------------------------------------------------------------------------------------------------------------
const stateKeys = new Map();   // state object -> key
const slimEntry = (e, ph) => ({ id: e.id, gloss: e.gloss ?? null, ipa: e.ipa ?? null, form: Array.isArray(e.form) ? ph.form(plain(e.form)) : null, core: !!e.core, rank: e.rank ?? null,
    retired: !!e.retired, paradigm: !!e.paradigm, sameWordAs: !!e.sameWordAs, domain: e.domain ?? null });
/** `keep(e, i)`: which entries go (all by default); order is kept. */
function sendState(st, key, keep = null) {
    const ph = new Phonemes();
    const o = { langId: st.langId, consonants: st.inventory ? ph.form(plain(st.inventory.consonants)) : null, vowels: st.inventory ? ph.form(plain(st.inventory.vowels)) : null,
        phonotactics: st.phonotactics === undefined ? '$undefined' : plain(st.phonotactics), entries: st.entries.filter((e, i) => !keep || keep(e, i)).map((e) => slimEntry(e, ph)) };
    o.phonemes = ph.list;
    cases.push({ fn: 'state.set', args: [key, o], out: null });
}
/** A state the adoption reads: the first 300 core words (scriptKind) and every word for a concept a sign may have. */
const DRAWABLE = new Set((await import('../../js/engine/script/pictograms.js')).DRAWABLE);
function adoptKeep(st, concepts) {
    let core = 0;
    const want = new Set([...DRAWABLE, ...concepts]);
    const first = new Set();
    for (const e of st.entries) if (e.core && !e.retired && !e.paradigm && e.form?.length && core++ < 300) first.add(e);
    return (e) => first.has(e) || want.has(e.gloss);
}
function keyOfState(st, concepts) {
    if (!stateKeys.has(st)) { const k = `${st.langId}#${stateKeys.size}`; stateKeys.set(st, k); sendState(st, k, adoptKeep(st, concepts)); }
    return stateKeys.get(st);
}

// ---------------------------------------------------------------------------------------------------------------
// 1. The build
// ---------------------------------------------------------------------------------------------------------------
function slimWStage(st) {
    const keep = ['type', 'inherent', 'digraphs', 'logoMark', 'consonantSigns', 'determinatives', 'derived'];
    const o = {};
    for (const k of keep) if (st[k] !== undefined) o[k] = copy(st[k]);
    o.signs = st.signs.map((x) => { const s = { id: x.id, value: x.value ?? null }; if (x.loans) s.loans = x.loans; if (x.upperPath) s.upperPath = x.upperPath; return copy(s); });
    return o;
}
const SEED = 'scripts/0001';
if (!NO_BUILD) {
    const real = fs.writeFileSync;
    let swallowed = null;
    fs.writeFileSync = (p, d, ...r) => { if (path.resolve(String(p)).startsWith(path.join(root, 'data'))) { swallowed = d; return undefined; } return real(p, d, ...r); };
    recording = true;
    log('build-scripts.js (its write swallowed) ...');
    await import('../build-scripts.js');
    recording = false;
    fs.writeFileSync = real;
    log(`build done; recorded ${rec.inventScript.length} inventScript, ${rec.adoptScript.length} adoptScript, ${rec.writeWord.length} writeWord`);
    if (swallowed) {
        const a = JSON.parse(swallowed), b = JSON.parse(fs.readFileSync(path.join(root, 'data/scripts.json'), 'utf8'));
        a.generatedAt = b.generatedAt;
        log(JSON.stringify(a) === JSON.stringify(b) ? 'the build gives data/scripts.json as it is' : 'note: the build differs from data/scripts.json (the languages changed since it was built)');
    }
    // inventScript and adoptScript, each replayed (rng = derive(SEED, id), as the build makes it) to check the record
    let bad = 0;
    const concepts = new Set(rec.adoptScript.flatMap(({ args }) => args[0].donor.signs.map((x) => x.concept).filter(Boolean)));
    for (const { args, out } of rec.inventScript) {
        const o = args[0];
        const opts = { ...o }; delete opts.state; delete opts.rng;
        const key = keyOfState(o.state, concepts);
        const again = copy(AD.inventScript({ ...copy(opts), state: o.state, rng: derive(SEED, o.id) }));
        if (JSON.stringify(again) !== JSON.stringify(out)) { bad++; continue; }
        cases.push({ fn: 'adopt.inventScript', args: [copy(opts), key, [SEED, o.id]], out });
    }
    for (const { args, out } of rec.adoptScript) {
        const o = args[0];
        const opts = { ...o }; delete opts.state; delete opts.rng; delete opts.donor;
        const donor = copy(o.donor);
        const key = keyOfState(o.state, concepts);
        const again = copy(AD.adoptScript({ ...copy(opts), donor: copy(donor), state: o.state, rng: derive(SEED, o.id) }));
        if (JSON.stringify(again) !== JSON.stringify(out)) { bad++; continue; }
        const dk = 'donor:' + o.id;
        cases.push({ fn: 'adopt.setDonor', args: [dk, donor], out: null });
        cases.push({ fn: 'adopt.adoptScript', args: [copy(opts), dk, key, [SEED, o.id]], out });
        // the same donor taken up by other languages, on parity seeds
        globalThis.__donors = (globalThis.__donors || []).concat([{ id: o.id, dk, donor }]);
    }
    if (bad) log(`WARNING: ${bad} recorded inventScript/adoptScript calls did not replay with derive(SEED, id); left out`);
    // the build's writeWord calls (fillGaps, the flags): the stage as it stood, sent once per distinct stage
    const sent = new Map();
    for (const { args, out } of rec.writeWord) {
        const [st, form, concept, pt, opts, live] = args;
        const sk = JSON.stringify(st);
        if (!sent.has(sk)) { sent.set(sk, `build#${sent.size}`); cases.push({ fn: 'write.setStage', args: [sent.get(sk), st], out: null }); }
        cases.push({ fn: 'write.writeWord', args: [sent.get(sk), form, concept, pt, opts], out });
    }
    for (const { args, out } of rec.firstSyllable.slice(0, 3000)) cases.push({ fn: 'adopt.firstSyllable', args: [copy(args[0])], out });
}

// ---------------------------------------------------------------------------------------------------------------
// 2. The app's side
// ---------------------------------------------------------------------------------------------------------------
const SCRIPTS = JSON.parse(fs.readFileSync(path.join(root, 'data/scripts.json'), 'utf8'));
const HISTORY = JSON.parse(fs.readFileSync(path.join(root, 'data/history/script-history.json'), 'utf8'));
const dataFile = path.join(root, 'target/engine-parity/script-write-data.json');
fs.mkdirSync(path.dirname(dataFile), { recursive: true });
fs.writeFileSync(dataFile, JSON.stringify({ stages: SCRIPTS.stages, history: HISTORY }));
cases.push({ fn: 'use.load', args: ['target/engine-parity/script-write-data.json'], out: null });
const DATA = { ...SCRIPTS, stages: SCRIPTS.stages, history: HISTORY };
for (const st of DATA.stages) if (st.logographic) hydrate(st);     // as loadScripts does
const NOHIST = { stages: SCRIPTS.stages.map((s) => s) };
const doc = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
const byLang = new Map(doc.languages.map((l) => [l.id, l]));
const parents = Object.fromEntries(doc.languages.filter((l) => l.parentId).map((l) => [l.id, l.parentId]));
cases.push({ fn: 'use.parents', args: [parents], out: null });
const parentOf = (x) => byLang.get(x)?.parentId;
const idx = (st) => DATA.stages.indexOf(st);
// (the stage written in: its index, else -1 with its hash; a turn (direction.js) where the language writes it turned)
const ofOut = (r, base) => (r ? { stage: base.stages.indexOf(r.stage) >= 0 ? base.stages.indexOf(r.stage) : -1, adaptedFor: r.stage.adaptedFor ?? null, via: r.via, reason: r.reason, since: r.since,
    turn: r.turn ?? null, turnedFor: r.stage.turnedFor ?? null, direction: r.stage.direction ?? null, hash: base.stages.indexOf(r.stage) >= 0 ? null : hashString(JSON.stringify(r.stage)) } : null);

// scriptOf without a state, every language, many years; with history and without (the fallback)
const YEARS = [-7000, -3000, -1500, -500, 0, 300, 700, 1000, 1300, 1500, 1700, 1765];
for (const l of doc.languages) {
    for (const y of YEARS) {
        cases.push({ fn: 'use.scriptOf', args: [l.id, y, true], out: ofOut(US.scriptOf(DATA, l.id, y, parentOf), DATA) });
        if (y === 1765 || y === 0) cases.push({ fn: 'use.scriptOf', args: [l.id, y, false], out: ofOut(US.scriptOf(NOHIST, l.id, y, parentOf), NOHIST) });
    }
}
// stageInForce on every event of the history, at its year and later ones
{
    const r = derive('parity', 'script-write', 'stageInForce');
    for (const [lang, evs] of Object.entries(HISTORY.languages)) for (const ev of evs) for (const y of [ev.year, ev.year + r.int(0, 900), 1765, ev.year - 1]) {
        const s = US.stageInForce(DATA, ev, y, lang, parentOf);
        cases.push({ fn: 'use.stageInForce', args: [ev, y, lang], out: s ? idx(s) : null });
    }
}
log(`scriptOf / stageInForce: ${cases.length} cases so far`);

// languages, every family: up to four written ones each (the 'own' first, then other reasons), and a few unwritten
const rootOf = (id) => { let l = byLang.get(id); while (l.parentId && byLang.get(l.parentId)) l = byLang.get(l.parentId); return l.id; };
const fams = new Map();
for (const l of doc.languages) {
    if (l.died != null && l.died < 1765) continue;
    const r = rootOf(l.id);
    if (!fams.has(r)) fams.set(r, []);
    const sc = US.scriptOf(DATA, l.id, 1765, parentOf);
    fams.get(r).push({ id: l.id, sc });
}
const chosen = [];
for (const [, ls] of fams) {
    const written = ls.filter((x) => x.sc);
    const pick = [];
    const reasons = new Set();
    for (const x of [...written.filter((x) => x.sc.reason === 'own'), ...written]) {
        if (pick.length >= 4 || pick.includes(x)) continue;
        if (pick.length && reasons.has(x.sc.reason + x.sc.stage.type) && written.length > 4) continue;
        pick.push(x); reasons.add(x.sc.reason + x.sc.stage.type);
    }
    if (!written.length && ls.length) pick.push(ls[0]);
    chosen.push(...pick.map((x) => x.id));
}
log(`languages: ${chosen.length} from ${fams.size} families: ${chosen.join(' ')}`);

const LETTERS = DATA.stages.filter((s) => ['alphabet', 'abjad', 'abugida'].includes(s.type) && !s.logographic);
const OTHER = ['are-mod', 'are-hiero', 'alz-cursive', 'alz-bone', 'alz-proto', 'qu-glyph', 'dah-mod', 'dah-oracle', 'kas-mod', 'san'].map((id) => DATA.stages.find((s) => s.id === id)).filter(Boolean);
const wcode = (x, st) => { const i = st.signs.indexOf(x.sign); return x.bare || x.mark !== undefined || x.capital ? [i, x.reading, x.bare ? 1 : 0, x.mark ?? 0, x.capital ? 1 : 0] : [i, x.reading]; };
let nState = 0;
for (const lang of chosen) {
    const st = stateInWorld(lang, YEAR);
    if (!st) continue;
    const key = `app:${lang}`;
    sendState(st, key);
    const r = derive('parity', 'script-write', 'lang', lang);
    const forms = st.entries.filter((e) => e.form?.length);
    // adopt: firstSyllable, featureDist, scriptKind, inventScript, MARKS
    for (const e of r.sample(forms, 200)) cases.push({ fn: 'adopt.firstSyllable', args: [copy(e.form)], out: AD.firstSyllable(e.form) });
    const inv = [...st.inventory.consonants, ...st.inventory.vowels];
    for (const p of inv) cases.push({ fn: 'adapt.plainOf', args: [p.ipa], out: AP.plainOf(p.ipa) });
    for (const e of r.sample(forms, 50)) cases.push({ fn: 'adapt.plainOf', args: [e.ipa ?? null], out: AP.plainOf(e.ipa) });
    for (let i = 0; i < 300; i++) { const a = r.pick(inv), b = r.pick(inv); cases.push({ fn: 'adopt.featureDist', args: [copy(a), copy(b)], out: AD.featureDist(a, b) }); }
    {
        const base = (ipa) => ipa.replace(/[˥-˩ːʰʼ̞̃]/gu, '');
        const cons = st.inventory.consonants.map((c) => base(c.ipa)).filter((x, i, a) => a.indexOf(x) === i), vows = st.inventory.vowels.map((v) => base(v.ipa)).filter((x, i, a) => a.indexOf(x) === i);
        cases.push({ fn: 'adopt.scriptKind', args: [key], out: AD.scriptKind(st, cons, vows) });
    }
    for (const [k, o] of [{ id: 'x-' + lang }, { id: 'y-' + lang, byUse: true, frame: 'round', vary: 0.04, ductus: 'relief', direction: 'rtl', name: 'Y', year: -100 }, { id: 'z', maxSigns: 12, byUse: true }].entries()) {
        cases.push({ fn: 'adopt.inventScript', args: [o, key, ['parity', 'invent', lang, String(k)]], out: copy(AD.inventScript({ ...o, state: st, rng: derive('parity', 'invent', lang, String(k)) })) });
    }
    // adoptScript: the build's donors taken up by this language, on parity seeds
    for (const [k, d] of (globalThis.__donors || []).entries()) {
        if (!r.bool(0.25)) continue;
        const o = { id: `p-${lang}-${k}`, name: 'P', year: 500, direction: r.pick([null, 'ltr', 'rtl', 'ttb', 'boustrophedon']), reform: r.bool(0.2), kind: r.pick([null, null, 'abjad', 'abugida', 'alphabet']) };
        const rp = ['parity', 'adopt', lang, String(k)];
        let out;
        try { out = copy(AD.adoptScript({ ...o, donor: copy(d.donor), state: st, rng: derive(...rp) })); } catch (e) { out = { $throw: e.message }; }
        cases.push({ fn: 'adopt.adoptScript', args: [o, d.dk, key, rp], out });
    }
    // adapt: every alphabet, abjad and abugida, as this language writes it
    for (const [k, s] of LETTERS.entries()) {
        const g = AP.gaps(s, st);
        cases.push({ fn: 'adapt.gaps', args: [idx(s), key], out: { missing: g.missing, unused: g.unused.map((x) => s.signs.indexOf(x)) } });
        const a = AP.adaptStage(s, st);
        const full = FULL || (nState * 7 + k) % 40 === 0;
        cases.push({ fn: 'adapt.adaptStage', args: [idx(s), key, full], out: a === s ? '$same' : full ? { full: a } : { hash: hashString(JSON.stringify(a)), len: JSON.stringify(a).length } });
        if (k % 9 === 0) { const c = AP.coverage(s, st); cases.push({ fn: 'adapt.coverage', args: [idx(s), key], out: { ...c, adapted: c.adapted === s ? '$same' : c.adapted.adaptedFor } }); }
    }
    // adaptStage with a turn (direction.js): every letter stage, turned each way
    for (const [k, s] of LETTERS.entries()) {
        if ((nState + k) % 3) continue;
        for (const turn of [{ turn: 'mirror', across: 'ltr', era: 'epigraphic' }, { turn: 'rotate', across: r.pick(['ltr', 'rtl']), era: 'manuscript' }]) {
            const a = AP.adaptStage(s, st, undefined, { turn });
            const full = FULL || (nState * 5 + k) % 30 === 0;
            cases.push({ fn: 'adapt.adaptStageTurned', args: [idx(s), key, turn, full], out: a === s ? '$same' : full ? { full: a } : { hash: hashString(JSON.stringify(a)), len: JSON.stringify(a).length } });
        }
    }
    // the script it writes in 1765 (and earlier), adapted: its whole lexicon written, and the SVGs
    for (const y of [1765, 1200, 600]) {
        const sc = US.scriptOf(DATA, lang, y, parentOf, st);
        cases.push({ fn: 'use.scriptOf', args: [lang, y, true, key], out: ofOut(sc, DATA) });
    }
    const sc = US.scriptOf(DATA, lang, 1765, parentOf, st);
    const targets = [];
    if (sc) targets.push({ stage: sc.stage, adapt: sc.turn ? { turn: sc.turn } : true, base: US.scriptOf(DATA, lang, 1765, parentOf).stage });
    for (const s of OTHER) if (r.bool(0.5)) targets.push({ stage: s, adapt: false, base: s });
    for (let k = 0; k < 2; k++) { const s = r.pick(LETTERS); targets.push({ stage: AP.adaptStage(s, st), adapt: true, base: s }); }
    for (const [ti, t] of targets.entries()) {
        const stage = t.stage;
        const all = ti === 0 ? forms : r.sample(forms, 400);
        const ids = all.map((e) => st.entries.indexOf(e));
        const written = all.map((e) => WR.writeWord(stage, e.form, e.gloss, st.phonotactics, { domain: e.domain }));
        cases.push({ fn: 'write.lexicon', args: [idx(t.base), key, t.adapt, ids, {}], out: written.map((w) => w.map((x) => wcode(x, stage))) });
        // without the concept, and capitals
        const some = ids.filter((_, i) => i % 7 === 0);
        cases.push({ fn: 'write.lexicon', args: [idx(t.base), key, t.adapt, some, { noConcept: true, capital: true }], out: some.map((i) => WR.writeWord(stage, st.entries[i].form, null, st.phonotactics, { capital: true }).map((x) => wcode(x, stage))) });
        // a word each, full, for the shape of the objects
        for (const i of some.slice(0, 20)) { const e = st.entries[i]; cases.push({ fn: 'write.writeWordFull', args: [idx(t.base), key, t.adapt, i], out: WR.writeWord(stage, e.form, e.gloss, st.phonotactics, { domain: e.domain }).map((x) => ({ ...x, sign: stage.signs.indexOf(x.sign) })) }); }
        // the SVGs: each word alone at a size, hashed (a sample in full)
        const sizes = [48, 24, 20, 34];
        const svgs = written.map((w, i) => { const v = w.length ? US.wordSvg(stage, w, sizes[i % 4]) : null; return v == null ? null : FULL || i % 50 === 0 ? v : hashString(v); });
        cases.push({ fn: 'write.svgs', args: [idx(t.base), key, t.adapt, ids, sizes, FULL], out: svgs });
        // phrases: six words at a time, with gaps
        const phrases = [];
        for (let i = 0; i + 6 <= written.length && phrases.length < 60; i += 37) phrases.push(written.slice(i, i + 6).filter((w) => w.length));
        const lay = phrases.map((p, i) => {
            const L = WR.layoutWritten(stage, p, sizes[i % 4], i % 3 ? 0.08 : 0.15);
            return { items: L.items.map((it) => ({ dot: !!it.dot, at: it.at, word: it.word ?? null, place: L.place(it), box: it.box ?? null })), headlines: L.headlines, k: L.k, w: L.w, h: L.h };
        });
        cases.push({ fn: 'write.layout', args: [idx(t.base), key, t.adapt, phrases.map((p) => p.map((w) => written.indexOf(w))), ids, sizes], out: lay });
        cases.push({ fn: 'write.phraseSvg', args: [idx(t.base), key, t.adapt, phrases.map((p) => p.map((w) => written.indexOf(w))), ids, sizes, FULL], out: phrases.map((p, i) => { const v = US.wordSvg(stage, p, sizes[i % 4], i % 3 ? 0.08 : 0.15); return FULL || i % 10 === 0 ? v : hashString(v); }) });
    }
    // writePassage: sentences of the lexicon's words, as the translator gives them
    if (sc) {
        const base = US.scriptOf(DATA, lang, 1765, parentOf).stage;
        for (let k = 0; k < 30; k++) {
            const words = Array.from({ length: r.int(1, 9) }, () => { const e = r.pick(st.entries); return r.bool(0.1) ? { form: [], entryId: null } : { form: e.form, entryId: r.bool(0.9) ? e.id : 'nope' }; });
            const out = US.writePassage(base, st, words);
            const ad = AP.adaptStage(base, st);
            cases.push({ fn: 'use.writePassage', args: [idx(base), key, words.map((w) => ({ form: copy(w.form), entryId: w.entryId }))], out: out.map((w) => w.map((x) => wcode(x, ad))) });
        }
    }
    nState++;
    log(`${lang}: ${cases.length} cases`);
}

// MARKS on real glyphs and the pictures
{
    const r = derive('parity', 'script-write', 'marks');
    const PIC = await import('../../js/engine/script/pictograms.js');
    const gl = [...PIC.DRAWABLE.map((c) => PIC.pictogram(c)), ...LETTERS.flatMap((s) => s.signs.filter(() => r.bool(0.03)).map((x) => ({ strokes: x.strokes })))];
    for (const [i, g] of gl.entries()) cases.push({ fn: 'adopt.MARKS', args: [i % AD.MARKS.length, copy(g)], out: copy(AD.MARKS[i % AD.MARKS.length].apply(copy(g))) });
    cases.push({ fn: 'adopt.MARKS.labels', args: [], out: AD.MARKS.map((m) => m.label) });
    for (const x of [null, '', 'a˥˩', 'tʰʲʷʼ', 'ãː', 'e̞', 'ʃ', '𝔞x']) cases.push({ fn: 'adapt.plainOf', args: [x], out: AP.plainOf(x) });
}
// writeWord on odd words: sounds no script has, empty forms, single sounds
{
    const r = derive('parity', 'script-write', 'odd');
    const ODD = ['ʘ', 'ǀ', 'ɓa', 'ŋ͡m', 'tʃʰ', 'ɨ˥', 'a', 'aa', 'ʔ', 'ʕa', 'mː', 'ɬ', 'qʷ', 'ɮ', 'ʈʂ', 'ẽ', 'y', 'ɯ', 'ʁ', 'ɢ', 'xʷa', 'kʼ', 'ç', 'ʝ', 'ɱ', 'ʙ', 'ʀ', 'ɺ', 'ʋ', 'ɻ'];
    const sts = DATA.stages;
    for (const s of sts) {
        for (let k = 0; k < 8; k++) {
            const w = r.pick(ODD);
            let p; try { p = parseWord(w); } catch { continue; }
            const concept = r.bool(0.3) ? r.pick(['sun', 'water', 'king', 'nope', '']) : null, domain = r.pick(['', 'animal', 'person', null]), capital = r.bool(0.5);
            cases.push({ fn: 'write.writeWordData', args: [idx(s), copy(p), concept, domain, capital], out: WR.writeWord(s, p, concept, undefined, { capital, domain }).map((x) => ({ ...x, sign: s.signs.indexOf(x.sign) })) });
        }
    }
}

// direction.js: the table, every stage's age, a turn for every stage under many keys, every stage turned
{
    const r = derive('parity', 'script-write', 'direction');
    cases.push({ fn: 'direction.consts', args: [], out: { EARTH_CASES: DI.EARTH_CASES, RATES: DI.RATES } });
    for (const s of DATA.stages) {
        cases.push({ fn: 'direction.eraOf', args: [idx(s)], out: DI.eraOf(s) });
        for (let k = 0; k < 12; k++) { const key = `${s.line ?? s.id}|${r.pick(doc.languages).id}`; cases.push({ fn: 'direction.turnOnAdoption', args: [idx(s), key, k % 3 ? US.TURN_SEED : 'other-seed'], out: DI.turnOnAdoption(s, key, k % 3 ? US.TURN_SEED : 'other-seed') }); }
        for (const t of [null, { turn: 'mirror', across: 'ltr' }, { turn: 'mirror', across: 'rtl' }, { turn: 'rotate', across: 'ltr' }, { turn: 'rotate', across: 'rtl' }]) {
            cases.push({ fn: 'direction.turnedDirection', args: [idx(s), t], out: DI.turnedDirection(s, t) ?? '$undefined' });
            if (!t || !s.signs) continue;
            const full = FULL || r.bool(0.05);
            const a = DI.turnStage(s, t, 'lang-x');
            cases.push({ fn: 'direction.turnStage', args: [idx(s), t, 'lang-x', full], out: a === s ? '$same' : full ? { full: a } : { hash: hashString(JSON.stringify(a)), len: JSON.stringify(a).length } });
        }
    }
    cases.push({ fn: 'direction.turnOnAdoption', args: [null, 'k', 's'], out: DI.turnOnAdoption(null, 'k', 's') });
    for (const st of [{ direction: 'ltr' }, { direction: 'rtl', ductus: 'pen' }, { direction: 'ttb', ductus: 'type' }, { direction: 'boustrophedon' }, { ductus: 'brush' }, { direction: 'btt', ductus: 'roman' }]) {
        for (const k of ['a|b', 'c|d', 'e|f', 'g|h', 'i|j', 'k|l']) cases.push({ fn: 'direction.turnOnAdoptionObj', args: [st, k], out: DI.turnOnAdoption(st, k, US.TURN_SEED) });
    }
}

const outFile = path.join(root, YEAR === undefined ? 'target/engine-parity/script-write.json' : `target/engine-parity/script-write-y${YEAR}.json`);
fs.writeFileSync(outFile, JSON.stringify({ module: 'script-write', cases }));
log(`script-write: ${cases.length} cases -> ${outFile}`);
process.exit(0);
