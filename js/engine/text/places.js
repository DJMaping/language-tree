/**
 * Place names read in a language: DJ's canon city names
 * (data/canon/cities-by-state.json) as a speaker of the country's language
 * would say them and write them (the writing-systems plan, step 4: "place
 * names in the native script beside the romanisation"; the roadmap's name
 * generator in reverse: "given a canon name, say which language it looks
 * like it came from, how it would be pronounced").
 *
 * Reading: a name is read by the language's own spelling, longest letters
 * first (⟨th⟩ before ⟨t⟩), as a reader of the language reads one of its own
 * words. A letter the language never writes is given its common Latin value
 * and heard as the nearest sound the language has (contact.js nearest), as
 * a borrowed word is; those letters are named, since they are where the name
 * is foreign to the language. The English words some names carry (New,
 * Port, North) are put into the language's own words where it has them.
 *
 * Which language a name looks like: letter trigrams of each language's own
 * words, the standard way to tell languages apart from a few letters of
 * text (Cavnar and Trenkle 1994; Dunning 1994), scored in bits per letter.
 * Fewer bits, more like the language.
 *
 * Shared by the build (scripts/build-gazetteer.js) and the Place names view.
 */

import { fromIpa, parseWord } from '../features.js';
import { nearest } from '../contact.js';
import { dict } from '../own.js';

/**
 * Two of DJ's city sheets spell their country unlike the atlas and the map's
 * outlines (sheet name: atlas name).
 */
export const STATE_ALIAS = dict({ Praesy: 'Praesyu', Yihnurga: 'Yihnurda' });

/** The English words in canon names, and the meanings they are put into. */
export const ENGLISH = dict({
    new: ['new'], old: ['old'], port: ['harbour', 'port'], fort: ['fortress', 'fort', 'castle'],
    saint: ['holy'], st: ['holy'], east: ['east'], west: ['west'], north: ['north'], south: ['south'],
    upper: ['upper', 'above', 'up'], lower: ['lower', 'below', 'down'], lake: ['lake'], mount: ['mountain'],
    cape: ['cape'], bay: ['bay'], city: ['city', 'town'], island: ['island'], islands: ['island'],
    the: [], of: [],
});
/** The English words that are adjectives, set after the noun where the language puts adjectives after. */
const ADJECTIVES = new Set(['new', 'old', 'saint', 'st', 'east', 'west', 'north', 'south', 'upper', 'lower']);

/** Letters as names are compared: lower case, accents off (é as e), apostrophes kept. */
export const plain = (s) => s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();

/** A canon name's words: a parenthetical note (Jaeur (Ov)) dropped, split at spaces and hyphens. */
export function nameWords(name) {
    return String(name).replace(/\(.*?\)/g, ' ').split(/[\s\-–]+/).map((w) => w.trim()).filter((w) => /\p{L}/u.test(w));
}

/**
 * What the build keeps of a language to read names with, small enough for
 * the browser: its spelling (letters for each sound, as the language writes
 * them now: the phonemic one where the spelling is frozen, since a canon name
 * is spelled for today's sounds), its sounds and its syllables.
 */
export function readerJson(state) {
    const rom = state.phonemicRomanisation || state.romanisation;
    const sounds = [...state.inventory.consonants, ...state.inventory.vowels];
    // one sound per spelling: where a toned, long or nasal vowel shares its letters with a plainer one, the plainer
    const plainness = (ph) => (ph.f.tone ? 2 : 0) + (ph.f.long ? 1 : 0) + (ph.f.nasal ? 1 : 0) + (ph.f.aspirated || ph.f.glottalised ? 1 : 0);
    const byLetters = new Map();
    for (const ph of [...sounds].sort((a, b) => plainness(a) - plainness(b))) {
        const letters = rom.map.get(ph.ipa);
        if (!letters) continue;
        const key = letters.normalize('NFC').toLowerCase();
        if (!byLetters.has(key)) byLetters.set(key, ph.ipa);
    }
    return {
        letters: [...byLetters],
        sounds: sounds.map((ph) => ph.ipa),
        pt: state.phonotactics,
        adjective: state.syntax?.adjective ?? null,
    };
}

