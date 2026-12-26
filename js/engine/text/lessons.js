/**
 * Lessons (DJ, 21 Dec 2026, language idea 21: a language-learning page): eight
 * short lessons in any of the languages, from its sounds to a talk with a
 * stranger, in the order most beginners' books take (greetings and sounds
 * first, then the noun, the number, the verb and its times, then asking and
 * denying). Each has a rule or two read off the language's own grammar, a few
 * words, and sentences the translator says; then questions made from the
 * lesson, each with four answers.
 *
 * New sentences use mostly words already met, the way graded readers are
 * written (Nation 2001, Learning Vocabulary in Another Language, for whom a
 * learner needs about 95% of a text's words known), and the questions
 * ask for recall, which teaches better than reading again (Roediger & Karpicke
 * 2006, "Test-enhanced learning"). Worked out live; nothing is stored.
 */

import { derive } from '../rng.js';
import { wordToIpa } from '../features.js';
import { spellEntry } from '../phonology/romanise.js';

/** English sounds near an IPA one, for a first guess; the rest get a note of their kind. */
export const LIKE = { p: 'spin', b: 'bin', t: 'stop', d: 'dog', k: 'skin', 'ɡ': 'go', m: 'man', n: 'no', 'ŋ': 'sing', f: 'fan', v: 'van', s: 'sun', z: 'zoo', 'ʃ': 'ship', 'ʒ': 'measure', 'θ': 'thin', 'ð': 'this', h: 'hat', l: 'leg', 'ɹ': 'red', j: 'yes', w: 'wet', 't͡ʃ': 'chip', 'd͡ʒ': 'jam', i: 'machine', u: 'rule', e: 'café', 'e̞': 'bed', 'ɛ': 'bed', a: 'father', 'ɑ': 'father', o: 'go, cut short', 'o̞': 'got', 'ɔ': 'thought', 'ə': 'about', 'ɪ': 'bit', 'ʊ': 'book', 'ʌ': 'cup', 'æ': 'cat' };
export const HOW = { x: 'ch in Scottish loch', 'ɣ': 'a voiced ch, as in Greek gamma', 'ʔ': 'the catch in uh-oh', 'ɾ': 'the quick t of American water', r: 'a rolled r', 'ɲ': 'ny in canyon', 'ʎ': 'lli in million', c: 'k said further forward, almost ky', q: 'k said at the back of the throat', 'ɸ': 'f with both lips', 'β': 'v with both lips', y: 'ee with rounded lips', 'ø': 'e with rounded lips', 'ɯ': 'oo with spread lips', 'ɨ': 'between ee and oo', 'χ': 'a rough ch at the back of the throat', 'ʁ': 'a French r', 'ħ': 'a breathy h from the throat', 't͡s': 'ts in cats', 'd͡z': 'ds in beds', 'ɬ': 'Welsh ll' };
const soundNote = (ph) => {
    if (LIKE[ph]) return `as in ${LIKE[ph]}`;
    if (HOW[ph]) return HOW[ph];
    if (/ʼ$/.test(ph)) return `${ph.slice(0, -1)} with a pop of the throat (an ejective)`;
    if (/ʰ$/.test(ph)) return `${ph.slice(0, -1)} with a puff of breath, as in English ${LIKE[ph.slice(0, -1)] ? 'at the start of a word' : 'pin'}`;
    if (/ʷ$/.test(ph)) return `${ph.slice(0, -1)} with rounded lips`;
    if (/ʲ$/.test(ph)) return `${ph.slice(0, -1)} with a y in it`;
    if (/ː$/.test(ph)) return `${ph.slice(0, -1)} held longer`;
    if (/\u0303/.test(ph)) return 'said through the nose, as in French bon';
    return null;
};

export const ORDER = { SVO: 'doer, action, thing, as in English', SOV: 'doer, thing, action: the verb comes last, as in Japanese and Turkish', VSO: 'action, doer, thing: the verb comes first, as in Irish and Welsh', VOS: 'action, thing, doer, as in Malagasy', OVS: 'thing, action, doer, a rare order', OSV: 'thing, doer, action, the rarest order' };

