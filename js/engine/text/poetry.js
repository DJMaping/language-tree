/**
 * Old poems (DJ, 20 Dec 2026, pick 8): a short verse in an old language
 * (a proto-language, or a stage spoken before 1000 AFA), made with the
 * poetic device its own sounds give it, as Earth's old poetries are.
 *
 * WHICH DEVICE A LANGUAGE'S VERSE USES
 *
 *  A metre counts or patterns something the language's sounds make
 *  distinctive, and different languages give it different things to count
 *  (Hanson and Kiparsky 1996, "A parametric theory of poetic meter",
 *  Language 72; Fabb and Halle 2008, Meter in Poetry; Fabb 2015, What is
 *  Poetry?). The engine reads the language and picks as Earth does:
 *
 *  - Tone, where words are told apart by pitch: Chinese regulated verse
 *    (jintishi, from the 7th century) counts five or seven syllables to the
 *    line and sets level against oblique tones, the 2nd and 4th syllables of
 *    a line unlike each other, a couplet's lines opposed and the next couplet
 *    joined to it (粘对, "adhesion and opposition"), and rhymes its even lines
 *    (Liu 1962, The Art of Chinese Poetry; Kao and Mei 1971, "Syntax,
 *    diction, and imagery in T'ang poetry", HJAS 31).
 *  - Length, where long and short vowels tell words apart: quantitative
 *    verse counts heavy and light syllables, as Greek and Latin (Allen 1973,
 *    Accent and Rhythm), Arabic ʿarūḍ and Sanskrit do. The Sanskrit śloka of
 *    the epics has four quarters (pāda) of eight syllables, the 5th light
 *    and the 6th heavy, the 7th heavy in the odd quarters and light in the
 *    even (Macdonell 1927, A Sanskrit Grammar for Students, appendix II).
 *  - Stress on the first syllable: alliterative verse. Old English, Old Norse
 *    and Old Saxon verse split each long line into two halves of two stresses
 *    each, and the first stressed syllable of the second half (the head-stave)
 *    begins with the same sound as a stressed syllable of the first; any
 *    vowel alliterates with any vowel, and sp, st, sc only with themselves
 *    (Sievers 1893, Altgermanische Metrik; Minkova 2003, Alliteration and
 *    Sound Change in Early English). Where the stress falls on the word's
 *    first syllable, a stressed syllable's onset is the word's first sound,
 *    and alliteration comes easy: the Finnish Kalevala alliterates too
 *    (Kiparsky 1968, "Metrics and morphophonemics in the Kalevala").
 *  - Stress fixed elsewhere (on the last, the penult or the antepenult), or
 *    open syllables only: stress tells no words apart, so the verse counts
 *    syllables, as French (the alexandrine), Polish (the 13-syllable line)
 *    and the Spanish romances (eight syllables, the even lines rhymed) do;
 *    and where every syllable is open, as in Japanese, it counts them 5-7-5-7-7
 *    (waka) and leaves rhyme aside, every word ending in one of a few vowels.
 *  - Stress that moves with syllable weight: accentual verse, counting the
 *    beats, as English ballad metre does (four beats, then three, the
 *    second and fourth lines rhymed: Attridge 1982, The Rhythms of English
 *    Poetry).
 *  - Rhyme is added only where it marks the verse: where the words' endings,
 *    counted from the last stressed vowel, are many and none is common
 *    (codas and varied endings), so that two words rhyming is a choice and
 *    not chance.
 *  - Parallelism needs no sound at all: a couplet says one thing twice in the
 *    same frame with paired words (sun and moon, sky and earth), as Biblical
 *    Hebrew and Ugaritic verse (Lowth 1753; Berlin 1985, The Dynamics of
 *    Biblical Parallelism), the Maya couplets of the Popol Vuh (Tedlock 1983)
 *    and Rotinese ritual speech (Fox 1977, 2014) do; Jakobson (1966,
 *    "Grammatical parallelism and its Russian facet", Language 42) found it in
 *    oral verse the world over. A language takes it one time in four, its
 *    own stream deciding.
 *
 *  The poem is then composed: lines on one theme, each an English line the
 *  translator (text/translate, Rust) says in the language's words, chosen so that
 *  each line keeps the device (its count, its weights, its staves, its tones,
 *  its rhyme); a line that cannot be kept is the nearest the language offers,
 *  and is marked so. Each draw comes from its own derive() stream.
 */