/** The reader rebuilt from its JSON: the spelling longest first, the sounds as phonemes. */
export function readerFrom(json) {
    const sounds = json.sounds.map((ipa) => { try { return parseWord(ipa)[0]; } catch { return null; } }).filter(Boolean);
    return {
        letters: new Map(json.letters),
        longest: Math.max(1, ...json.letters.map(([l]) => [...l].length)),
        byIpa: new Map(sounds.map((ph) => [ph.ipa, ph])),
        inventory: { consonants: sounds.filter((p) => p.type === 'C'), vowels: sounds.filter((p) => p.type === 'V') },
        pt: json.pt,
        adjective: json.adjective,
    };
}

/** The common Latin values, for a letter the language does not use (longest first). */
const LATIN = [['tch', 't͡ʃ'], ['sch', 'ʃ'], ['sh', 'ʃ'], ['ch', 't͡ʃ'], ['zh', 'ʒ'], ['th', 'θ'], ['dh', 'ð'], ['kh', 'x'], ['gh', 'ɣ'],
    ['ng', 'ŋ'], ['ny', 'ɲ'], ['nj', 'ɲ'], ['ph', 'f'], ['ts', 't͡s'], ['tz', 't͡s'], ['dz', 'd͡z'], ['dj', 'd͡ʒ'], ['qu', 'kw'], ['ck', 'k'],
    ['a', 'a'], ['b', 'b'], ['c', 'k'], ['d', 'd'], ['e', 'e'], ['f', 'f'], ['g', 'ɡ'], ['h', 'h'], ['i', 'i'], ['j', 'd͡ʒ'], ['k', 'k'],
    ['l', 'l'], ['m', 'm'], ['n', 'n'], ['o', 'o'], ['p', 'p'], ['q', 'q'], ['r', 'r'], ['s', 's'], ['t', 't'], ['u', 'u'], ['v', 'v'],
    ['w', 'w'], ['x', 'x'], ['z', 'z'], ['ø', 'ø'], ['æ', 'æ'], ['œ', 'œ'], ['ð', 'ð'], ['þ', 'θ'], ['ß', 's'], ['ł', 'w'], ["'", 'ʔ']];
const VOWEL_LETTERS = /[aeiouyøæœ]/;
/** Latin digraphs that are one sound however the language spells (not ng, ny or ts, which may be two). */
const ONE_SOUND = new Set(['sh', 'ch', 'zh', 'th', 'dh', 'kh', 'gh', 'ph']);

/** One letter group read by its Latin value, each sound heard as the nearest the language has. */
function latinSounds(chunk, next, reader) {
    let ipa = LATIN.find(([l]) => l === chunk)?.[1];
    // y is a consonant before a vowel, else a vowel (Yanni, Lysa)
    if (chunk === 'y') ipa = next && VOWEL_LETTERS.test(next) ? 'j' : 'i';
    if (!ipa) return [];
    let segs;
    try { segs = parseWord(ipa); } catch { segs = [fromIpa(ipa)].filter(Boolean); }
    return segs.map((ph) => reader.byIpa.get(ph.ipa) || nearest(ph, reader.inventory));
}

/**
 * One word of a name read in the language. Returns its sounds and the
 * letters the language does not write (`foreign`).
 */
