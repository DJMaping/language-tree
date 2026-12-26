/**
 * The engine's functions the app and scripts call one at a time, run by the Rust engine (js/engine.wasm,
 * wasm/src/lib.rs `call`). The instance is made before this module's importers run, so every function is
 * synchronous, as the JavaScript it replaces was. (Whole languages are derived through js/rust-project.js.)
 */
import { loadEngine } from './engine-wasm.js';

const engine = await loadEngine();

/** The engine's sample rate (engine/src/speech/synth.rs RATE). */
export const RATE = 22050;

const stressed = new Map();
/** IPA with each word's beat marked by the language's stress rule: what a voice says. */
export function withStress(state, ipa) {
    if (!state?.phonotactics || !ipa) return ipa;
    const key = `${state.langId}|${ipa}`;
    let out = stressed.get(key);
    if (out === undefined) {
        out = engine.call('speech.withStress', { langId: state.langId, pt: state.phonotactics, ipa: String(ipa) });
        if (stressed.size > 5000) stressed.clear();
        stressed.set(key, out);
    }
    return out;
}

/** IPA said by the built-in formant synthesizer: samples at RATE. */
export const speak = (text, opts = {}) => Float32Array.from(engine.call('speech.speak', { ...opts, text: String(text) }));

/** Samples as a WAV file (16-bit, mono). */
export function wav(samples) {
    const b = new ArrayBuffer(44 + samples.length * 2), v = new DataView(b);
    const str = (o, s) => [...s].forEach((c, i) => v.setUint8(o + i, c.charCodeAt(0)));
    str(0, 'RIFF'); v.setUint32(4, 36 + samples.length * 2, true); str(8, 'WAVE'); str(12, 'fmt ');
    v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, 1, true); v.setUint32(24, RATE, true);
    v.setUint32(28, RATE * 2, true); v.setUint16(32, 2, true); v.setUint16(34, 16, true); str(36, 'data'); v.setUint32(40, samples.length * 2, true);
    for (let i = 0; i < samples.length; i++) v.setInt16(44 + i * 2, Math.max(-1, Math.min(1, samples[i])) * 32767, true);
    return new Uint8Array(b);
}

/** A state as the JSON the Rust engine reads: a Map as its [key, value] pairs, a Set as an array, no functions. */
export function plain(x) {
    if (x instanceof Map) return [...x].map(([k, v]) => [plain(k), plain(v)]);
    if (x instanceof Set) return [...x].map(plain);
    if (Array.isArray(x)) return x.map((v) => (typeof v === 'function' ? null : plain(v)));
    if (x && typeof x === 'object') {
        const o = {};
        for (const [k, v] of Object.entries(x)) if (typeof v !== 'function' && v !== undefined) o[k] = plain(v);
        return o;
    }
    return x;
}

/** A language's export files (engine/src/export): `want` of md, csv, pgd (bytes), json. */
export const exportFiles = (state, want, opts = {}) => engine.call('export.files', { state: plain(state), want, opts });
/** A language's sound changes from its parent stage, as a Lexurgy file. */
export const toLexurgy = (changeSet, parent, name) => engine.call('export.lexurgy', { changeSet: plain(changeSet), inventory: plain(parent.inventory), name });

/** The meanings a trade pidgin may have. */
export const PIDGIN_CONCEPTS = engine.call('pidgin.concepts', {});

/** The sign languages' tables, and their diagrams (engine/src/sign). */
export const SIGN = engine.call('sign.tables', {});
export const buildSignLanguages = (input) => engine.call('sign.build', input);
export const signSvg = (form, { width } = {}) => engine.call('sign.svg', { form, width });
export const handSvg = (hs, { pr, fg } = {}) => engine.call('sign.hand', { hs, pr, fg });

/** A state's words with each sound they use written once and their forms as indices into that list. */
function packed(entries) {
    const at = new Map(), phonemes = [];
    // shared by what it is, not only by being the same object (a JS engine state holds a copy of a sound per word)
    const same = new Map();
    const index = (p) => {
        let i = at.get(p);
        if (i === undefined) {
            const what = JSON.stringify(p);
            i = same.get(what) ?? phonemes.push(p) - 1;
            same.set(what, i);
            at.set(p, i);
        }
        return i;
    };
    return { entries: entries.map((e) => plain(e.form ? { ...e, form: e.form.map(index) } : e)), phonemes };
}

/** A language the translator reads, sent to the engine once; the few used last are kept there (each is some tens of megabytes). */
const KEPT = 8;
const keys = new WeakMap();
let held = [], nextKey = 1, instance = engine.instance();
function keyOf(state) {
    if (instance !== engine.instance()) { held = []; instance = engine.instance(); }   // a fresh instance holds nothing
    let key = keys.get(state);
    if (key != null && held.includes(key)) {
        held.splice(held.indexOf(key), 1);
    } else {
        keys.set(state, key ??= nextKey++);
        const { langId, entries, paradigm, syntax, phonotactics, romanisation, spellings } = state;
        engine.call('state.load', { key, state: { ...plain({ langId, paradigm, syntax, phonotactics, romanisation, spellings }), ...packed(entries) } });
        while (held.length >= KEPT) engine.call('state.drop', { key: held.shift() });
    }
    held.push(key);
    return key;
}