import { derive } from '../rng.js';
import { syllabify, assignStress } from '../phonology/phonotactics.js';
import { dict } from '../own.js';

export const DEVICES = dict({
    tonal: { name: 'Tone-patterned verse', earth: 'Chinese regulated verse (jintishi), Vietnamese luật thơ', mark: '○ a syllable without a high tone, ● a high tone' },
    quantitative: { name: 'Quantitative verse', earth: 'Greek and Latin hexameter, the Sanskrit śloka, Arabic ʿarūḍ', mark: '– a heavy syllable (a long vowel, or a closed syllable), ⏑ a light one' },
    alliterative: { name: 'Alliterative verse', earth: 'Old English Beowulf, the Old Norse Eddas, the Old Saxon Heliand, the Finnish Kalevala', mark: '/ a stressed syllable, x an unstressed one, | the break between the half-lines; the staves that alliterate are in bold' },
    syllabic: { name: 'Syllabic verse', earth: 'the French alexandrine, Polish syllabic verse, the Spanish romance, Japanese waka', mark: 'the syllables counted, set apart by ·' },
    accentual: { name: 'Accentual verse', earth: 'English and German ballad metre', mark: '/ a beat (a stressed syllable), x an unstressed one' },
    parallel: { name: 'Parallel verse', earth: 'Biblical Hebrew and Ugaritic verse, Maya couplets (Popol Vuh), Rotinese ritual speech', mark: 'the paired words of each couplet, one line beneath the other' },
});

export const SOURCES = [
    'Allen, W. S. 1973. Accent and Rhythm: Prosodic Features of Latin and Greek. Cambridge University Press.',
    'Attridge, D. 1982. The Rhythms of English Poetry. Longman.',
    'Berlin, A. 1985. The Dynamics of Biblical Parallelism. Indiana University Press.',
    'Fabb, N. 2015. What is Poetry? Language and Memory in the Poems of the World. Cambridge University Press.',
    'Fabb, N. and Halle, M. 2008. Meter in Poetry: A New Theory. Cambridge University Press.',
    'Fox, J. J. 1977. Roman Jakobson and the comparative study of parallelism. In Roman Jakobson: Echoes of His Scholarship. Peter de Ridder. (and Explorations in Semantic Parallelism, ANU Press, 2014.)',
    'Hanson, K. and Kiparsky, P. 1996. A parametric theory of poetic meter. Language 72: 287-335.',
    'Jakobson, R. 1966. Grammatical parallelism and its Russian facet. Language 42: 399-429.',
    'Kiparsky, P. 1968. Metrics and morphophonemics in the Kalevala. In Studies Presented to Roman Jakobson by His Students. Slavica.',
    'Liu, J. J. Y. 1962. The Art of Chinese Poetry. University of Chicago Press.',
    'Lowth, R. 1753. De sacra poesi Hebraeorum praelectiones academicae. Oxford.',
    'Macdonell, A. A. 1927. A Sanskrit Grammar for Students, 3rd ed., appendix II (metre). Oxford University Press.',
    'Minkova, D. 2003. Alliteration and Sound Change in Early English. Cambridge University Press.',
    'Sievers, E. 1893. Altgermanische Metrik. Niemeyer.',
    'Tedlock, D. 1983. The Spoken Word and the Work of Interpretation. University of Pennsylvania Press.',
];

/** Rhyme marks verse where the endings are many and none common (see above). */
export const RHYME = { distinct: 40, chance: 0.03 };
/** A language is tonal for its verse where this share of its words carry a tone, long where this share carry a long vowel. */
export const TONAL_SHARE = 0.1;
export const LONG_SHARE = 0.05;
/** The share of languages whose verse is parallel couplets rather than their sounds' device. */
export const PARALLEL_SHARE = 0.25;

