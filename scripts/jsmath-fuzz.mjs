/**
 * Fuzz cases for engine/src/jsmath.rs and js.rs: V8's own answers for Math.* (and String(x), toFixed, localeCompare)
 * on fixed pseudo-random inputs, for the Rust test to recompute bit for bit.
 *
 *   node scripts/jsmath-fuzz.mjs [N=1000000]
 *   cargo test -p andah-engine --release --test jsmath_fuzz -- --nocapture
 *
 * Writes target/jsmath-fuzz/<fn>.bin: little-endian f64 records (args..., result).
 */
import fs from 'node:fs';
import { derive } from '../js/engine/rng.js';
import * as F from '../js/engine/features.js';

const N = Number(process.argv[2] || 1e6);
const dir = 'target/jsmath-fuzz';
fs.mkdirSync(dir, { recursive: true });
const g = derive('jsmath-fuzz');
const buf = new ArrayBuffer(8), f64 = new Float64Array(buf), u32 = new Uint32Array(buf);
/** Any double at all, from its bits. */
const anyBits = () => { u32[0] = (g.next() * 4294967296) >>> 0; u32[1] = (g.next() * 4294967296) >>> 0; return f64[0]; };
const pick = (a) => a[Math.floor(g.next() * a.length)];
const sgn = () => (g.next() < 0.5 ? -1 : 1);
/** A mix: small, moderate, huge, tiny, integers, anything, and near the given special points. */
function gen(special = []) {
    const t = g.next();
    if (t < 0.25) return g.float(-10, 10);
    if (t < 0.4) return g.float(-1, 1);
    if (t < 0.5) return sgn() * Math.exp(g.float(-40, 40));
    if (t < 0.6) return sgn() * Math.exp(g.float(-745, 709));
    if (t < 0.65) return g.int(-1000, 1000);
    if (t < 0.75) return anyBits();
    if (t < 0.95 && special.length) { const s = pick(special); return s * (1 + g.float(-1e-6, 1e-6) * (g.next() < 0.5 ? 1 : 1e-9)); }
    return pick([0, -0, 1, -1, 0.5, 2, Infinity, -Infinity, NaN, Number.MIN_VALUE, Number.MAX_VALUE, 1e-300, 1e300, Math.PI, Math.E]);
}
const PIS = Array.from({ length: 64 }, (_, k) => (k - 32) * Math.PI / 4).concat([1e6 * Math.PI, 1e9, 1e15, 1e22, 105414350, 2.426265, 0.855469]);
const FNS = {
    exp: [1, () => [gen([0, 1, 709.78, -745.1, 0.5 * Math.LN2])], Math.exp],
    log: [1, () => [Math.abs(gen([1, 2, 0.5, Math.E, 1e-308]))], Math.log],
    log2: [1, () => [Math.abs(gen([1, 2, 0.5, 1024]))], Math.log2],
    pow: [2, () => { const t = g.next(); return t < 0.3 ? [Math.abs(gen([1, 2, 10])), gen([0.5, 2, 3, -1, 1 / 3])] : t < 0.5 ? [g.float(0, 3), g.float(-3, 3)] : t < 0.6 ? [gen(), g.int(-10, 10)] : t < 0.7 ? [gen(), pick([0.5, 2, Infinity, -Infinity, NaN, 0, -0])] : [gen([1]), gen([1, 0.5])]; }, Math.pow],
    sin: [1, () => [gen(PIS)], Math.sin],
    cos: [1, () => [gen(PIS)], Math.cos],
    atan2: [2, () => [gen([0, 1]), gen([0, 1, -1])], Math.atan2],
    hypot: [2, () => [gen([0, 1]), gen([0, 1])], Math.hypot],
    hypot3: [3, () => [gen([0, 1]), gen([0, 1]), gen([0, 1])], Math.hypot],
    hypot5: [5, () => [gen([0, 1]), gen([0, 1]), gen([0, 1]), gen(), gen()], Math.hypot],
    acos: [1, () => [g.next() < 0.7 ? g.float(-1, 1) : gen([1, -1, 0.5, -0.5])], Math.acos],
    sqrt: [1, () => [gen([0, 1])], Math.sqrt],
    round: [1, () => [g.next() < 0.5 ? g.int(-100, 100) / 2 + pick([0, 1e-16, -1e-16, 5.551115123125783e-17]) : gen([0.5, -0.5, 0.49999999999999994, 4503599627370495.5])], Math.round],
};
for (const [name, [arity, args, fn]] of Object.entries(FNS)) {
    const n = N;
    const out = new Float64Array(n * (arity + 1));
    for (let i = 0; i < n; i++) {
        const a = args();
        for (let j = 0; j < arity; j++) out[i * (arity + 1) + j] = a[j];
        out[i * (arity + 1) + arity] = fn(...a);
    }
    fs.writeFileSync(`${dir}/${name}.bin`, Buffer.from(out.buffer));
    console.log(name, n);
}
// String(x) and toFixed: text lines "bits\tString(x)\tdigits\ttoFixed"
const lines = [];
for (let i = 0; i < N / 5; i++) {
    const x = g.next() < 0.5 ? gen() : pick([g.float(-1000, 1000), g.int(-100, 100) / 8, g.float(0, 1) * 1e-7, g.float(0, 1) * 1e21, Math.round(g.float(-1e6, 1e6)) / 1000]);
    f64[0] = x;
    const d = g.int(0, 20);
    lines.push(`${u32[1].toString(16)}:${u32[0].toString(16)}\t${String(x)}\t${d}\t${x.toFixed(d)}`);
}
fs.writeFileSync(`${dir}/numstr.txt`, lines.join('\n'));
// localeCompare on ASCII (the fast path)
const A = ' !"#%&\'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\t\n';
const word = () => Array.from({ length: g.int(0, 8) }, () => (g.next() < 0.7 ? pick('aAbBeEzZ-_ 09.') : pick(A))).join('');
const lc = [];
for (let i = 0; i < N / 10; i++) { const a = word(), b = g.next() < 0.3 ? a.toUpperCase() : word(); lc.push(JSON.stringify([a, b, a.localeCompare(b)])); }
fs.writeFileSync(`${dir}/locale.txt`, lc.join('\n'));
// localeCompare beyond ASCII: IPA, as inventory.js and contact.js sort it (ICU root collation, Node's en-GB)
const IPA = [...new Set([...F.PLACES.flatMap((p) => F.MANNERS.flatMap((m) => [true, false].map((v) => { try { return F.consonant({ place: p, manner: m, voice: v }).ipa; } catch { return null; } })))]
    .concat(['i', 'y', 'ɨ', 'ʉ', 'ɯ', 'u', 'ɪ', 'ʏ', 'ʊ', 'e', 'ø', 'ɘ', 'ɵ', 'ɤ', 'o', 'ə', 'ɛ', 'œ', 'ɜ', 'ɞ', 'ʌ', 'ɔ', 'æ', 'ɐ', 'a', 'ɶ', 'ɑ', 'ɒ', 'ã', 'ẽ', 'õ', 'aː', 'tʰ', 'kʷ', 'tʲ', 'pʼ', 'ts', 't͡s', 'd͡ʒ', 'ŋ', 'ɲ', 'ɳ', 'ʎ', 'ʟ', 'ɬ', 'ɮ', 'ʔ', 'ħ', 'ʕ', 'ɦ', 'ɓ', 'ɗ', 'ʄ', 'ɠ', 'ʛ', 'á', 'à', 'â', 'ǎ', 'ā', 'ˈ', 'ˌ', '.', '-', 'n̩', 'l̩', 'r̥', 'ʰ', 'ʷ', 'ʲ', 'ː', 'ˑ'])
    .filter(Boolean))];
const ipaWord = () => Array.from({ length: g.int(1, 4) }, () => pick(IPA)).join('');
const li = [];
for (let i = 0; i < N / 10; i++) { const a = ipaWord(), b = g.next() < 0.2 ? a + pick(IPA) : g.next() < 0.1 ? a : ipaWord(); li.push(JSON.stringify([a, b, a.localeCompare(b)])); }
fs.writeFileSync(`${dir}/locale-ipa.txt`, li.join('\n'));
console.log('numstr, locale done');
