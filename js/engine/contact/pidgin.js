/**
 * Trade pidgins: the simple mixed languages that grow where traders of
 * several languages meet at a busy port and none of them rules the others
 * (DJ, 20 Dec 2026: "yes" to "simple mixed languages at busy ports before
 * Lastnu existed"). A pure function over small plain inputs (each language's
 * sounds, a few hundred words and its word order, as
 * sim/node/extract-pidgin-inputs.mjs writes them), so the Rust port
 * (engine/src/contact/pidgin.rs) can match it byte for byte.
 *
 * What Earth shows, and what is taken from it here:
 *
 *  - WHERE: sustained trade between peoples with no shared language and no
 *    one group in charge. Whinnom (1971, "Linguistic hybridization and the
 *    special case of pidgins and creoles") held that a stable pidgin needs
 *    three or more languages ("tertiary hybridization"); Russenorsk (Norwegian
 *    and Russian fishermen and merchants, c.1750-1920; Broch & Jahr 1984) is
 *    the famous two-language exception. Where one people rules, a creole or a
 *    colonial variety forms instead (sim/src/bin/creoles.rs).
 *  - WHO GIVES THE WORDS (the lexifier): usually the most mobile or most
 *    numerous trading party, and out of proportion to its share: Tok Pisin is
 *    some 80% English; the Mediterranean Lingua Franca was Italian and
 *    Spanish (Schuchardt 1909; Dakhlia 2008). When the parties are close in
 *    weight the lexicon is mixed: Chinook Jargon was about 41% Chinookan, 19%
 *    French, 14% English, 5% Nootkan (Grant's tabulation, in Zenk & Johnson
 *    2004); Russenorsk about 35-50% Norwegian and 30-43% Russian, by source.
 *    The people at whose shore the trade happens give the local things
 *    (plants, animals, foods).
 *  - HOW MANY WORDS: few. Russenorsk's records hold about 400 words, half of
 *    them seen once (a core of 150-200); Chinook Jargon 500-700 (Thomason
 *    1983; Gibbs 1863 lists 490). A jargon has a few hundred; a stable pidgin
 *    more; an expanded one (Tok Pisin) a full everyday lexicon (Mühlhäusler
 *    1986, the pidgin life cycle). Here the size is capped by CONCEPTS.
 *  - MULTIFUNCTIONAL WORDS: one word does many jobs. Russenorsk had almost
 *    only one preposition, po (Norwegian på, Russian po); Tok Pisin's long
 *    covers in, at, to, from and with; Chinook Jargon's wawa is talk, say,
 *    word and language; mamook is do, make and work (GROUPS).
 *  - SOUNDS: the common core of the inputs. A sound every party has stays;
 *    marked sounds (ejectives, aspirates, secondary articulations, long
 *    consonants), vowel length, nasal vowels and tone go; consonant clusters
 *    are broken by a vowel and the open syllable is preferred (Smith 2008,
 *    in Kouwenberg & Singler eds., Handbook of Pidgin and Creole Studies; Hiri Motu is
 *    strictly CV).
 *  - SHORT WORDS: pidgin words are short, one to three syllables. Most of
 *    Tok Pisin's words have one or two (Mihalic 1971, The Jacaranda
 *    Dictionary and Grammar of Melanesian Pidgin); Russenorsk's are mostly
 *    one or two (Broch & Jahr 1984); Chinook Jargon's mostly two or three
 *    (klatawa, mamook, kloshe, skookum; Gibbs 1863). A long source word is
 *    cut down in a jargon, its unstressed ends and affixes lost, as learners
 *    of a language they hear only in the market keep its salient part
 *    (Mühlhäusler 1997, Pidgin and Creole Linguistics, on jargon reduction).
 *    The inputs carry no stress or morpheme boundaries, so a word of more
 *    than three syllables keeps its first two (three where two would sound
 *    like a word the pidgin has, the whole word where three would too), and
 *    a coda the pidgin allows after them; each cut is a "clipped" step.
 *  - GRAMMAR: no inflection (no case, agreement or tense endings), a free
 *    word for negation before the verb, time told by adverbs in a jargon and
 *    by a few particles grown from words like "finish" in a stable pidgin
 *    (Tok Pisin pinis, Bakker 2008), no copula, yes-no questions by intonation
 *    alone. Word order: SVO is the commonest (APiCS, Michaelis et al. 2013),
 *    but not universal: Hiri Motu and Mobilian Jargon stay verb-final, like
 *    their inputs. So an order held by three fifths of the trade (by weight)
 *    is kept, else SVO.
 *  - REDUPLICATION: almost absent from true pidgins (Bakker 2003, "The
 *    absence of reduplication in pidgins"); it comes with expansion and
 *    creolisation (Tok Pisin toktok, liklik). Only an expanded pidgin has it.
 *  - WHAT IS LEFT: when the trade ends, or a bigger common language comes
 *    (here Lastnu, c.1700), the pidgin dies and leaves loans in the languages
 *    of the people who used it (Chinook Jargon's skookum, potlatch and
 *    muckamuck in Pacific Northwest English; "savvy" from Portuguese sabe
 *    "knows", by way of the Portuguese pidgins, as the Lingua Franca's
 *    verb sabir gave that language its other name, Sabir).
 *
 * Every word keeps its derivation (which language, which word, each step).
 * Every draw has a stream of its own: derive(seed, id, purpose, ...).
 */