export const POLAR = { 'particle-final': 'has a small word at its end', 'particle-initial': 'has a small word at its start', 'particle-second': 'has a small word after its first word', 'verb-suffix': 'puts an ending on the verb', inversion: 'puts the verb first, as in English \u201cis he?\u201d' };
/** The two stress rules whose own notes a beginner could not read. */
export const STRESS = { moraicTrochee: 'Lean on the second-to-last syllable if it is long or ends in a consonant, otherwise on the one before it, as in Latin.', iambic: 'Lean on every second beat, counting from the start of the word.' };
export const NOT = { before: 'a word before the verb', after: 'a word after the verb', prefix: 'a piece on the front of the verb', suffix: 'an ending on the verb', double: 'two words, one on each side of the verb, as in French', aux: 'a verb of its own, which takes the endings' };

/** One lesson: { id, title, rules: [text], words: [gloss], say: [English] }, before it is said. */
function plan(st) {
    const s = st.syntax || {}, c = st.paradigm?.categories || {};
    const cases = c.cases || [], tenses = c.tenses || [], numbers = c.numbers || [], art = c.articles || {};
    const times = { PST: 'the past', FUT: 'the future', PRF: 'what is done and still matters', PRS: 'the present', NPST: 'now and later', IPFV: 'what goes on', PFV: 'what is finished' };
    return [
        { id: 'sounds', title: 'Sounds', rules: [
STRESS[st.phonotactics?.stress?.rule] ?? (st.phonotactics?.stress?.note ? `${st.phonotactics.stress.note.split(/(?<=\.) /)[0].replace(/ — /g, ': ')}` : null),
            st.inventory.vowels.some((v) => v.f?.tone) || st.entries.some((e) => e.core && !e.retired && e.form?.some((p) => p.f?.tone)) ? 'The pitch of a syllable is part of the word: said on another note it may be another word.' : null,
        ], words: ['water', 'fire', 'sun', 'moon', 'mother', 'father'], say: [] },
        { id: 'hello', title: 'Hello', rules: [], words: ['yes', 'no', 'good', 'name'], say: ['Hello.', 'How are you?', 'I am well, thank you.', 'What is your name?', 'Goodbye.'] },
        { id: 'things', title: 'Things', words: ['house', 'dog', 'cat', 'tree', 'bread'],
            rules: [
                art.definite ? `\u201cThe\u201d is ${art.definite === 'word' ? 'a word of its own' : 'part of the noun'}${art.indefinite ? '; so is \u201ca\u201d' : ', and there is no \u201ca\u201d'}.` : 'There is no \u201cthe\u201d: \u201cdog\u201d and \u201cthe dog\u201d are said alike.',
                s.adjective === 'mixed' ? 'A describing word may come before its noun or after it.' : s.adjective === 'NAdj' ? 'A describing word follows its noun: \u201chouse big\u201d.' : 'A describing word comes before its noun, as in English.',
                c.genders?.length ? `Every noun belongs to one of ${c.genders.length} classes, and other words change to match.` : null,
            ],
            say: ['The house is big.', 'The dog is small.', 'This is bread.', 'This is my house.'] },
        { id: 'many', title: 'One and many', words: ['one', 'two', 'three', 'four', 'five'],
            rules: [
                numbers.includes('PL') ? `Nouns change for more than one${numbers.includes('DU') ? ', and again for exactly two' : ''}, where the language bothers to mark it.` : 'Nouns do not change for more than one: the number does the work.',
                s.numeral === 'NNum' ? 'The number follows the thing counted: \u201cdogs two\u201d.' : 'The number comes before the thing counted.',
                c.classifiers ? `Between number and thing there ${c.classifiers.use === 'optional' ? 'may stand' : 'stands'} a counting word, as in \u201cthree sheets of paper\u201d.` : null,
            ],
            say: ['I see two dogs.', 'The dogs are big.', 'Three women come.'] },
        { id: 'doing', title: 'Who does what', words: ['eat', 'see', 'give', 'child', 'woman'],
            rules: [
                ORDER[s.order] ? `The order is ${ORDER[s.order]}.` : null,
                cases.length ? `The ending of a noun says its part in the sentence (${cases.length} forms).` : 'Nouns have no case endings: place in the sentence says who does it.',
                (c.persons || []).length ? 'The verb changes with who does it.' : 'The verb is the same whoever does it.',
            ],
            say: ['The cat sees the dog.', 'The dog sees the cat.', 'I eat bread.', 'The woman gives the child bread.'] },
        { id: 'when', title: 'Yesterday and tomorrow', words: ['yesterday', 'tomorrow', 'day', 'night'],
            rules: [tenses.length > 1 ? `The verb has forms for ${tenses.map((t) => times[t]).filter(Boolean).join(', ')}.` : 'The verb does not change with time: words like \u201cyesterday\u201d say when.'],
            say: ['I see the sun.', 'Yesterday I saw the moon.', 'Tomorrow I will see the sea.'] },
        { id: 'asking', title: 'Asking and saying no', words: ['who', 'what', 'where', /fix$/.test(s.negation || '') ? 'when' : 'not'],
            rules: [
                POLAR[s.polar] ? `A yes-or-no question ${POLAR[s.polar]}.` : 'A yes-or-no question is a plain sentence said with a rising voice.',
                s.question === 'initial' ? 'A word like \u201cwhat\u201d goes first.' : 'A word like \u201cwhat\u201d stays where its answer would be.',
                `\u201cNot\u201d is ${NOT[s.negation] ?? 'a word of its own'}.`,
            ],
            say: ['Do you see the dog?', 'I do not see the dog.', 'Where is the water?', 'Who eats the bread?'] },
        { id: 'talk', title: 'A talk with a stranger', words: ['market', 'road', 'friend'], rules: ['No new rules: every piece of this has come before, or can be guessed.'],
            say: ['Good morning.', 'Where is the market?', 'It is near.', 'I want bread and water.', 'Thank you, my friend.'] },
    ];
}