/** The themes of old verse, each with the words its lines are made of: nouns, [verb, its English -s form], adjectives. */
export const THEMES = [
    { id: 'lament', title: 'A lament', nouns: ['king', 'warrior', 'mother', 'son', 'friend', 'house', 'hall', 'fire', 'grave', 'night'],
        verbs: [['sleep', 'sleeps'], ['die', 'dies'], ['weep', 'weeps'], ['fall', 'falls'], ['go', 'goes'], ['lie', 'lies']], adjs: ['cold', 'dark', 'old', 'empty', 'silent', 'long'] },
    { id: 'sea', title: 'The sea', nouns: ['sea', 'wave', 'ship', 'wind', 'bird', 'shore', 'star', 'fish', 'sail', 'storm'],
        verbs: [['rise', 'rises'], ['fall', 'falls'], ['cry', 'cries'], ['sleep', 'sleeps'], ['come', 'comes'], ['go', 'goes'], ['fly', 'flies']], adjs: ['cold', 'deep', 'dark', 'wide', 'grey', 'wild'] },
    { id: 'seasons', title: 'The year turns', nouns: ['sun', 'moon', 'rain', 'river', 'tree', 'flower', 'snow', 'field', 'leaf', 'grass'],
        verbs: [['rise', 'rises'], ['shine', 'shines'], ['fall', 'falls'], ['grow', 'grows'], ['sleep', 'sleeps'], ['die', 'dies'], ['come', 'comes']], adjs: ['bright', 'green', 'white', 'warm', 'cold', 'young'] },
    { id: 'gods', title: 'Praise of the gods', nouns: ['god', 'sky', 'fire', 'king', 'mountain', 'sun', 'star', 'thunder', 'spirit', 'light'],
        verbs: [['shine', 'shines'], ['burn', 'burns'], ['rise', 'rises'], ['speak', 'speaks'], ['sing', 'sings'], ['see', 'sees'], ['live', 'lives']], adjs: ['high', 'strong', 'bright', 'great', 'old', 'holy'] },
    { id: 'war', title: 'The battle', nouns: ['warrior', 'sword', 'shield', 'horse', 'spear', 'king', 'enemy', 'blood', 'army', 'field'],
        verbs: [['fall', 'falls'], ['die', 'dies'], ['run', 'runs'], ['fight', 'fights'], ['cry', 'cries'], ['break', 'breaks'], ['fly', 'flies']], adjs: ['red', 'strong', 'sharp', 'black', 'brave', 'proud'] },
];

/**
 * The word pairs of parallel verse, as Earth's traditions pair them (Fox 2014:
 * dyadic sets; Hebrew day//night, sun//moon, heavens//earth; K'iche' sky//earth,
 * mother//father), each with a pair of verbs or adjectives said of them.
 */
export const DYADS = [
    { a: 'sun', b: 'moon', v: [['rise', 'rises'], ['shine', 'shines']], adj: ['bright', 'white'] },
    { a: 'sky', b: 'earth', v: [['weep', 'weeps'], ['sleep', 'sleeps']], adj: ['high', 'wide'] },
    { a: 'day', b: 'night', v: [['come', 'comes'], ['go', 'goes']], adj: ['long', 'dark'] },
    { a: 'mother', b: 'father', v: [['weep', 'weeps'], ['sleep', 'sleeps']], adj: ['old', 'tired'] },
    { a: 'mountain', b: 'river', v: [['stand', 'stands'], ['run', 'runs']], adj: ['high', 'deep'] },
    { a: 'hand', b: 'foot', v: [['work', 'works'], ['walk', 'walks']], adj: ['strong', 'tired'] },
    { a: 'stone', b: 'tree', v: [['stand', 'stands'], ['fall', 'falls']], adj: ['hard', 'old'] },
    { a: 'king', b: 'people', v: [['speak', 'speaks'], ['listen', 'listens']], adj: ['great', 'glad'] },
];

const POOL = 96;
const NUMBER_WORDS = { 5: 'five', 7: 'seven', 8: 'eight', 10: 'ten', 12: 'twelve' };
const PAIRS_FROM = 36;
const CONTENT = ['n', 'v', 'adj', 'adv'];