import { derive } from '../rng.js';

/** The meanings a pidgin may have, in the order they are needed: the
 *  core (pronouns, numbers, the commonest things), a trader's words (goods,
 *  money, boats, the market), the rest of the 207 basic meanings, then
 *  everyday life. A jargon stops early in this list, an expanded pidgin
 *  takes all of it. */
export const CONCEPTS = [
    // the core: pronouns, question words, numbers and the commonest things and acts
    'I', 'you (sg)', 'he', 'we', 'you (pl)', 'they', 'this', 'that', 'here', 'there', 'who', 'what', 'where', 'when', 'how',
    'not', 'all', 'many', 'some', 'few', 'other', 'one', 'two', 'three', 'four', 'five', 'big', 'small', 'good', 'bad',
    'man (human)', 'man (male)', 'woman', 'child', 'eat', 'drink', 'see', 'come', 'give', 'water', 'fish', 'day', 'night',
    'name', 'at', 'in', 'with', 'and',
    // the trader's words
    'buy', 'sell', 'trade', 'pay', 'price', 'money', 'market', 'merchant', 'gold', 'silver', 'gift', 'debt', 'boat', 'sail',
    'oar', 'ship', 'cloth', 'knife', 'pot', 'bag', 'basket', 'iron', 'copper', 'oil', 'honey', 'wine', 'bread', 'grain', 'rice',
    'food', 'friend', 'stranger', 'chief', 'thief', 'people', 'person', 'house', 'village', 'town', 'island', 'coast', 'want',
    'have', 'make', 'do', 'finish', 'already', 'go', 'carry', 'bring', 'take', 'put', 'wait', 'stay', 'speak', 'talk', 'tell',
    'word', 'language', 'yes', 'no', 'why', 'now', 'today', 'tomorrow', 'yesterday', 'again', 'soon', 'very', 'much', 'more',
    'enough', 'ten', 'hundred', 'from', 'towards', 'for', 'about', 'leave', 'travel', 'arrive', 'return',
    // the rest of the 207 basic meanings
    'long', 'wide', 'thick', 'heavy', 'short', 'narrow', 'thin', 'wife', 'husband', 'mother', 'father', 'animal', 'bird', 'dog',
    'louse', 'snake', 'worm', 'tree', 'forest', 'stick', 'fruit', 'seed', 'leaf', 'root', 'bark', 'flower', 'grass', 'rope',
    'skin', 'meat', 'blood', 'bone', 'fat', 'egg', 'horn', 'tail', 'feather', 'hair', 'head', 'ear', 'eye', 'nose', 'mouth',
    'tooth', 'tongue', 'fingernail', 'foot', 'leg', 'knee', 'hand', 'wing', 'belly', 'guts', 'neck', 'back', 'breast', 'heart',
    'liver', 'bite', 'suck', 'spit', 'vomit', 'blow', 'breathe', 'laugh', 'hear', 'know', 'think', 'smell', 'fear', 'sleep',
    'live', 'die', 'kill', 'fight', 'hunt', 'hit', 'cut', 'split', 'stab', 'scratch', 'dig', 'swim', 'fly', 'walk', 'lie (down)',
    'sit', 'stand', 'turn', 'fall', 'hold', 'squeeze', 'rub', 'wash', 'wipe', 'pull', 'push', 'throw', 'tie', 'sew', 'count',
    'say', 'sing', 'play', 'float', 'flow', 'freeze', 'swell', 'sun', 'moon', 'star', 'rain', 'river', 'lake', 'sea', 'salt',
    'stone', 'sand', 'dust', 'earth', 'cloud', 'fog', 'sky', 'wind', 'snow', 'ice', 'smoke', 'fire', 'ash', 'burn', 'road',
    'mountain', 'red', 'green', 'yellow', 'white', 'black', 'year', 'warm', 'cold', 'full', 'new', 'old', 'rotten', 'dirty',
    'straight', 'round', 'sharp', 'dull', 'smooth', 'wet', 'dry', 'correct', 'near', 'far', 'right (side)', 'left (side)', 'if',
    'because',
    // everyday life
    'brother', 'sister', 'son', 'daughter', 'family', 'boy', 'girl', 'baby', 'body', 'meal', 'milk', 'goat', 'pig', 'chicken',
    'cow', 'horse', 'sheep', 'door', 'hearth', 'cup', 'net', 'hook', 'spear', 'sword', 'thing', 'place', 'time', 'morning',
    'evening', 'sickness', 'medicine', 'hunger', 'happy', 'sad', 'angry', 'sick', 'tired', 'strong', 'weak', 'hard', 'soft',
    'fast', 'slow', 'beautiful', 'ugly', 'true', 'rich', 'poor', 'sweet', 'bitter', 'six', 'seven', 'eight', 'nine', 'help',
    'ask', 'answer', 'call', 'find', 'lose', 'seek', 'steal', 'keep', 'show', 'open', 'close', 'break', 'build', 'cook',
    'understand', 'like', 'stop', 'hello', 'thanks', 'goodbye',
];

/**
 * Words that do many jobs (see the module note): every sense in a group is
 * said with the word of its head, the first sense the chosen language has.
 */