export function readWord(word, reader) {
    const nfc = word.normalize('NFC').toLowerCase();
    const flat = plain(word);
    const chars = [...nfc], flatChars = [...flat];
    const out = [], foreign = [];
    let i = 0;
    // the accent-free letters line up with the precomposed ones only when no letter carried two marks; otherwise read the flat ones
    const same = chars.length === flatChars.length;
    const src = same ? chars : flatChars;
    while (i < src.length) {
        let hit = null;
        // sh, ch, th and the like are one sound to any reader of a Latin spelling, even where the language writes s and h apart
        const pair = (same ? flatChars : src).slice(i, i + 2).join('');
        const oneSound = ONE_SOUND.has(pair) && !reader.letters.has(pair);
        for (let n = Math.min(reader.longest, src.length - i); n >= 1 && !hit && !oneSound; n--) {
            const chunk = src.slice(i, i + n).join('');
            const flatChunk = same ? flatChars.slice(i, i + n).join('') : chunk;
            const ipa = reader.letters.get(chunk) ?? reader.letters.get(flatChunk);
            if (ipa != null) hit = { n, ph: reader.byIpa.get(ipa) || (() => { try { return parseWord(ipa)[0]; } catch { return null; } })() };
        }
        // y with no vowel beside it is a vowel (Dy, Lys), though the language writes y for its j
        const lone = hit?.n === 1 && src[i] === 'y' && hit.ph?.type === 'C' && !VOWEL_LETTERS.test(src[i + 1] || '') && !VOWEL_LETTERS.test(src[i - 1] || '');
        if (hit?.ph && !lone) { out.push(hit.ph); i += hit.n; continue; }
        // not a spelling of the language: its Latin value, longest first
        const fl = same ? flatChars : src;
        let n = 3;
        while (n > 1 && !LATIN.some(([l]) => l === fl.slice(i, i + n).join(''))) n -= 1;
        const chunk = fl.slice(i, i + n).join('');
        if (!/\p{L}|'/u.test(chunk)) { i += n; continue; }
        // a doubled letter the language does not double is one sound (Hanna, Rossa)
        if (n === 1 && i > 0 && fl[i - 1] === chunk && out.length) { i += 1; continue; }
        const segs = latinSounds(chunk, fl[i + n], reader);
        if (segs.length) { out.push(...segs); foreign.push(src.slice(i, i + n).join('')); }
        i += n;
    }
    return { form: out, foreign };
}

/**
 * A whole name read in the language: each word read, an English word put
 * into the language's own word for it (`wordFor(gloss)` gives a phoneme
 * array, or null), set after the noun where the language puts adjectives
 * after it (Port Kahina, New Ayre).
 */
export function readName(name, reader, wordFor = null) {
    const words = nameWords(name);
    const parts = [];
    for (const w of words) {
        const key = plain(w).replace(/[^a-z]/g, '');
        if (ENGLISH[key] && words.length > 1) {
            const glosses = ENGLISH[key];
            if (!glosses.length) continue;   // the, of
            const form = wordFor && glosses.map((g) => wordFor(g)).find(Boolean);
            if (form) { parts.push({ text: w, form, foreign: [], translated: glosses[0], adjective: ADJECTIVES.has(key) }); continue; }
        }
        const r = readWord(w, reader);
        parts.push({ text: w, form: r.form, foreign: r.foreign });
    }
    // an adjective before its noun, moved after it where the language does so (WALS 87A NAdj)
    if (reader.adjective === 'NAdj') {
        for (let i = 0; i < parts.length - 1; i++) {
            if (parts[i].adjective && !parts[i + 1].adjective) { [parts[i], parts[i + 1]] = [parts[i + 1], parts[i]]; i += 1; }
        }
    }
    return {
        parts,
        ipa: parts.map((p) => p.form.map((ph) => ph.ipa).join('')).join(' '),
        foreign: parts.flatMap((p) => p.foreign),
    };
}

/** How many of a read name's syllables break the language's own syllable rules (too many sounds before or after the vowel). */
export function syllableBreaks(parts, reader, syllabify) {
    const omax = reader.pt?.onset?.max ?? 9, cmax = reader.pt?.coda?.max ?? 9;
    let n = 0;
    for (const p of parts) {
        if (p.translated || !p.form.length) continue;
        let syl;
        try { syl = syllabify(p.form, reader.pt); } catch { continue; }
        for (const s of syl) if (s.onset.length > omax || s.coda.length > cmax) n += 1;
    }
    return n;
}

/**
 * Trigrams of symbols (letters, or sounds), counted over a language's words,
 * each word a sequence with its start and end marked.
 */
const SEP = '';
export function ngramModel(seqs) {
    const tri = new Map(), bi = new Map(), uni = new Map(), ctx2 = new Map(), ctx1 = new Map();
    let total = 0;
    const add = (m, k) => m.set(k, (m.get(k) || 0) + 1);
    for (const seq of seqs) {
        if (!seq.length) continue;
        const cs = ['^', '^', ...seq, '$'];
        for (let i = 2; i < cs.length; i++) {
            add(tri, cs[i - 2] + SEP + cs[i - 1] + SEP + cs[i]);
            add(ctx2, cs[i - 2] + SEP + cs[i - 1]);
            add(bi, cs[i - 1] + SEP + cs[i]);
            add(ctx1, cs[i - 1]);
            add(uni, cs[i]);
            total += 1;
        }
    }
    return { tri, bi, uni, ctx2, ctx1, total };
}

/**
 * Bits per symbol of some sequences under a model, smoothed by interpolation
 * down to single symbols and an even floor (Jelinek and Mercer 1980), so a
 * symbol the language never has costs a great deal but not everything. Fewer
 * bits, more like the language's own words.
 */
export function ngramBits(model, seqs, floor = 1 / 40) {
    const L3 = 0.6, L2 = 0.25, L1 = 0.12, L0 = 0.03;
    let bits = 0, n = 0;
    for (const seq of seqs) {
        if (!seq.length) continue;
        const cs = ['^', '^', ...seq, '$'];
        for (let i = 2; i < cs.length; i++) {
            const a = cs[i - 2], b = cs[i - 1], c = cs[i];
            const p3 = (model.tri.get(a + SEP + b + SEP + c) || 0) / (model.ctx2.get(a + SEP + b) || Infinity);
            const p2 = (model.bi.get(b + SEP + c) || 0) / (model.ctx1.get(b) || Infinity);
            const p1 = (model.uni.get(c) || 0) / (model.total || Infinity);
            bits -= Math.log2(L3 * p3 + L2 * p2 + L1 * p1 + L0 * floor);
            n += 1;
        }
    }
    return n ? bits / n : null;
}

/** A word's letters as names are compared: accents off, only letters and apostrophes. */
const lettersOf = (w) => [...plain(w).replace(/[^\p{L}']/gu, '')];

/**
 * Letter trigrams of a language's words, for telling which language a name
 * looks like. `spellings` are its words as written; accents are taken off,
 * as the canon names are mostly written without them.
 */
export function trigramModel(spellings) {
    return ngramModel(spellings.flatMap((s) => String(s).split(/[\s\-]+/)).map(lettersOf).filter((cs) => cs.length > 1));
}

/** Bits per letter of a name under a language's letter trigrams (its English words left out). */
export function bitsPerLetter(model, name) {
    const words = nameWords(name);
    return ngramBits(model, words.filter((w) => !(ENGLISH[plain(w).replace(/[^a-z]/g, '')] && words.length > 1)).map(lettersOf));
}

/**
 * Sound trigrams of a language's words (`forms`, phoneme arrays), for
 * whether a name read in the language could be one of its own words, however
 * it is spelled; with the bits of the language's own words beside it, so a
 * name can be placed among them (`typicality`).
 */
export function soundModel(forms) {
    const seqs = forms.map((f) => f.map((ph) => ph.ipa)).filter((x) => x.length);
    // every seventh word is held out and scored as a name is: a word scored by a model it helped build looks
    // more ordinary than any new word could, and every name came out stranger than nearly all of them
    const model = ngramModel(seqs.filter((_, i) => i % 7 !== 0));
    model.own = seqs.filter((_, i) => i % 7 === 0).map((sq) => ngramBits(model, [sq])).sort((a, b) => a - b);
    return model;
}

/**
 * How ordinary a read name is as a word of the language: the share of the
 * language's own words that look less like it than the name does (0 is
 * stranger than every word it has, 0.5 an ordinary word). Only the words
 * read, not those put into the language's own (New, Port).
 */
export function typicality(model, parts) {
    const seqs = parts.filter((p) => !p.translated && p.form.length).map((p) => p.form.map((ph) => ph.ipa));
    const bits = ngramBits(model, seqs);
    if (bits == null || !model.own.length) return null;
    let lo = 0, hi = model.own.length;
    while (lo < hi) { const mid = (lo + hi) >> 1; if (model.own[mid] <= bits) lo = mid + 1; else hi = mid; }
    return { bits, share: (model.own.length - lo) / model.own.length };
}

/**
 * A language's letter pairs, small enough to send to the browser (its
 * trigrams are ten times the size), so a name typed by hand can be set
 * against every language as the canon names are in the build.
 */
export function pairsJson(model) {
    const b = {};
    for (const [k, v] of model.bi) b[k.replace(SEP, '')] = v;
    return { b, u: Object.fromEntries(model.uni), t: model.total };
}

/** Bits per letter of a name under a language's letter pairs (`pairsJson`), as `bitsPerLetter` does with trigrams. */
export function pairBits(pairs, name) {
    const words = nameWords(name).filter((w, _, all) => !(ENGLISH[plain(w).replace(/[^a-z]/g, '')] && all.length > 1));
    let bits = 0, n = 0;
    const ctx = pairs.ctx || (pairs.ctx = (() => { const m = {}; for (const [k, v] of Object.entries(pairs.b)) { const a = [...k][0]; m[a] = (m[a] || 0) + v; } return m; })());
    for (const w of words) {
        const cs = ['^', ...lettersOf(w), '$'];
        for (let i = 1; i < cs.length; i++) {
            const p2 = (pairs.b[cs[i - 1] + cs[i]] || 0) / (ctx[cs[i - 1]] || Infinity);
            const p1 = (pairs.u[cs[i]] || 0) / (pairs.t || Infinity);
            bits -= Math.log2(0.7 * p2 + 0.25 * p1 + 0.05 / 40);
            n += 1;
        }
    }
    return n ? bits / n : null;
}

/** A trigram model (letters or sounds) as plain JSON, for the build's cache; the contexts are counted again on loading. */
export function modelToJson(model) {
    return { tri: [...model.tri], bi: [...model.bi], uni: [...model.uni], total: model.total, ...(model.own ? { own: model.own } : {}) };
}
export function modelFromJson(j) {
    const tri = new Map(j.tri), bi = new Map(j.bi), uni = new Map(j.uni), ctx2 = new Map(), ctx1 = new Map();
    for (const [k, v] of tri) { const c = k.slice(0, k.lastIndexOf(SEP)); ctx2.set(c, (ctx2.get(c) || 0) + v); }
    for (const [k, v] of bi) { const c = k.slice(0, k.indexOf(SEP)); ctx1.set(c, (ctx1.get(c) || 0) + v); }
    return { tri, bi, uni, ctx2, ctx1, total: j.total, ...(j.own ? { own: j.own } : {}) };
}

/**
 * A translation's words with each name read in the language's sounds, for
 * the script (the translator gives a name no sounds of its own): the words to
 * hand to script/use.js writePassage. Readers are made once per state.
 */
const READERS = new WeakMap();
export function wordsWithNames(state, words) {
    if (!words.some((w) => w.proper)) return words;
    if (!READERS.has(state)) READERS.set(state, readerFrom(readerJson(state)));
    const reader = READERS.get(state);
    return words.flatMap((w) => (w.proper ? readName(w.spelling, reader).parts.filter((p) => p.form.length).map((p) => ({ ...w, form: p.form })) : [w]));
}
