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