export const GROUPS = [
    // Russenorsk po, Tok Pisin long, Chinook Jargon kopa: one general preposition
    { id: 'prep', senses: ['at', 'in', 'with', 'from', 'towards', 'for', 'about'], note: 'one general preposition (Russenorsk po, Tok Pisin long, Chinook Jargon kopa)' },
    // Chinook Jargon wawa: talk, say, speak, word, language
    { id: 'speak', senses: ['speak', 'talk', 'say', 'tell', 'word', 'language'], note: 'talk, say, word and language in one word (Chinook Jargon wawa)' },
    // Chinook Jargon mamook: do, make, work
    { id: 'make', senses: ['make', 'do', 'work'], note: 'do, make and work in one word (Chinook Jargon mamook)' },
    // Chinook Jargon hyas: big, very, much
    { id: 'big', senses: ['big', 'very', 'much'], note: 'big, very and much in one word (Chinook Jargon hyas)' },
    // Chinook Jargon kloshe: good, right, pretty
    { id: 'good', senses: ['good', 'correct', 'beautiful'], note: 'good, right and pretty in one word (Chinook Jargon kloshe)' },
    // Chinook Jargon klatawa: go, walk, travel, leave
    { id: 'go', senses: ['go', 'walk', 'travel', 'leave'], note: 'go, walk, travel and leave in one word (Chinook Jargon klatawa)' },
    // Chinook Jargon potlatch: give, gift
    { id: 'give', senses: ['give', 'gift'], note: 'give and gift in one word (Chinook Jargon potlatch)' },
    // Tok Pisin man: man, person, people
    { id: 'person', senses: ['man (human)', 'person', 'people', 'man (male)'], note: 'man, person and people in one word (Tok Pisin man)' },
];

/** Domains where the host people (whose shore it is) give the word. */
const LOCAL = ['animal', 'plant', 'food', 'nature', 'agriculture', 'weather'];
/** Parts of speech that come from the lexifier above all (pronouns, question words, numbers, connectives). */
const GRAMMAR_POS = ['pron', 'interrog', 'part', 'conj', 'adp', 'num', 'quant'];
/** A trader's words: what the pidgin is most likely to lend back when it dies. */
const TRADE_DOMAINS = ['trade', 'tool', 'food', 'craft', 'dwelling'];

/** Mühlhäusler's life cycle, by years in use: a jargon, a stable pidgin, an expanded pidgin. */
/** Syllables a pidgin word may keep whole (see SHORT WORDS in the module note). */
export const MAX_SYLLABLES = 3;

export function stageOf(years) { return years < 100 ? 'jargon' : years < 250 ? 'stable' : 'expanded'; }
const SIZE = { jargon: 200, stable: 300, expanded: 400 };

const PLACE = {
    bilabial: 0, labiodental: 1, dental: 2, alveolar: 3, postalveolar: 4, retroflex: 4.5, alveolopalatal: 4.7, palatal: 5,
    velar: 6, labiovelar: 6.5, uvular: 7, pharyngeal: 8, glottal: 9,
};
const placeIx = (p) => (Object.prototype.hasOwnProperty.call(PLACE, p) ? PLACE[p] : 3);
const isLiquid = (m) => m === 'trill' || m === 'tap' || m === 'approximant';
function mannerD(a, b) {
    if (a === b) return 0;
    if (isLiquid(a) && isLiquid(b)) return 1;
    const sib = (m) => m === 'fricative' || m === 'affricate';
    if (sib(a) && sib(b)) return 1;
    if ((a === 'stop' && b === 'affricate') || (b === 'stop' && a === 'affricate')) return 1;
    if ((a === 'nasal' && b === 'stop') || (b === 'nasal' && a === 'stop')) return 2;
    if ((isLiquid(a) && sib(b)) || (isLiquid(b) && sib(a))) return 2.5;
    return 3;
}
/** How far apart two consonants are, by place, manner, voice, marking and laterality. */
function cdist(a, b) {
    return Math.abs(placeIx(a.place) - placeIx(b.place)) + mannerD(a.manner, b.manner) + (a.voice !== b.voice ? 0.7 : 0)
        + 0.5 * Math.max(0, a.marked - b.marked) + (a.lateral !== b.lateral ? 0.4 : 0);
}
const vdist = (a, b) => Math.abs(a.height - b.height) + Math.abs(a.back - b.back) + (a.round !== b.round ? 0.6 : 0);

/** A vowel's quality: its symbol without length, tone, nasality or any other mark. */
export function quality(ipa) {
    let out = '';
    for (const ch of ipa) {
        const c = ch.codePointAt(0);
        if (c >= 0x300 && c <= 0x36f) continue;
        if (ch === 'ː' || ch === 'ˑ' || ch === 'ˈ' || ch === 'ˌ' || (c >= 0x2e5 && c <= 0x2e9)) continue;
        out += ch;
    }
    return out || ipa;
}
const isMarked = (s) => s.marked > 0;