const live = (st) => st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
const ruleOf = (st) => st.phonotactics?.stress?.rule || 'penultimate';
const ipaOf = (phs) => phs.map((p) => p.ipa).join('');

/** A word's ending from its last stressed vowel on (the rhyme), by the language's stress rule. */
export function rhymeKey(form, pt, rule) {
    const sylls = assignStress(syllabify(form, pt), rule);
    let idx = sylls.findIndex((s) => s.stress === 1);
    if (idx < 0) idx = sylls.length - 1;
    return sylls.slice(idx).map((s, k) => ipaOf(k === 0 ? [...s.nucleus, ...s.coda] : [...s.onset, ...s.nucleus, ...s.coda])).join('');
}

/**
 * What a language's sounds offer its verse, read off its words.
 * -> { words, tone, long, rule, open, distinct, top, chance }
 */
export function measure(st) {
    const pt = st.phonotactics;
    const rule = ruleOf(st);
    const content = live(st).filter((e) => ['n', 'v', 'adj'].includes(e.pos));
    let toned = 0, long = 0;
    const rhymes = new Map();
    for (const e of content) {
        if (e.form.some((p) => p.type === 'V' && p.f?.tone)) toned++;
        if (e.form.some((p) => p.type === 'V' && p.f?.long)) long++;
        const k = rhymeKey(e.form, pt, rule);
        rhymes.set(k, (rhymes.get(k) ?? 0) + 1);
    }
    const n = content.length || 1;
    let top = 0, chance = 0;
    for (const c of rhymes.values()) { if (c > top) top = c; chance += (c / n) * (c / n); }
    return { words: content.length, tone: toned / n, long: long / n, rule, open: !(pt?.coda?.max > 0), distinct: rhymes.size, top: top / n, chance };
}

const pct = (x) => `${Math.round(x * 100)}%`;

/**
 * The device a language's verse uses, and why.
 * -> { device, eligible: [device], rhyme: bool, measures, why: [line] }
 */
export function deviceFor(st, seed) {
    const m = measure(st);
    const why = [];
    const eligible = [];
    if (m.tone >= TONAL_SHARE) { eligible.push('tonal'); why.push(`${pct(m.tone)} of its words carry a high tone, so pitch tells words apart and the verse can set high against toneless syllables, as Chinese regulated verse sets level against oblique tones`); }
    if (m.long >= LONG_SHARE) { eligible.push('quantitative'); why.push(`${pct(m.long)} of its words have a long vowel, so length tells words apart and the verse can count heavy and light syllables, as Greek, Latin and Sanskrit verse do`); }
    if (m.rule === 'initial') { eligible.push('alliterative'); why.push('its stress falls on the first syllable, so a stressed syllable begins with the word\u2019s first sound and alliteration marks the beat, as in Old English and Old Norse verse'); }
    if (['final', 'penultimate', 'antepenultimate'].includes(m.rule) || m.open) {
        eligible.push('syllabic');
        why.push(m.open ? 'its syllables are all open, so the verse counts them, as Japanese waka counts 5-7-5-7-7' : `its stress is fixed (${m.rule === 'final' ? 'on the last syllable' : m.rule === 'penultimate' ? 'on the next to last' : 'on the third from last'}) and tells no words apart, so the verse counts syllables, as French and Polish verse do`);
    }
    if (['moraicTrochee', 'iambic'].includes(m.rule)) { eligible.push('accentual'); why.push('its stress moves with the weight of the syllables, so where the beats fall is the language\u2019s own, and the verse counts them, as English ballad metre does'); }
    eligible.push('parallel');
    const rhyme = !m.open && m.distinct >= RHYME.distinct && m.chance <= RHYME.chance;
    why.push(rhyme ? `its words end in ${m.distinct} different ways from the last stressed vowel on, the commonest ending on ${pct(m.top)} of them, so a rhyme is a choice and can mark the lines`
        : m.open ? 'every syllable is open, so its words end in only a few ways and rhyme would come by chance; the verse leaves it aside, as Japanese does'
            : `its words end in only ${m.distinct} ways from the last stressed vowel on (the commonest on ${pct(m.top)} of them), so rhyme would come by chance and the verse leaves it aside`);
    let device = eligible[0];
    if (device !== 'parallel' && derive(seed, 'poetry', 'parallel').bool(PARALLEL_SHARE)) {
        device = 'parallel';
        why.push('like many oral traditions, its old verse is built of parallel couplets instead (its own draw)');
    }
    return { device, eligible, rhyme, measures: m, why };
}