/** The translator (engine/src/text/translate): English, or its analysis, in the language's words. */
export const translate = (state, english, options = {}) => engine.call('translate', { key: keyOf(state), english, options });
/** The engine instance's memory (it only grows). */
export const memory = () => engine.memoryBytes();
export const analyseEnglish = (english) => engine.call('analyseEnglish', { english });
export const grammarNotes = (state) => engine.call('grammarNotes', { key: keyOf(state) });
export const readBack = (state, text) => engine.call('readBack', { key: keyOf(state), text });

// ── names (engine/src/lexicon/world_names.rs): people, place names, the archaic layer ──

const NAMES_KEPT = 64;   // only the words and grammar go across, so these are far smaller than a translator's language
const nameKeys = new WeakMap();
let names = [], nextName = 1, namesIn = engine.instance();
function nameKey(state) {
    if (namesIn !== engine.instance()) { names = []; namesIn = engine.instance(); }
    let key = nameKeys.get(state);
    if (key != null && names.includes(key)) {
        names.splice(names.indexOf(key), 1);
    } else {
        nameKeys.set(state, key ??= nextName++);
        const { langId, phonotactics, romanisation, spellings, inventory, syntax, affixes } = state;
        engine.call('names.load', { key, state: {
            // no name is made from an inflected form (a paradigm cell), and they are most of a language's entries
            ...plain({ langId, phonotactics, romanisation, inventory, syntax, affixes }), ...packed(state.entries.filter((e) => !e.paradigm)),
            ...(spellings instanceof Map ? { spellings: [...spellings] } : {}),
            nodeName: state.node?.name, paradigmType: state.paradigm?.categories?.type,
        } });
        while (names.length >= NAMES_KEPT) engine.call('names.drop', { key: names.shift() });
    }
    names.push(key);
    return key;
}

/**
 * A language's line, its states where each daughter left it, and its sound changes, sent over for Rust to coin along.
 */
function lineOf(project, model, id, { ends = false } = {}) {
    const chain = [];
    for (let n = model.byId.get(id); n; n = n.parentId ? model.byId.get(n.parentId) : null) chain.unshift(n);
    const at = {}, changes = {}, states = {};
    // for the archaic layer, each ancestor as it ended too: what became of its words is read against that
    for (let i = 0; ends && i + 1 < chain.length; i++) {
        const state = project.stateOf(chain[i].id);
        if (state) states[chain[i].id] = nameKey(state);
    }
    for (let i = 0; i + 1 < chain.length; i++) {
        const year = chain[i + 1].born;
        const state = year == null ? null : project.lineageAtYear(chain[i].id, year);
        if (state) at[`${chain[i].id}@${year}`] = nameKey(state);
    }
    for (const node of chain.slice(1)) {
        const cs = project.changeSetOf(node.id);
        if (cs) changes[node.id] = { childId: cs.childId, rules: plain(cs.rules) };
    }
    const target = project.stateOf(id);
    // asked last, so the target is the newest kept and none of the line is let go before it is read
    return { nodes: chain.map(({ id: n, parentId, born, name }) => ({ id: n, parentId, born, name })), states: target ? { ...states, [id]: nameKey(target) } : states, at, changes };
}

/**
 * A language's naming customs as they stood in `year`: `{ customs, text }`, the family's custom with the language's
 * own history over it (customs.history). `seedOf(id)` is a language's family seed, `genitiveOf(id)` its word order.
 */
export function namingFor(model, id, year, { seedOf, genitiveOf }) {
    const seeds = Object.fromEntries(model.languages.map((l) => [l.id, seedOf(l.id)]));
    const genitive = {};
    for (;;) {
        const out = engine.call('names.customsFrom', { languages: model.languages, borrowings: model.borrowings || [], seeds, genitive, id, year });
        if (!out.need) return out;
        for (const lang of out.need) genitive[lang] = genitiveOf(lang) ?? null;
    }
}

export const peopleIn = (state, customs, { count, sex = 'mixed', year = 1765, seed }) =>
    engine.call('names.peopleIn', { key: nameKey(state), customs, count, sex, year, seed });

/** Town and river names of a language; founders, where given, are `count` people of each coining stage. */
export const placesOf = (project, model, id, { seed, count, real, country, founders = null }) =>
    engine.call('names.placesIn', { project: lineOf(project, model, id), id, seed, count, real, country, founders });

/** How deep in the lineage each kind of name is coined, and what to say of it. */
export const STRATA = engine.call('names.strata', {});

/** The archaic layer: names coined along the lineage, oldest first. */
export const nameLayer = (project, model, id, { seed, kinds, count }) => {
    const t0 = performance.now(); const line = lineOf(project, model, id, { ends: true }); const t1 = performance.now();
    const r = engine.call('names.layer', { project: line, id, seed, kinds, count });
    globalThis.TIMING = (`TIMING ${id} line ${(t1 - t0).toFixed(0)} layer ${(performance.now() - t1).toFixed(0)} states ${Object.keys(line.states).length + Object.keys(line.at).length}`);
    return r;
};

/** A name for one thing of a language, or null. */
export const nameIn = (state, { seed, kind }) => engine.call('names.generate', { key: nameKey(state), seed, kind });