/** A plain Latin spelling of a pidgin word, for the word list (the IPA is beside it). */
const ROMAN = [
    ['t͡ʃ', 'ch'], ['tʃ', 'ch'], ['t͡ɕ', 'ch'], ['d͡ʑ', 'j'], ['t͡ɬ', 'tl'], ['t̪', 't'], ['d̪', 'd'], ['n̪', 'n'], ['s̪', 's'], ['d͡ʒ', 'j'], ['dʒ', 'j'], ['t͡s', 'ts'], ['d͡z', 'dz'], ['ʃ', 'sh'], ['ʒ', 'zh'], ['ŋ', 'ng'], ['ɲ', 'ny'],
    ['j', 'y'], ['x', 'kh'], ['ɣ', 'gh'], ['θ', 'th'], ['ð', 'dh'], ['ʔ', '\''], ['ɾ', 'r'], ['ɹ', 'r'], ['ʁ', 'r'], ['χ', 'kh'],
    ['ɡ', 'g'], ['ɛ', 'e'], ['ɔ', 'o'], ['ə', 'e'], ['ɐ', 'a'], ['ɑ', 'a'], ['æ', 'a'], ['ɪ', 'i'], ['ʊ', 'u'], ['ɨ', 'i'], ['ʉ', 'u'],
    ['ɯ', 'u'], ['ɤ', 'o'], ['ø', 'o'], ['y', 'u'], ['ɒ', 'o'], ['ʌ', 'a'], ['ɜ', 'e'], ['ɵ', 'o'], ['β', 'v'], ['ɸ', 'f'], ['ç', 'h'],
    ['ħ', 'h'], ['ʕ', '\''], ['ɬ', 'lh'], ['ʎ', 'ly'], ['ɕ', 'sh'], ['ʑ', 'zh'], ['c', 'ky'], ['ɟ', 'gy'], ['q', 'k'], ['ɢ', 'g'],
    ['ʋ', 'v'], ['ɰ', 'w'], ['ɻ', 'r'], ['ʂ', 'sh'], ['ʐ', 'zh'], ['ɳ', 'n'], ['ɭ', 'l'], ['ʈ', 't'], ['ɖ', 'd'], ['ɓ', 'b'], ['ɗ', 'd'],
];
export function romanise(segs) {
    let out = '';
    for (const s of segs) {
        let r = s;
        for (const [a, b] of ROMAN) if (r === a) { r = b; break; }
        out += r;
    }
    return out;
}

/** The order of a clause's main parts (S, O, V) as a string like 'SVO', from a language's syntax. */
const orderOf = (syn) => (syn && typeof syn.order === 'string' && syn.order.length === 3 ? syn.order : 'SVO');

/**
 * Makes a pidgin.
 *
 * spec = { id, name, seed, from, until, inputs: [{ lang, weight, host }] }
 * lang = { id, name, family, segments: { ipa: {type, place, manner, voice, lateral, marked, height, back, round} },
 *          codas: [ipa], onsetMax, syntax: {order, adjective, demonstrative, adposition, genitive},
 *          words: [{ gloss, pos, domain, segs: [ipa] }] }   (one word per gloss, the language's commonest)
 */