/** The form of a device for a language: line count and what each line keeps. */
export function formOf(device, info) {
    const rhyme = info.rhyme && ['tonal', 'syllabic', 'accentual'].includes(device);
    const rhymes = rhyme ? [[3, 1]] : [];
    if (device === 'tonal') return { lines: 4, choose: [5, 7], rhymes, text: `four lines of {n} syllables, the 2nd and 4th syllables of each line of unlike tone, the lines paired by opposition and joined by adhesion${rhyme ? ', the 2nd and 4th lines rhymed' : ''}` };
    if (device === 'quantitative') return { lines: 4, syllables: [8, 8, 8, 8], rhymes, text: 'a śloka: four quarters of eight syllables, the 5th light and the 6th heavy, the 7th heavy in the 1st and 3rd and light in the 2nd and 4th' };
    if (device === 'alliterative') return { lines: 4, halves: true, rhymes, text: 'four long lines, each of two half-lines, the first stressed syllable of the second half alliterating with a stressed syllable of the first' };
    if (device === 'syllabic') {
        if (info.measures.open) return { lines: 5, syllables: [5, 7, 5, 7, 7], rhymes: [], text: 'five lines of 5, 7, 5, 7 and 7 syllables' };
        return { lines: 4, choose: [8, 10, 12], rhymes, text: `four lines of {n} syllables${rhyme ? ', the 2nd and 4th rhymed' : ''}` };
    }
    if (device === 'accentual') return { lines: 4, beats: [4, 3, 4, 3], rhymes, text: `four lines of four, three, four and three beats${rhyme ? ', the 2nd and 4th rhymed' : ''}` };
    return { lines: 4, couplets: true, rhymes: [], text: 'two couplets, each saying one thing twice in the same frame with paired words' };
}

// ── a line's sounds ──────────────────────────────────────────────────────────

/** The stave a stressed syllable alliterates on: its first consonant, s+stop as one, any vowel as any vowel. */
function staveOf(syl) {
    const on = [...(syl.appendix || []), ...syl.onset];
    if (!on.length) return 'V';
    if (on[0].ipa === 's' && on[1] && ['p', 't', 'k'].includes(on[1].ipa)) return 's' + on[1].ipa;
    return on[0].ipa;
}

/**
 * A phrase's syllables, read off the translator's words: each
 * { ipa, stress (0/1/2; function words unstressed), heavy, high, stave, word }.
 */
function phraseSyllables(st, sentences) {
    const pt = st.phonotactics;
    const rule = ruleOf(st);
    const pos = new Map(st.entries.map((e) => [e.id, e.pos]));
    const out = [];
    let w = 0;
    for (const s of sentences) {
        for (const word of s.words || []) {
            if (!Array.isArray(word.form) || !word.form.length) continue;
            const content = CONTENT.includes(pos.get(word.entryId));
            const sylls = assignStress(syllabify(word.form, pt), rule);
            sylls.forEach((y, k) => {
                const weight = y.nucleus.reduce((a, v) => a + (v.f?.long ? 2 : 1), 0) + (y.coda.length ? 1 : 0);
                out.push({
                    ipa: ipaOf([...(y.appendix || []), ...y.onset, ...y.nucleus, ...y.coda]), stress: content ? y.stress : 0,
                    heavy: weight >= 2, long: y.nucleus.some((v) => v.f?.long), high: y.nucleus.some((v) => v.f?.tone),
                    stave: staveOf(y), word: w, first: k === 0, last: k === sylls.length - 1, coda: y.coda.length > 0, onset: (y.appendix?.length || 0) + y.onset.length > 0,
                    tail: ipaOf([...y.nucleus, ...y.coda]),
                });
            });
            w++;
        }
    }
    return out;
}