/** The lessons of a language, said: `say(english)` is the translator. */
export function lessons(st, say, seed) {
    const by = new Map();
    for (const e of st.entries) if (!e.retired && !e.paradigm && e.form?.length && (!by.has(e.gloss) || (e.core && !by.get(e.gloss).core))) by.set(e.gloss, e);
    const word = (g) => { const e = by.get(g); return e && { english: g, ipa: wordToIpa(e.form), spelling: (spellEntry(st, e) || st.romanisation.spell(e.form)) }; };
    const out = plan(st).map((l) => {
        const said = l.say.map((en) => {
            try {
                const r = say(en);
                if (!r?.sentences?.length || r.missing?.size || r.missing?.length) return null;
                return { english: en, spelling: r.sentences.map((x) => x.spelling).join(' '), ipa: r.sentences.map((x) => x.ipa).join(' \u2016 '), words: r.sentences.flatMap((x) => x.words), sentences: r.sentences };
            } catch { return null; }
        }).filter(Boolean);
        return { id: l.id, title: l.title, rules: l.rules.filter(Boolean), words: l.words.map(word).filter(Boolean), said };
    });
    // the first lesson: the sounds English lacks, then the vowels, each with a common word that has it
    const common = [...by.values()].filter((e) => e.core).sort((a, b) => (a.rank ?? 999) - (b.rank ?? 999));
    const sounds = [...st.inventory.consonants, ...st.inventory.vowels].map((p) => ({ ipa: p.ipa, vowel: p.type === 'V', known: !!LIKE[p.ipa], note: soundNote(p.ipa) }))
        .map((x) => { const e = common.find((c) => c.form.some((p) => p.ipa === x.ipa)); return { ...x, example: e && { english: e.gloss, ipa: wordToIpa(e.form), spelling: (spellEntry(st, e) || st.romanisation.spell(e.form)) } }; })
        .filter((x) => x.example);
    out[0].sounds = sounds;
    // questions: from this lesson and those before it, the wrong answers from the same pool
    const met = [];
    for (const l of out) {
        const mine = [...l.words, ...l.said];
        met.push(...mine);
        const r = derive(seed, 'lessons', l.id);
        const kind = (x) => (x.words ? 's' : 'w');
        l.quiz = mine.map((x) => ({ x, k: r.float(0, 1) })).sort((a, b) => a.k - b.k).slice(0, 4).map(({ x }, i) => {
            const toEnglish = i % 2 === 0;
            const show = (y) => (toEnglish ? y.english : y.spelling);
            const others = [...new Set(met.filter((y) => y !== x && kind(y) === kind(x) && y.spelling !== x.spelling && y.english !== x.english).map(show))].filter((t) => t !== show(x));
            const wrong = others.map((t) => ({ t, k: r.float(0, 1) })).sort((a, b) => a.k - b.k).slice(0, 3).map((o) => o.t);
            const at = r.int(0, wrong.length);
            return { ask: toEnglish ? `What does \u201c${x.spelling}\u201d mean?` : `How do you say \u201c${x.english}\u201d?`, ipa: toEnglish ? x.ipa : null, answers: [...wrong.slice(0, at), show(x), ...wrong.slice(at)], right: at };
        }).filter((q) => q.answers.length > 1);
    }
    return out;
}