export function makePidgin(spec) {
    const { id, seed } = spec;
    const years = spec.until - spec.from;
    const stage = stageOf(years);
    // --- who gives the words ------------------------------------------------
    const inputs = spec.inputs.slice().sort((a, b) => (b.weight - a.weight) || (a.lang.id < b.lang.id ? -1 : a.lang.id > b.lang.id ? 1 : 0));
    let total = 0;
    for (const i of inputs) total += i.weight;
    const share = inputs.map((i) => i.weight / total);
    const lex = inputs[0].lang;
    const hostIx = inputs.findIndex((i) => i.host);
    const mixed = inputs.length > 1 && share[1] * 1.5 >= share[0];
    // mixed (Russenorsk, Chinook Jargon), one lexifier (Tok Pisin, the Lingua Franca), or, where one
    // language is three quarters of the trade, a simplified form of it (up-country Swahili, Hiri Motu)
    const lexiconType = mixed ? 'mixed' : share[0] >= 0.75 ? 'simplified lexifier' : 'one lexifier';
    // a lexifier gives out of proportion to its share (Tok Pisin ~80% English); a mixed lexicon is nearer even
    const base = share.map((s) => (mixed ? s : s * s));
    const wordsOf = inputs.map((i) => {
        const m = new Map();
        for (const w of i.lang.words) if (!m.has(w.gloss)) m.set(w.gloss, w);
        return m;
    });
    const groupOf = new Map();
    for (const g of GROUPS) for (const s of g.senses) groupOf.set(s, g);

    // --- which meanings, from whom -----------------------------------------------
    const size = SIZE[stage];
    const picked = []; // { gloss, group, ix (input), word, senses }
    const seen = new Set();
    for (const gloss of CONCEPTS) {
        if (picked.length >= size) break;
        const g = groupOf.get(gloss);
        const key = g ? `group:${g.id}` : gloss;
        if (seen.has(key)) continue;
        const has = [];
        for (let k = 0; k < inputs.length; k++) {
            if (g) { if (g.senses.some((s) => wordsOf[k].has(s))) has.push(k); } else if (wordsOf[k].has(gloss)) has.push(k);
        }
        if (!has.length) continue;
        seen.add(key);
        const probe = g ? null : wordsOf[has[0]].get(gloss);
        const pos = probe ? probe.pos : 'x';
        const domain = probe ? probe.domain : 'grammar';
        const weightOf = (k) => {
            let w = base[k];
            if (k === hostIx && LOCAL.includes(domain)) w *= 3;
            if (k === 0 && (GRAMMAR_POS.includes(pos) || domain === 'grammar' || g)) w *= 4;
            return w;
        };
        const rng = derive(seed, id, 'pidgin-source', key);
        const order = has.slice().sort((a, b) => (weightOf(b) - weightOf(a)) || (a - b));
        const first = rng.pickWeighted(has, weightOf);
        const tries = [first, ...order.filter((k) => k !== first)];
        picked.push({ gloss, group: g || null, tries });
    }

    // --- sounds: the common core ---------------------------------------------------
    const freq = inputs.map((i) => {
        const m = new Map();
        for (const w of i.lang.words) for (const s of w.segs) m.set(s, (m.get(s) || 0) + 1);
        return m;
    });
    const segOf = (k, ipa) => inputs[k].lang.segments[ipa];
    const allC = new Set(), allQ = new Map();
    for (let k = 0; k < inputs.length; k++) {
        for (const ipa of Object.keys(inputs[k].lang.segments).sort((a, b) => (a < b ? -1 : a > b ? 1 : 0))) {
            const s = segOf(k, ipa);
            if (s.type === 'C') allC.add(ipa);
            else {
                const q = quality(ipa);
                if (!allQ.has(q)) allQ.set(q, { ipa: q, height: s.height, back: s.back, round: s.round });
            }
        }
    }
    const cmp = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
    const hasC = (k, ipa) => !!segOf(k, ipa) && segOf(k, ipa).type === 'C';
    const hasQ = (k, q) => Object.keys(inputs[k].lang.segments).some((ipa) => segOf(k, ipa).type === 'V' && quality(ipa) === q);
    const supportC = (ipa) => { let s = 0; for (let k = 0; k < inputs.length; k++) if (hasC(k, ipa)) s += share[k]; return s; };
    const supportQ = (q) => { let s = 0; for (let k = 0; k < inputs.length; k++) if (hasQ(k, q)) s += share[k]; return s; };
    const featC = (ipa) => { for (let k = 0; k < inputs.length; k++) if (hasC(k, ipa)) return segOf(k, ipa); return null; };
    const lexFreq = (ipa) => freq[0].get(ipa) || 0;
    const lexFreqQ = (q) => { let n = 0; for (const [ipa, c] of freq[0]) if (segOf(0, ipa) && segOf(0, ipa).type === 'V' && quality(ipa) === q) n += c; return n; };
    const cList = [...allC].sort(cmp);
    let keptC = cList.filter((ipa) => !isMarked(featC(ipa)) && (inputs.every((_, k) => hasC(k, ipa)) || (hasC(0, ipa) && supportC(ipa) >= 0.5)));
    if (keptC.length < 10) {
        const extra = cList.filter((ipa) => hasC(0, ipa) && !isMarked(segOf(0, ipa)) && !keptC.includes(ipa))
            .sort((a, b) => (lexFreq(b) - lexFreq(a)) || cmp(a, b));
        for (const ipa of extra) { if (keptC.length >= 10) break; keptC.push(ipa); }
    }
    if (keptC.length > 20) keptC = keptC.slice().sort((a, b) => (supportC(b) - supportC(a)) || (lexFreq(b) - lexFreq(a)) || cmp(a, b)).slice(0, 20);
    keptC.sort(cmp);
    const qList = [...allQ.keys()].sort(cmp);
    let keptV = qList.filter((q) => inputs.every((_, k) => hasQ(k, q)) || (hasQ(0, q) && supportQ(q) >= 0.5));
    if (keptV.length < 3) {
        const extra = qList.filter((q) => hasQ(0, q) && !keptV.includes(q)).sort((a, b) => (lexFreqQ(b) - lexFreqQ(a)) || cmp(a, b));
        for (const q of extra) { if (keptV.length >= 3) break; keptV.push(q); }
    }
    if (keptV.length > 7) keptV = keptV.slice().sort((a, b) => (supportQ(b) - supportQ(a)) || (lexFreqQ(b) - lexFreqQ(a)) || cmp(a, b)).slice(0, 7);
    keptV.sort(cmp);
    const cFeat = new Map(keptC.map((ipa) => [ipa, featC(ipa)]));
    const vFeat = new Map(keptV.map((q) => [q, allQ.get(q)]));
    const nearestC = (s) => {
        let best = null, bd = Infinity;
        for (const ipa of keptC) { const d = cdist(s, cFeat.get(ipa)); if (d < bd) { bd = d; best = ipa; } }
        return best;
    };
    const nearestV = (s) => {
        let best = null, bd = Infinity;
        for (const q of keptV) { const d = vdist(s, vFeat.get(q)); if (d < bd) { bd = d; best = q; } }
        return best;
    };
    // syllables: a coda only where at least half the trade (by weight) allows it, and only a sonorant or s
    const codaOK = new Set(keptC.filter((ipa) => {
        const f = cFeat.get(ipa);
        if (!(f.manner === 'nasal' || isLiquid(f.manner) || ipa === 's')) return false;
        let s = 0;
        for (let k = 0; k < inputs.length; k++) if ((inputs[k].lang.codas || []).includes(ipa)) s += share[k];
        return s >= 0.5;
    }));
    const clusters = inputs.every((i) => (i.lang.onsetMax || 1) >= 2);
    const defaultV = keptV.includes('a') ? 'a' : keptV[0];

    /** One word of input k into the pidgin's sounds, with each step. */
    function adapt(k, word) {
        const steps = [];
        const segs = [];
        for (const ipa of word.segs) {
            const s = segOf(k, ipa);
            let to;
            if (!s) to = ipa;
            else if (s.type === 'V') { const q = quality(ipa); to = vFeat.has(q) ? q : nearestV(s); }
            else to = cFeat.has(ipa) ? ipa : nearestC(s);
            if (to !== ipa && !steps.some((x) => x.kind === 'sound' && x.from === ipa)) steps.push({ kind: 'sound', from: ipa, to });
            segs.push(to);
        }
        const isV = (x) => vFeat.has(x);
        // no vowel at all: one is added after the first sound
        if (!segs.some(isV)) { segs.splice(1, 0, defaultV); steps.push({ kind: 'vowel added', at: 1, v: defaultV }); }
        const out = [];
        let i = 0;
        const n = segs.length;
        const firstV = segs.find(isV);
        while (i < n) {
            if (isV(segs[i])) { out.push(segs[i]); i++; continue; }
            let j = i;
            while (j < n && !isV(segs[j])) j++;
            const run = segs.slice(i, j);
            const prevV = out.length ? [...out].reverse().find(isV) : null;
            const nextV = j < n ? segs[j] : null;
            if (i === 0) {
                // word-initial: one onset (or a consonant + liquid), a vowel after any others
                const keep = clusters && run.length >= 2 && isLiquid(cFeat.get(run[run.length - 1])?.manner) ? 2 : 1;
                for (let r = 0; r < run.length; r++) {
                    out.push(run[r]);
                    if (r < run.length - keep) { out.push(firstV); steps.push({ kind: 'cluster broken', at: out.length - 1, v: firstV }); }
                }
            } else if (j === n) {
                // word-final: one allowed coda stays, else a vowel follows (Hiri Motu, Fijian loans)
                for (let r = 0; r < run.length; r++) {
                    out.push(run[r]);
                    if (!(r === 0 && run.length === 1 && codaOK.has(run[r]))) { out.push(prevV); steps.push({ kind: 'final vowel', at: out.length - 1, v: prevV }); }
                }
            } else {
                // between vowels: a coda if allowed, the last as onset (or consonant + liquid), a vowel between the rest
                const keepOnset = clusters && run.length >= 3 && isLiquid(cFeat.get(run[run.length - 1])?.manner) ? 2 : 1;
                for (let r = 0; r < run.length; r++) {
                    out.push(run[r]);
                    const isCoda = r === 0 && run.length > keepOnset && codaOK.has(run[r]);
                    if (r < run.length - keepOnset && !isCoda) { out.push(nextV); steps.push({ kind: 'cluster broken', at: out.length - 1, v: nextV }); }
                }
            }
            i = j;
        }
        return { segs: out, steps };
    }

    /** The first m syllables of an adapted word (one per vowel), and a coda the pidgin allows after them. */
    function clip(segs, m) {
        let seen = 0, end = segs.length;
        for (let i = 0; i < segs.length; i++) if (vFeat.has(segs[i]) && ++seen === m) { end = i + 1; break; }
        if (end < segs.length && codaOK.has(segs[end])) end++;
        return segs.slice(0, end);
    }

    // --- the words -----------------------------------------------------------------
    const used = new Map(); // ipa -> gloss
    const words = [];
    const counts = inputs.map(() => 0);
    const groupAt = []; // each word's group, if it has one
    for (const p of picked) {
        let chosen = null;
        for (const k of p.tries) {
            const sense = p.group ? p.group.senses.find((s) => wordsOf[k].has(s)) : p.gloss;
            const w = wordsOf[k].get(sense);
            const a = adapt(k, w);
            // a word longer than MAX_SYLLABLES is clipped to its first two syllables, or three where two would
            // sound like a word the pidgin already has, else it is kept whole (see the module note, SHORT WORDS)
            const n = a.segs.filter((x) => vFeat.has(x)).length;
            const forms = n > MAX_SYLLABLES ? [2, 3, 0] : [0];
            let free = false;
            for (const m of forms) {
                const segs = m ? clip(a.segs, m) : a.segs;
                const ipa = segs.join('');
                const cand = { k, w, sense, a, segs, ipa, clipped: m ? { kind: 'clipped', syllables: n, kept: m, lost: a.segs.slice(segs.length).join('') } : null };
                if (!chosen) chosen = cand;
                if (!used.has(ipa)) { chosen = cand; free = true; break; }
            }
            if (free) break;
        }
        const clash = used.get(chosen.ipa) ?? null;
        if (!clash) used.set(chosen.ipa, p.gloss);
        const steps = chosen.a.steps.slice();
        if (chosen.clipped) steps.push(chosen.clipped);
        if (chosen.k !== p.tries[0]) steps.push({ kind: 'homophony avoided', note: `${inputs[p.tries[0]].lang.name}'s word sounded like another pidgin word` });
        counts[chosen.k]++;
        const senses = p.group ? p.group.senses.filter((s) => inputs.some((_, k) => wordsOf[k].has(s))) : [p.gloss];
        groupAt.push(p.group ? p.group.id : null);
        words.push({
            gloss: senses[0],
            senses,
            pos: chosen.w.pos, domain: chosen.w.domain,
            from: inputs[chosen.k].lang.id,
            source: { lang: inputs[chosen.k].lang.id, gloss: chosen.sense, ipa: chosen.w.segs.join(''), segs: chosen.w.segs },
            ipa: chosen.ipa, segs: chosen.segs, form: romanise(chosen.segs),
            steps,
            ...(clash ? { homophoneOf: clash } : {}),
        });
    }
    const wordFor = (gloss) => words.find((w) => w.senses.includes(gloss)) || null;

    // --- grammar ---------------------------------------------------------------------
    const orders = inputs.map((i) => orderOf(i.lang.syntax));
    // an order held by three fifths of the trade (by weight) is kept, as Hiri Motu kept Motu's verb-final
    // order; else SVO, the commonest pidgin order (APiCS), as Chinook Jargon became SVO
    let order = 'SVO', orderWhy = 'the languages disagree; SVO, the commonest pidgin order (APiCS)';
    let best = 0;
    for (const o of orders) {
        let w = 0;
        for (let k = 0; k < inputs.length; k++) if (orders[k] === o) w += share[k];
        if (w > best) { best = w; if (w >= 0.6) { order = o; orderWhy = w >= 0.999999 ? 'every language at the port has this order' : 'most of the trade (by weight) speaks this order'; } }
    }
    const vote = (key, a, b) => {
        let wa = 0, wb = 0;
        for (let k = 0; k < inputs.length; k++) { const v = inputs[k].lang.syntax?.[key]; if (v === a) wa += share[k]; else if (v === b) wb += share[k]; }
        return wb > wa ? b : a;
    };
    const adjective = vote('adjective', 'AdjN', 'NAdj');
    const demonstrative = vote('demonstrative', 'DemN', 'NDem');
    const adposition = (lex.syntax?.adposition === 'postposition') ? 'postposition' : 'preposition';
    const verbFinal = order.indexOf('V') > order.indexOf('O');
    const prep = wordFor('at');
    const neg = wordFor('not') || wordFor('no');
    const completive = stage === 'jargon' ? null : (wordFor('finish') || wordFor('already'));
    const future = stage === 'jargon' ? null : (wordFor('soon') || wordFor('tomorrow'));
    const many = wordFor('many') || wordFor('all');
    const pron = (g) => wordFor(g);
    const pronouns = [];
    for (const g of ['I', 'you (sg)', 'he']) if (pron(g)) pronouns.push({ gloss: g, ipa: pron(g).ipa, form: pron(g).form });
    for (const [g, sg] of [['we', 'I'], ['you (pl)', 'you (sg)'], ['they', 'he']]) {
        if (stage !== 'jargon' && pron(g)) pronouns.push({ gloss: g, ipa: pron(g).ipa, form: pron(g).form });
        else if (pron(sg) && many) pronouns.push({ gloss: g, ipa: `${pron(sg).ipa} ${many.ipa}`, form: `${pron(sg).form} ${many.form}`, analytic: true });
    }
    const groupsUsed = [];
    for (const g of GROUPS) {
        const w = words.find((x, i) => groupAt[i] === g.id);
        if (w && w.senses.length > 1) groupsUsed.push({ word: w.form, senses: w.senses, note: g.note });
    }
    let reduplication = null;
    if (stage === 'expanded') {
        const ex = [];
        for (const [g, m] of [['small', 'very small, tiny'], ['speak', 'chatter, keep talking'], ['go', 'walk about'], ['laugh', 'laugh and laugh']]) {
            const w = wordFor(g);
            if (w && !ex.some((e) => e.base === w.form)) ex.push({ base: w.form, ipa: `${w.ipa}${w.ipa}`, form: `${w.form}${w.form}`, meaning: m });
        }
        reduplication = { use: 'intensity and repetition, as in Tok Pisin toktok "chatter" and liklik "small"', examples: ex };
    }
    const grammar = {
        order, orderWhy, adjective, demonstrative, adposition,
        possession: verbFinal ? 'possessor before the noun, no marker' : (prep ? `noun, then the general preposition ${prep.form}, then the possessor (Tok Pisin haus bilong man)` : 'possessor after the noun, no marker'),
        inflection: 'none: no case, gender, agreement or tense endings; every word has one form',
        negation: neg ? `${neg.form} before the verb` : 'none recorded',
        tense: stage === 'jargon' ? 'none: time is told by words like yesterday and tomorrow'
            : `${completive ? `${completive.form} after the verb for a finished act` : 'no completive'}; ${future ? `${future.form} before the verb for a coming one` : 'no future word'}`,
        plural: many ? `none, or ${many.form} before the noun` : 'none',
        copula: 'none: "this boat big"',
        questions: 'yes-no by rising intonation alone; question words stay where the answer would be (Tok Pisin yu laik wanem?)',
        pronouns,
        multifunctional: groupsUsed,
        reduplication,
    };

    // --- sample sentences -------------------------------------------------------------------
    const tok = (w, gl) => ({ form: w.form, ipa: w.ipa, gloss: gl });
    const np = (noun, mods = {}) => {
        const n = wordFor(noun);
        if (!n) return null;
        let parts = [tok(n, noun)];
        if (mods.adj) { const a = wordFor(mods.adj); if (!a) return null; parts = adjective === 'AdjN' ? [tok(a, mods.adj), ...parts] : [...parts, tok(a, mods.adj)]; }
        if (mods.dem) { const d = wordFor(mods.dem); if (!d) return null; parts = demonstrative === 'DemN' ? [tok(d, mods.dem), ...parts] : [...parts, tok(d, mods.dem)]; }
        if (mods.poss) {
            const p = wordFor(mods.poss);
            if (!p) return null;
            if (verbFinal || !prep) parts = [tok(p, mods.poss), ...parts];
            else parts = [...parts, tok(prep, 'of'), tok(p, mods.poss)];
        }
        return parts;
    };
    const pp = (noun) => {
        const n = np(noun);
        if (!n || !prep) return n;
        return adposition === 'postposition' ? [...n, tok(prep, 'to')] : [tok(prep, 'to'), ...n];
    };
    const clause = ({ S, V, O, IO, time, negate, compl, fut, end }) => {
        const v = wordFor(V);
        if (!v || !S || (O === null) || (IO === null)) return null;
        const vp = [];
        if (negate) { if (!neg) return null; vp.push(tok(neg, 'not')); }
        if (fut) { if (!future) return null; vp.push(tok(future, 'FUT')); }
        vp.push(tok(v, V));
        if (compl) { if (!completive) return null; vp.push(tok(completive, 'COMPL')); }
        const objs = [...(IO || []), ...(O || [])];
        const slots = { S, V: vp, O: objs };
        const out = time ? [time] : [];
        for (const c of order) out.push(...(c === 'O' ? objs : slots[c]));
        if (end) out.push(...end);
        return out;
    };
    const one = (g) => { const w = wordFor(g); return w ? [tok(w, g)] : null; };
    const pronTok = (g) => { const p = pronouns.find((x) => x.gloss === g); return p ? [{ form: p.form, ipa: p.ipa, gloss: g }] : null; };
    const templates = [
        ['I give you fish.', () => clause({ S: one('I'), V: 'give', IO: one('you (sg)'), O: np('fish') })],
        ['Do you want cloth?', () => clause({ S: one('you (sg)'), V: 'want', O: np('cloth') })],
        ['This boat is big.', () => { const s = np('boat', { dem: 'this' }); const b = wordFor('big'); return s && b ? [...s, tok(b, 'big')] : null; }],
        ['The man did not see the ship.', () => clause({ S: np('man (human)'), V: 'see', O: np('ship') || np('boat'), negate: true })],
        ['Tomorrow we go to the market.', () => { const t = wordFor('tomorrow'); const pl = pp('market'); return t && pl ? clause({ S: pronTok('we'), V: 'go', time: tok(t, 'tomorrow'), O: pl }) : null; }],
        ['The merchant\'s house is far.', () => { const s = np('house', { poss: 'merchant' }); const f = wordFor('far'); return s && f ? [...s, tok(f, 'far')] : null; }],
        ['What do you want?', () => clause({ S: one('you (sg)'), V: 'want', O: one('what') })],
        ['I have already eaten.', () => clause({ S: one('I'), V: 'eat', compl: true })],
        ['I will come again soon.', () => { const ag = wordFor('again'); return clause({ S: one('I'), V: 'come', fut: true, end: ag ? [tok(ag, 'again')] : [] }); }],
        ['Give me water.', () => { const v = wordFor('give'); const me = one('I'); const w = np('water'); if (!v || !me || !w) return null; return verbFinal ? [...me, ...w, tok(v, 'give')] : [tok(v, 'give'), ...me, ...w]; }],
        ['The price is good.', () => { const s = np('price'); const g = wordFor('good'); return s && g ? [...s, tok(g, 'good')] : null; }],
    ];
    const sentences = [];
    for (const [english, make] of templates) {
        const t = make();
        if (!t) continue;
        const question = english.endsWith('?');
        sentences.push({
            english,
            words: t,
            form: t.map((x) => x.form).join(' ') + (question ? '?' : '.'),
            ipa: t.map((x) => x.ipa).join(' ') + (question ? '?' : ''),
            gloss: t.map((x) => x.gloss).join(' '),
        });
    }

    // --- what it leaves ------------------------------------------------------------------
    const leaves = inputs.map((inp) => ({
        lang: inp.lang.id,
        loans: words.filter((w) => w.from !== inp.lang.id && TRADE_DOMAINS.includes(w.domain)).slice(0, 8)
            .map((w) => ({ gloss: w.gloss, form: w.form, ipa: w.ipa, origin: w.from })),
    }));

    let lexC = 0, lexV = 0;
    for (const ipa of Object.keys(lex.segments)) { if (lex.segments[ipa].type === 'C') lexC++; else lexV++; }
    return {
        id, name: spec.name, from: spec.from, until: spec.until, years, stage, lexiconType,
        lexifier: lex.id,
        inputs: inputs.map((inp, k) => ({ id: inp.lang.id, name: inp.lang.name, family: inp.lang.family, host: !!inp.host, weight: inp.weight, share: share[k], words: counts[k], order: orders[k] })),
        inventory: {
            consonants: keptC, vowels: keptV,
            syllable: `${clusters ? '(C)(C)' : '(C)'}V${codaOK.size ? '(C)' : ''}`,
            codas: [...codaOK].sort(cmp),
            lexifierSizes: { consonants: lexC, vowels: lexV },
        },
        grammar,
        words,
        sentences,
        leaves,
    };
}