/** A line made of phrases: its syllables, the coda before a vowel-initial word carried over (it makes the syllable light, as in Latin and Sanskrit). */
function lineOf(phrases) {
    const syl = [];
    const breaks = [];
    let w = 0;
    for (const p of phrases) {
        if (syl.length) breaks.push(syl.length);
        for (const y of p.syllables) syl.push({ ...y, word: y.word + w });
        w += p.words;
    }
    for (let i = 0; i + 1 < syl.length; i++) {
        if (syl[i].last && syl[i].coda && syl[i + 1].first && !syl[i + 1].onset) syl[i] = { ...syl[i], heavy: syl[i].long };
    }
    // the rhyme: from the last stressed vowel of the line on
    let r = -1;
    for (let i = syl.length - 1; i >= 0; i--) if (syl[i].stress === 1) { r = i; break; }
    if (r < 0) r = syl.length - 1;
    const rhyme = r < 0 ? '' : syl[r].tail + syl.slice(r + 1).map((y) => y.ipa).join('');
    const beats = syl.filter((y) => y.stress === 1).length;
    return { phrases, syllables: syl, breaks, rhyme, beats, lastWord: phrases[phrases.length - 1].lastWord };
}

// ── composing ────────────────────────────────────────────────────────────────

/** A pick from [{item, w}] with one draw. */
function pickShare(rng, items) {
    let total = 0;
    for (const x of items) total += x.w;
    let r = rng.float(0, total);
    for (const x of items) { if ((r -= x.w) < 0) return x.item; }
    return items[items.length - 1].item;
}

/** An array in an order drawn from `rng` (Fisher-Yates from the end). */
function shuffled(rng, arr) {
    const out = arr.slice();
    for (let i = out.length - 1; i > 0; i--) {
        const j = rng.int(0, i);
        const t = out[i]; out[i] = out[j]; out[j] = t;
    }
    return out;
}

/** A translated English line as a phrase: { english, spelling, ipa, gloss, words, syllables, lastWord } or null. */
function phraseOf(st, say, english) {
    let r;
    try { r = say(english); } catch { return null; }
    if (!r?.sentences?.length || r.missing?.size || r.missing?.length) return null;
    const syllables = phraseSyllables(st, r.sentences);
    if (!syllables.length) return null;
    const words = r.sentences.flatMap((s) => (s.words || []).filter((w) => Array.isArray(w.form) && w.form.length));
    return {
        english, spelling: r.sentences.map((s) => s.spelling).join(' ').replace(/[.!?]+$/, ''), ipa: r.sentences.map((s) => s.ipa).join(' '),
        gloss: r.sentences.map((s) => s.gloss).filter(Boolean).join(' | '), sentences: r.sentences, syllables, words: words.length,
        lastWord: words.length ? words[words.length - 1].ipa : '',
    };
}

/** The English lines of a theme the language has words for, in an order drawn from its stream. */
function themeLines(theme, by, rng) {
    const n = theme.nouns.filter((g) => by.has(g));
    const v = theme.verbs.filter(([g]) => by.has(g));
    const a = theme.adjs.filter((g) => by.has(g));
    const out = [];
    for (const x of n) {
        for (const [, s] of v) out.push(`The ${x} ${s}.`);
        for (const y of a) out.push(`The ${x} is ${y}.`);
    }
    for (const x of n) for (const y of a) for (const [, s] of v) out.push(`The ${y} ${x} ${s}.`);
    return shuffled(rng, out);
}

/** How far a line is from the form at line `k` (0 keeps it), given the lines before it. */
function misfit(device, form, k, line, done) {
    let bad = 0;
    const syl = line.syllables;
    if (form.syllables) bad += Math.abs(syl.length - form.syllables[k]);
    if (form.beats) bad += Math.abs(line.beats - form.beats[k]);
    if (device === 'quantitative' && syl.length === 8) {
        const odd = k % 2 === 0;
        if (syl[4].heavy) bad++;
        if (!syl[5].heavy) bad++;
        if (syl[6].heavy !== odd) bad++;
    }
    if (device === 'tonal' && syl.length >= 4) {
        if (syl[1].high === syl[3].high) bad++;
        // a couplet's lines opposed on the 2nd syllable, the next couplet's first line joined to the line before it
        if (k > 0 && done[k - 1].syllables.length >= 2) {
            const prev = done[k - 1].syllables[1].high;
            if (k % 2 === 1 ? syl[1].high === prev : syl[1].high !== prev) bad++;
        }
    }
    if (device === 'alliterative') {
        const half = line.breaks[0];
        const a = syl.slice(0, half).filter((y) => y.stress === 1);
        const b = syl.slice(half).filter((y) => y.stress === 1);
        if (a.length < 2) bad++;
        if (b.length < 1) bad += 2;
        else if (!a.some((y) => y.stave === b[0].stave)) bad += 2;
    }
    for (const [x, y] of form.rhymes) {
        if (x === k && done[y]) {
            if (line.rhyme !== done[y].rhyme || line.lastWord === done[y].lastWord) bad++;
        }
    }
    return bad;
}

/** Scansion marks for a line, a mark per syllable. */
function marksOf(device, line) {
    return line.syllables.map((y) => {
        if (device === 'quantitative') return y.heavy ? '–' : '⏑';
        if (device === 'tonal') return y.high ? '●' : '○';
        if (device === 'alliterative' || device === 'accentual') return y.stress === 1 ? '/' : 'x';
        return '·';
    });
}

/** The staves of an alliterative line that alliterate (syllable indices). */
function stavesOf(line) {
    const half = line.breaks[0] ?? line.syllables.length;
    const b = line.syllables.slice(half).map((y, i) => ({ y, i: i + half })).filter(({ y }) => y.stress === 1);
    if (!b.length) return [];
    const key = b[0].y.stave;
    return line.syllables.map((y, i) => ({ y, i })).filter(({ y }) => y.stress === 1 && y.stave === key).map(({ i }) => i);
}

/** A phrase after the first of its line begins in lower case. */
const lower = (s, i) => (i ? s.charAt(0).toLowerCase() + s.slice(1) : s);

/** A line as the poem gives it. */
function lineOut(device, line, bad) {
    const p = line.phrases;
    return {
        english: p.map((x, i) => lower(x.english.replace(/[.!?]+$/, ''), i)).join(', '),
        spelling: p.map((x, i) => lower(x.spelling, i)).join(device === 'alliterative' ? ' | ' : ', '),
        ipa: p.map((x) => x.ipa).join(' | '), gloss: p.map((x) => x.gloss).join(' | '),
        sentences: p.flatMap((x) => x.sentences),
        syllables: line.syllables.map((y) => y.ipa), marks: marksOf(device, line), breaks: line.breaks,
        staves: device === 'alliterative' ? stavesOf(line) : [], count: line.syllables.length, beats: line.beats, rhyme: line.rhyme, fits: bad === 0,
    };
}

/** Compose lines for a counted, weighted, toned, beaten or alliterating form. */
function composeLines(st, say, seed, device, form, by) {
    const trng = derive(seed, 'poetry', 'theme');
    const theme = THEMES[trng.int(0, THEMES.length - 1)];
    const english = themeLines(theme, by, derive(seed, 'poetry', 'lines', theme.id));
    const pool = [];
    for (const en of english) {
        if (pool.length >= POOL) break;
        const p = phraseOf(st, say, en);
        if (p) pool.push(p);
    }
    const singles = form.halves ? [] : pool.map((p) => [p]);
    const pairs = [];
    const base = pool.slice(0, PAIRS_FROM);
    for (const x of base) for (const y of base) if (x !== y) pairs.push([x, y]);
    const cands = [...singles, ...pairs];
    // a form that may take one of several line lengths takes the one the language's lines fall into most often (the first of a tie)
    let size = null;
    if (form.choose) {
        let most = -1;
        for (const n of form.choose) {
            let c = 0;
            for (const x of cands) if (x.reduce((a, p) => a + p.syllables.length, 0) === n) c++;
            if (c > most) { most = c; size = n; }
        }
        form = { ...form, syllables: Array(form.lines).fill(size) };
    }
    const done = [];
    const used = new Set();
    const lines = [];
    for (let k = 0; k < form.lines; k++) {
        let best = null, bestBad = Infinity;
        for (const c of cands) {
            if (c.some((p) => used.has(p.english))) continue;
            const line = lineOf(c);
            const bad = misfit(device, form, k, line, done);
            if (bad < bestBad) { best = line; bestBad = bad; if (bad === 0) break; }
        }
        if (!best) break;
        for (const p of best.phrases) used.add(p.english);
        done.push(best);
        lines.push(lineOut(device, best, bestBad));
    }
    return { theme, lines, size };
}

/** Compose parallel couplets: the same frame said of paired words, checked to be the same frame in the language. */
function composeCouplets(st, say, seed, by) {
    const rng = derive(seed, 'poetry', 'couplets');
    const pos = new Map(st.entries.map((e) => [e.id, e.pos]));
    const frames = [];
    for (const d of DYADS) {
        if (!by.has(d.a) || !by.has(d.b)) continue;
        if (by.has(d.v[0][0]) && by.has(d.v[1][0])) frames.push({ d, a: `The ${d.a} ${d.v[0][1]}.`, b: `The ${d.b} ${d.v[1][1]}.` });
        if (by.has(d.adj[0]) && by.has(d.adj[1])) frames.push({ d, a: `The ${d.a} is ${d.adj[0]}.`, b: `The ${d.b} is ${d.adj[1]}.` });
    }
    const lines = [];
    const usedDyads = [];
    for (const f of shuffled(rng, frames)) {
        if (lines.length >= 4) break;
        if (usedDyads.includes(f.d.a)) continue;
        const pa = phraseOf(st, say, f.a), pb = phraseOf(st, say, f.b);
        if (!pa || !pb) continue;
        // the same frame: every word but the paired ones glossed alike, in the same place
        const skel = (p) => p.sentences.flatMap((s) => s.words || []).map((w) => (CONTENT.includes(pos.get(w.entryId)) ? 'X' : w.gloss)).join(' ');
        if (skel(pa) !== skel(pb)) continue;
        usedDyads.push(f.d.a);
        for (const p of [pa, pb]) {
            const line = lineOf([p]);
            lines.push({ ...lineOut('parallel', line, 0), pair: p === pa ? f.d.a : f.d.b });
        }
    }
    return { theme: { id: 'parallel', title: 'Couplets' }, lines };
}

/**
 * An old poem in a language. `say(english)` is the translator bound to it;
 * `seed` the family's seed and the language; `device` to force one of the
 * eligible devices (the view's choice), else the language's own.
 * -> { device, name, earth, mark, form, why, eligible, measures, theme, title, lines: [...], translation }
 */
export function poem(st, say, seed, device = null) {
    const info = deviceFor(st, seed);
    const dev = device && info.eligible.includes(device) ? device : info.device;
    const form = formOf(dev, info);
    const by = new Map();
    for (const e of live(st)) if (!by.has(e.gloss) || (e.core && !by.get(e.gloss).core)) by.set(e.gloss, e);
    const made = dev === 'parallel' ? composeCouplets(st, say, seed, by) : composeLines(st, say, seed, dev, form, by);
    const formText = made.size == null ? form.text : form.text.replace('{n}', NUMBER_WORDS[made.size]);
    // the rhymed lines
    made.lines.forEach((l, k) => { l.scheme = form.rhymes.some(([x, y]) => x === k || y === k) ? 'a' : ''; });
    return {
        device: dev, name: DEVICES[dev].name, earth: DEVICES[dev].earth, mark: DEVICES[dev].mark, form: formText, why: info.why, eligible: info.eligible,
        chosen: info.device, rhyme: info.rhyme, measures: info.measures, theme: made.theme.id, title: made.theme.title, lines: made.lines,
        translation: made.lines.map((l) => l.english).join('\n'), kept: made.lines.filter((l) => l.fits).length,
    };
}
