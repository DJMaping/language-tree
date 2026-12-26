/**
 * The translator (DJ, 17 Oct 2026: "would it be possible to add a
 * translator? I can add a sentence and get the translated results").
 *
 * Two halves, and nothing in either is written per language:
 *
 *   ANALYSE  an English sentence into what it means grammatically: clauses,
 *            each with a verb (tense, negation, question), a subject, an
 *            object and obliques, each noun phrase with its number, its
 *            determiner, adjectives, numeral and possessor. English is only
 *            the way in; what comes out is the same glossed structure the
 *            sample sentences use (text/sentence.js).
 *   RENDER   that structure in any language as it stands: its own words (a
 *            meaning it has replaced comes out in its new word), its own
 *            endings (the cells that travelled through its sound changes),
 *            its own word order, adjective and possessor order, prepositions
 *            or postpositions where it has no case for the job, its own way
 *            of saying "not" and of asking a yes-no question, its future,
 *            perfect and progressive where it has grown them, its incorporated
 *            verbs where it is polysynthetic, and the modern words it coined
 *            or borrowed.
 *
 * So a translation is a reading of the model, and stays right as the model
 * changes. A word the language has no meaning for comes through in English
 * in angle brackets and is listed, which is also a list of what the
 * lexicon lacks.
 *
 * Deliberately a small grammar of English: simple and compound sentences,
 * statements, yes-no and wh-questions, commands, negation, the tenses with
 * their auxiliaries, copulas, possessives, numerals, coordination; and
 * since 31 Oct 2026 relative clauses ("the man who stole the horse"), what
 * is said or thought ("he said that the king died"), the passive (said as
 * the active), months, dates and numbers of several words.
 */

import { conceptList } from '../lexicon/swadesh.js';
import { MODERN } from '../lexicon/modern.js';
import { wordToIpa } from '../features.js';
import { repairHiatus } from '../phonology/phonotactics.js';
import { spellEntry } from '../phonology/romanise.js';
import { inflect } from './sentence.js';
import { classifierOf, classifierWord } from '../morphology/classifiers.js';
import { describePronouns } from '../morphology/pronouns.js';
import { describeArticles } from '../morphology/articles.js';
import { commandCell, prohibitiveForm, irrealisCell, cellLabel, describeMoods } from '../morphology/moods.js';
import { isMoodCell } from '../morphology/paradigm.js';
import { chooseTerm, describeEvidentials } from '../morphology/evidentials.js';
import { orderOf } from '../syntax/parameters.js';
import { reduce } from '../morphology/grammaticalisation.js';
import { subjectAgreement } from '../morphology/type-measure.js';
import { readGloss } from '../lexicon/relabel.js';
import { DERIVATIONS } from '../lexicon/derivation.js';
import { SENSES, REWRITES, MORE_SYNONYMS, SUFFIXES, VERB_SENSES, NOUN_SENSES, ADJ_SENSES } from './english.js';
import { ENGLISH_MONTHS, monthNames } from '../lexicon/calendar.js';
import { derive } from '../rng.js';
import { describePredication } from '../syntax/predication.js';
import { dict } from '../own.js';

/**
 * How the speaker knows (morphology/evidentials.js), read off the English:
 * "they say", "I hear", "I was told", "it is said", "reportedly" for hearsay;
 * "it seems", "apparently", "evidently" for inference.
 */
const EVIDENCE_FRAMES = [
    [/^(they|people) say,? (that )?/i, 'reported'], [/^i hear(d)?,? (that )?/i, 'reported'], [/^i (was|am|'m) told,? (that )?/i, 'reported'],
    [/^it is said,? (that )?/i, 'reported'], [/^rumou?r has it,? (that )?/i, 'reported'],
    [/^it (seems|seemed|looks|looked),? (like |as if |that )?/i, 'inferred'],
];
const EVIDENCE_WORDS = dict({ reportedly: 'reported', allegedly: 'reported', supposedly: 'reported', apparently: 'inferred', evidently: 'inferred', seemingly: 'inferred' });

// ---------------------------------------------------------------------------
// English: the lexicon
// ---------------------------------------------------------------------------

/** Glosses with a parenthesis: which reading plain English means by default. */
const DEFAULT_SENSE = dict({
    man: 'man (human)', you: 'you (sg)', lie: 'lie (down)', right: 'right (side)', left: 'left (side)',
    spring: 'spring (season)', rope: 'rope', heavy: 'heavy', light: 'light',
});
const IRREGULAR_VERBS = dict({
    was: ['be', 'PST'], were: ['be', 'PST'], been: ['be', 'PRF'], am: ['be', 'PRS'], is: ['be', 'PRS'], are: ['be', 'PRS'], being: ['be', 'PROG'],
    // (the -ie verbs, whose -ing is -ying: "lying on the coast", "dying")
    lying: ['lie', 'PROG'], dying: ['die', 'PROG'],
    had: ['have', 'PST'], has: ['have', 'PRS'], did: ['do', 'PST'], does: ['do', 'PRS'], done: ['do', 'PRF'],
    went: ['go', 'PST'], gone: ['go', 'PRF'], came: ['come', 'PST'], saw: ['see', 'PST'], seen: ['see', 'PRF'],
    gave: ['give', 'PST'], given: ['give', 'PRF'], took: ['take', 'PST'], taken: ['take', 'PRF'], made: ['make', 'PST'],
    said: ['say', 'PST'], knew: ['know', 'PST'], known: ['know', 'PRF'], thought: ['think', 'PST'], told: ['tell', 'PST'],
    found: ['find', 'PST'], bore: ['carry', 'PST'], borne: ['carry', 'PRF'], ate: ['eat', 'PST'], eaten: ['eat', 'PRF'], drank: ['drink', 'PST'], drunk: ['drink', 'PRF'],
    slept: ['sleep', 'PST'], fell: ['fall', 'PST'], fallen: ['fall', 'PRF'], flew: ['fly', 'PST'], flown: ['fly', 'PRF'],
    swam: ['swim', 'PST'], sang: ['sing', 'PST'], sung: ['sing', 'PRF'], ran: ['run', 'PST'], sat: ['sit', 'PST'],
    stood: ['stand', 'PST'], lay: ['lie', 'PST'], brought: ['bring', 'PST'], bought: ['buy', 'PST'], fought: ['fight', 'PST'],
    taught: ['teach', 'PST'], sought: ['seek', 'PST'], sold: ['sell', 'PST'], sent: ['send', 'PST'], built: ['build', 'PST'],
    held: ['hold', 'PST'], kept: ['keep', 'PST'], left: ['leave', 'PST'], lost: ['lose', 'PST'], met: ['meet', 'PST'],
    paid: ['pay', 'PST'], wrote: ['write', 'PST'], written: ['write', 'PRF'], spoke: ['speak', 'PST'], spoken: ['speak', 'PRF'],
    broke: ['break', 'PST'], broken: ['break', 'PRF'], chose: ['choose', 'PST'], chosen: ['choose', 'PRF'],
    forgot: ['forget', 'PST'], forgotten: ['forget', 'PRF'], froze: ['freeze', 'PST'], stole: ['steal', 'PST'],
    woke: ['wake', 'PST'], bit: ['bite', 'PST'], hid: ['hide', 'PST'], rose: ['rise', 'PST'], risen: ['rise', 'PRF'],
    grew: ['grow', 'PST'], grown: ['grow', 'PRF'], threw: ['throw', 'PST'], thrown: ['throw', 'PRF'], blew: ['blow', 'PST'],
    began: ['begin', 'PST'], begun: ['begin', 'PRF'], won: ['win', 'PST'], felt: ['feel', 'PST'], led: ['lead', 'PST'],
    heard: ['hear', 'PST'], became: ['become', 'PST'], dug: ['dig', 'PST'], spat: ['spit', 'PST'], struck: ['hit', 'PST'],
    understood: ['understand', 'PST'], killed: ['kill', 'PST'], caught: ['catch', 'PST'], read: ['read', 'PRS'],
    cut: ['cut', 'PRS'], hit: ['hit', 'PRS'], put: ['put', 'PRS'], split: ['split', 'PRS'], wept: ['weep', 'PST'],
    taught_: ['teach', 'PST'], swelled: ['swell', 'PST'], dreamt: ['dream', 'PST'], learnt: ['learn', 'PST'], burnt: ['burn', 'PST'],
    // and the rest of English's strong and irregular verbs a text meets (31 Oct 2026)
    spent: ['spend', 'PST'], meant: ['mean', 'PST'], drew: ['draw', 'PST'], drawn: ['draw', 'PRF'], drove: ['drive (animals)', 'PST'], driven: ['drive (animals)', 'PRF'],
    fed: ['feed', 'PST'], stuck: ['stick', 'PST'], got: ['get', 'PST'], gotten: ['get', 'PRF'], stolen: ['steal', 'PRF'], laid: ['put', 'PST'], shown: ['show', 'PRF'],
    shot: ['shoot', 'PST'], lit: ['kindle', 'PST'], hung: ['hang', 'PST'], bent: ['bend', 'PST'], shook: ['shake', 'PST'], shaken: ['shake', 'PRF'],
    swore: ['swear', 'PST'], sworn: ['swear', 'PRF'], wore: ['wear', 'PST'], worn: ['wear', 'PRF'], tore: ['tear (rip)', 'PST'], torn: ['tear (rip)', 'PRF'],
    beaten: ['defeat', 'PRF'], bound: ['tie', 'PST'], sank: ['sink', 'PST'], sunk: ['sink', 'PRF'], dealt: ['deal (v)', 'PST'], fled: ['flee', 'PST'],
    slid: ['slide', 'PST'], spun: ['spin (thread)', 'PST'], leapt: ['jump', 'PST'], lent: ['lend', 'PST'], bled: ['bleed', 'PST'], bred: ['breed', 'PST'],
    rode: ['ride', 'PST'], ridden: ['ride', 'PRF'], rang: ['ring', 'PST'], shone: ['shine', 'PST'], forgave: ['forgive', 'PST'], forgiven: ['forgive', 'PRF'],
    forbade: ['forbid', 'PST'], forbidden: ['forbid', 'PRF'], arose: ['rise', 'PST'], arisen: ['rise', 'PRF'], fit: ['fit', 'PRS'], hurt: ['hurt', 'PRS'],
    shut: ['close', 'PRS'], spread: ['spread', 'PRS'], set: ['set', 'PRS'], let: ['let', 'PRS'], cost: ['cost', 'PRS'], quit: ['stop', 'PRS'],
    overcame: ['defeat', 'PST'], withdrew: ['retreat', 'PST'], undertook: ['begin', 'PST'], mistook: ['mistake', 'PST'],
    sprang: ['jump', 'PST'], strode: ['walk', 'PST'], crept: ['crawl', 'PST'], knelt: ['kneel', 'PST'],
    // "I was born": a verb of its own, not a passive
    born: ['be born', 'PST'],
    // "how long did the war last?": go on
    last: ['continue', 'PRS'], lasts: ['continue', 'PRS'], lasted: ['continue', 'PST'],
    awoke: ['wake', 'PST'], swept: ['sweep', 'PST'], swung: ['swing', 'PST'],
    sped: ['hurry', 'PST'], dove: ['dive', 'PST'], weaved: ['weave', 'PST'], wove: ['weave', 'PST'], woven: ['weave', 'PRF'], sewn: ['sew', 'PRF'],
});
const IRREGULAR_PLURALS = dict({
    men: 'man', women: 'woman', children: 'child', feet: 'foot', teeth: 'tooth', mice: 'mouse', geese: 'goose',
    lice: 'louse', wives: 'wife', knives: 'knife', leaves: 'leaf', wolves: 'wolf', lives: 'life', halves: 'half',
    oxen: 'cow', thieves: 'thief', shelves: 'shelf', hooves: 'hoof',
});
const SAME_PLURAL = new Set(['sheep', 'deer', 'fish', 'people']);
/** English said back (text/readback.js): a verb's past ("went", "walked") and a noun's plural ("men", "birds"). */
export function englishPast(v) {
    const irr = Object.entries(IRREGULAR_VERBS).find(([form, [lemma, tense]]) => lemma === v && tense === 'PST' && !form.endsWith('_'));
    if (irr) return irr[0];
    // ("let", "put", "cut": the same in the past)
    if (SAME_PAST.has(v)) return v;
    return /e$/.test(v) ? `${v}d` : /[^aeiou]y$/.test(v) ? `${v.slice(0, -1)}ied` : `${v}ed`;
}
export function englishPlural(n) {
    const irr = Object.entries(IRREGULAR_PLURALS).find(([, sg]) => sg === n);
    if (irr) return irr[0];
    if (SAME_PLURAL.has(n)) return n;
    return /(s|x|z|ch|sh)$/.test(n) ? `${n}es` : /[^aeiou]y$/.test(n) ? `${n.slice(0, -1)}ies` : `${n}s`;
}
/** The ordinals: the lexicon's first three, and from the fourth the number itself, as many languages say them (Chinese di-si, Swahili wa nne "of four"). */
const ORDINALS = dict({ first: 'first', second: 'second (ordinal)', third: 'third', fourth: 'four', fifth: 'five', sixth: 'six', seventh: 'seven', eighth: 'eight', ninth: 'nine', tenth: 'ten' });
/** The English verbs whose second thing is what the first became or is called ("made them champions", "was judged a success"). */
/** Verbs nothing is done to ("remained", "died", "travelled"): a bare past of one after a clause done to its subject is still the subject's own. */
const UNDONE = new Set(['remain', 'exist', 'survive', 'appear', 'happen', 'live', 'die', 'stay', 'rise', 'fall', 'compete', 'qualify', 'retire', 'travel', 'arrive', 'return', 'succeed', 'fail', 'agree', 'belong', 'continue', 'finish', 'end', 'grow', 'last (v)']);
/** Verbs whose past is their bare form ("beat", "put"): after a singular subject, with no "-s", English means the past. */
const SAME_PAST = new Set(['beat', 'put', 'set', 'cut', 'hit', 'let', 'cast', 'spread', 'shed', 'hurt', 'cost', 'quit', 'bid', 'burst', 'split', 'shut', 'upset', 'broadcast', 'forecast']);
const MAKES_INTO = /^(?:make|makes|made|making|call|calls|called|calling|name|names|named|naming|elect|elects|elected|crown|crowned|consider|considers|considered|judge|judged|deem|deemed|declare|declared|appoint|appointed|rank|ranks|ranked|ranking|placing)$/;
/** The verbs that take two objects, a receiver and a thing ("gave the child water") or a thing and what it is made ("named him king"). */
// (not "write" or "read": "the table lists the leading nations" is one thing listed, as most of the wiki's are)
const TWO_OBJECTS = new Set(['give', 'send', 'show', 'tell', 'offer', 'bring', 'teach', 'lend', 'pay', 'sell', 'buy', 'promise', 'owe', 'ask', 'wish', 'make', 'call',
    'name', 'choose', 'leave', 'find', 'get', 'build', 'feed', 'serve', 'win', 'cost', 'judge (v)', 'consider',
    'crown', 'save', 'keep', 'hand', 'grant', 'deny', 'refuse', 'forgive', 'allow', 'elect', 'say', 'think', 'want', 'see', 'hear', 'let', 'help']);
/** "The poor", "the rich", "the dead": people of that kind. */
const PEOPLE_ADJS = new Set(['poor', 'rich', 'old', 'young', 'sick', 'dead', 'living', 'wise', 'brave', 'strong', 'weak', 'blind', 'deaf', 'hungry', 'innocent', 'guilty', 'free', 'faithful', 'wicked']);
const PRONOUNS = dict({
    i: ['I', '1SG', 'subj'], me: ['I', '1SG', 'obj'], my: ['I', '1SG', 'poss'], mine: ['I', '1SG', 'poss'],
    you: ['you (sg)', '2SG', 'any'], your: ['you (sg)', '2SG', 'poss'], yours: ['you (sg)', '2SG', 'poss'],
    he: ['he', '3SG', 'subj'], him: ['he', '3SG', 'obj'], his: ['he', '3SG', 'poss'],
    she: ['she', '3SG', 'subj'], her: ['she', '3SG', 'objposs'], hers: ['she', '3SG', 'poss'],
    it: ['it', '3SG', 'any'], its: ['it', '3SG', 'poss'],
    we: ['we', '1PL', 'subj'], us: ['we', '1PL', 'obj'], our: ['we', '1PL', 'poss'], ours: ['we', '1PL', 'poss'],
    they: ['they', '3PL', 'subj'], them: ['they', '3PL', 'obj'], their: ['they', '3PL', 'poss'], theirs: ['they', '3PL', 'poss'],
    yall: ['you (pl)', '2PL', 'any'],
    // "himself", "together" (english.js SENSES): the reflexive and the reciprocal
    self: ['self', '3SG', 'any'], 'each other': ['each other', '3PL', 'any'],
});
/** English prepositions: the case that does the job, else the language's adposition for it. */
const PREPS = dict({
    to: { cases: ['DAT', 'ALL', 'LOC'], adp: 'towards', motionCases: ['ALL', 'DAT', 'LOC'] },
    towards: { cases: ['ALL', 'DAT'], adp: 'towards' },
    into: { cases: ['ILL', 'ALL', 'LOC'], adp: 'in' },
    in: { cases: ['INE', 'LOC', 'ESS', 'ILL'], adp: 'in' },
    inside: { cases: ['INE', 'LOC'], adp: 'inside' },
    at: { cases: ['ADE', 'LOC'], adp: 'at' },
    on: { cases: ['SUP', 'ADE', 'LOC'], adp: 'at' },
    from: { cases: ['ABL', 'ELA'], adp: 'from' },
    out: { cases: ['ELA', 'ABL'], adp: 'from' },
    with: { cases: ['COM', 'INS'], adp: 'with' },
    by: { cases: ['INS'], adp: 'with' },
    of: { cases: ['GEN'], adp: null },
    for: { cases: ['DAT'], adp: 'for' },
    about: { cases: [], adp: 'about' },
    through: { cases: [], adp: 'through' },
    above: { cases: [], adp: 'above' }, over: { cases: [], adp: 'above' },
    below: { cases: [], adp: 'below' }, under: { cases: [], adp: 'below' },
    between: { cases: [], adp: 'between' }, around: { cases: [], adp: 'around' }, across: { cases: [], adp: 'through' },
    behind: { cases: [], adp: 'behind' }, before: { cases: [], adp: 'before' }, after: { cases: [], adp: 'behind' },
    outside: { cases: [], adp: 'outside' }, near: { cases: ['LOC'], adp: 'near' },
    // after a verb with nothing to govern, a particle the verb's own meaning carries ("sit down", "go away")
    up: { cases: [], adp: 'above' }, down: { cases: [], adp: 'below' }, off: { cases: ['ABL', 'ELA'], adp: 'from' },
    // the wider vocabulary's adpositions (lexicon/wider.js): a case where the language has one for it (the abessive, Finnish -tta; the
    // semblative "like"), else the word
    without: { cases: ['ABE', 'CAR'], adp: 'without' }, like: { cases: ['SEMB', 'EQU'], adp: 'like (as)' }, as: { cases: ['ESS', 'SEMB'], adp: 'like (as)' },
    // the standard of a comparison: the ablative where there is one, as Turkish -den and Japanese yori say "bigger from", else the word "than"
    than: { cases: ['ABL', 'ELA'], adp: 'than' },
    except: { cases: [], adp: 'except' }, despite: { cases: [], adp: 'despite' }, 'instead of': { cases: [], adp: 'instead of' },
    until: { cases: ['TERM'], adp: 'until' },
});
const MOTION = new Set(['go', 'come', 'walk', 'run', 'fly', 'swim', 'travel', 'return', 'send', 'bring', 'carry', 'flee', 'climb', 'arrive', 'enter', 'move', 'throw', 'fall', 'lead', 'follow']);
const SPEECH_TO = new Set(['give', 'say', 'tell', 'speak', 'talk', 'show', 'send', 'pay', 'sell', 'teach', 'call', 'answer', 'bring', 'write', 'sing']);
const TIME_WORDS = new Set(['last year', 'next year', 'thus', 'later', 'recently', 'sometimes', 'seldom', 'forever', 'ahead', 'upstream', 'downstream', 'today', 'tomorrow', 'yesterday', 'now', 'always', 'never', 'often', 'soon', 'again', 'already', 'still', 'here', 'there', 'then', 'also', 'only', 'very', 'perhaps']);
/** Nouns of time, and the words that make them say when ("every day", "one night", "this year"). */
const TIME_NOUNS = new Set(['day', 'night', 'morning', 'evening', 'year', 'week', 'month', 'time', 'summer', 'winter', 'spring (season)', 'autumn', 'hour', 'age', 'minute', 'second (time)', 'moment']);
/** Verbs of being somewhere that "there" opens before what is there ("there lived an old shepherd"). */
const THERE_VERBS = new Set(['lived', 'stood', 'lay', 'sat', 'hung', 'remained', 'existed', 'dwelt', 'came', 'arose', 'appeared', 'lives', 'stands', 'lies', 'sits', 'remains', 'exists']);
const TIME_LEAD = new Set(['one', 'every', 'each', 'this', 'that', 'some', 'all', 'many', 'last', 'next']);
/** Verbs that take a second, bare verb after their object ("let him go", "make them work"). */
const CAUSE_VERBS = new Set(['allow', 'let', 'make', 'see', 'hear', 'help', 'feel', 'watch']);
const CONJ = new Set(['and', 'but', 'or', 'because', 'if', 'when', 'then', 'although', 'unless', 'before', 'after', 'until', 'while']);
// (the links that make a clause part of another, not one said beside it)
const SUBORDINATE = new Set(['because', 'if', 'when', 'although', 'unless', 'before', 'after', 'until', 'while']);
/** A linking word said with another meaning where the language has no word of its own for it: "after" is "behind" (Latin post), "while" is "when". */
const LINK_WORDS = dict({ after: 'behind', while: 'when' });
/** Verbs that say what something is or becomes, with a quality or a noun after them, not an object. */
const COPULAR = new Set(['be', 'become', 'seem', 'remain', 'stay']);
const WH = dict({ who: 'who', whom: 'who', what: 'what', where: 'where', when: 'when', how: 'how', why: 'why', which: 'which' });
const NUMBERS = dict({ one: 'one', two: 'two', three: 'three', four: 'four', five: 'five', six: 'six', seven: 'seven', eight: 'eight', nine: 'nine', ten: 'ten',
    twenty: 'twenty', thirty: 'thirty', forty: 'forty', fifty: 'fifty', sixty: 'sixty', seventy: 'seventy', eighty: 'eighty', ninety: 'ninety', hundred: 'hundred', thousand: 'thousand', million: 'million', billion: 'billion', trillion: 'trillion' });
const UNIT_WORDS = ['', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine'];
const TEN_WORDS = ['', 'ten', 'twenty', 'thirty', 'forty', 'fifty', 'sixty', 'seventy', 'eighty', 'ninety'];
const TEENS = dict({ eleven: 1, twelve: 2, thirteen: 3, fourteen: 4, fifteen: 5, sixteen: 6, seventeen: 7, eighteen: 8, nineteen: 9 });
/**
 * A number English writes, as a word, a compound or a figure ("eleven",
 * "twenty-one", "1765") -> the meanings the language says it with, the
 * largest part first, as the calendar says them (lexicon/calendar.js
 * numberWords: eleven is "ten one", as Chinese shí-yī and Swahili kumi na
 * moja build theirs); null where it is no number.
 */
function numberGlosses(w) {
    if (NUMBERS[w]) return [NUMBERS[w]];
    if (TEENS[w]) return ['ten', UNIT_WORDS[TEENS[w]]];
    const m = /^([a-z]+ty)-([a-z]+)$/.exec(w);
    if (m && TEN_WORDS.includes(m[1]) && UNIT_WORDS.includes(m[2])) return [m[1], m[2]];
    // (to the trillions: "7,491,042 square kilometres", seven million four hundred ninety one thousand forty two)
    if (!/^\d+$/.test(w) || +w === 0 || +w >= 1e15) return null;
    const below = (n) => [...(n >= 100 ? [...(n >= 200 ? [UNIT_WORDS[Math.floor(n / 100)]] : []), 'hundred'] : []), TEN_WORDS[Math.floor((n % 100) / 10)], UNIT_WORDS[n % 10]].filter(Boolean);
    const n = +w, tn = Math.floor(n / 1e12), bn = Math.floor((n % 1e12) / 1e9), mn = Math.floor((n % 1e9) / 1e6), th = Math.floor((n % 1e6) / 1000);
    return [...(tn ? [...below(tn), 'trillion'] : []), ...(bn ? [...below(bn), 'billion'] : []), ...(mn ? [...below(mn), 'million'] : []), ...(th ? [...(th > 1 || n >= 1e6 ? below(th) : []), 'thousand'] : []), ...below(n % 1000)];
}
const QUANT = dict({ any: 'some', all: 'all', every: 'every', each: 'every', some: 'some', many: 'many', few: 'few', much: 'much', more: 'more', most: 'most', less: 'less', both: 'both', no: 'none', none: 'none', enough: 'enough', half: 'half', several: 'some', various: 'many', numerous: 'many', additional: 'more', multiple: 'many', extra: 'more' });
/** Words people are called by, so a noun phrase of one between commas after a command is the one spoken to. */
const ADDRESSED = new Set(['child', 'son', 'daughter', 'mother', 'father', 'brother', 'sister', 'friend', 'people', 'man', 'woman', 'boy', 'girl', 'wife', 'husband', 'king', 'queen', 'lord', 'love', 'stranger', 'soldier', 'sailor', 'old man']);
const INTERJ = dict({ hello: 'hello', hi: 'hello', thanks: 'thanks', thank: 'thanks', 'thank you': 'thanks', please: 'please', goodbye: 'goodbye', bye: 'goodbye', yes: 'yes', no: 'no' });

let LEX = null;
/** English word -> the concepts it can name, by part of speech. */
function lexicon() {
    if (LEX) return LEX;
    LEX = new Map();
    const add = (word, gloss, pos) => {
        if (!LEX.has(word)) LEX.set(word, []);
        if (!LEX.get(word).some((c) => c.gloss === gloss && c.pos === pos)) LEX.get(word).push({ gloss, pos });
    };
    const all = conceptList(5000);
    // the plain word and the default sense first, so "man" is "man (human)"
    for (const c of all) {
        const base = c.gloss.replace(/\s*\(.*\)$/, '').toLowerCase();
        if (base === c.gloss.toLowerCase() || DEFAULT_SENSE[base] === c.gloss) add(base, c.gloss, c.pos);
    }
    for (const c of all) {
        const base = c.gloss.replace(/\s*\(.*\)$/, '').toLowerCase();
        // one sense for each part of speech: "sail" the noun and "sail (v)" the verb both (30 Oct 2026: "sailed" went untranslated)
        if (!(LEX.get(base) || []).some((x) => x.pos === c.pos)) add(base, c.gloss, c.pos);
    }
    // and by the plain word, as the concepts are: "goal" is "goal (sport)", where no other noun has it
    for (const m of MODERN) { add(m.gloss, m.gloss, 'n'); const base = m.gloss.replace(/\s*\(.*\)$/, ''); if (!(LEX.get(base) || []).some((x) => x.pos === 'n')) add(base, m.gloss, 'n'); }
    return LEX;
}
/** Words of more than one English word, read as one (multi-word modern things, "thank you"). */
const PHRASES = () => [...MODERN.map((m) => m.gloss.replace(/\s*\(.*\)$/, '')).filter((g) => /\s/.test(g)), 'thank you', 'out of', 'each other', 'instead of'];

/**
 * English words with no concept of their own, read as the nearest one: the
 * lexicon is built from meanings, and English has several words for many.
 */
const SYNONYMS = dict({
    little: 'small', tiny: 'small', large: 'big', huge: 'big', great: 'big', kid: 'child', kids: 'child', mum: 'mother', mom: 'mother',
    mommy: 'mother', dad: 'father', daddy: 'father', lady: 'woman', ladies: 'woman', guy: 'man', ocean: 'sea', woods: 'forest',
    rock: 'stone', rocks: 'stone', wealthy: 'rich', quick: 'fast', rapid: 'fast', glad: 'happy', joyful: 'happy', unhappy: 'sad',
    stupid: 'foolish', clever: 'wise', smart: 'wise', pretty: 'beautiful', lovely: 'beautiful', handsome: 'beautiful', terrible: 'bad',
    awful: 'bad', nice: 'good', fine: 'good', chat: 'talk', reply: 'answer', shout: 'shout', yell: 'shout',
    start: 'begin', look: 'see',
    watch: 'see', listen: 'hear', grab: 'take', toss: 'throw',
    sprint: 'run', stroll: 'walk', journey: 'travel', voyage: 'travel', wed: 'marry', infant: 'baby',
    nation: 'country', kingdom: 'country', realm: 'country', capital: 'city',
    boulder: 'stone', seat: 'chair', couch: 'chair', supper: 'meal', dinner: 'meal', breakfast: 'meal',
    lunch: 'meal', cash: 'money', ruler: 'king', emperor: 'king', empress: 'queen', princess: 'daughter',
    prince: 'son', fighter: 'warrior', battle: 'war',
    // a goal is made or put in most languages (Spanish meter un gol, French marquer "mark", Chinese 进球 "enter ball")
    score: 'make',
});
/** The synonyms above first, then the longer list (english.js). */
const synonymOf = (w) => SYNONYMS[w] ?? MORE_SYNONYMS[w] ?? null;
/** A synonym may name a sense ("class": "kind (type)"), not only a plain word. */
let BY_GLOSS = null;
const ofGloss = (g) => {
    if (!BY_GLOSS) { BY_GLOSS = new Map(); for (const c of conceptList(5000)) if (!BY_GLOSS.has(c.gloss)) BY_GLOSS.set(c.gloss, [{ gloss: c.gloss, pos: c.pos }]); }
    return BY_GLOSS.get(g) ?? null;
};
const viaSynonym = (w) => { const syn = synonymOf(w); return syn ? lexicon().get(syn) || ofGloss(syn) : null; };
/**
 * The British spelling of an American one, as the lexicon's glosses are
 * British (colour, centre, honour, defence, realise): "color" is "colour".
 */
function britishOf(w) {
    const tries = [];
    if (/[^aeiou]or(s|ed|ing)?$/.test(w)) tries.push(w.replace(/or(s|ed|ing)?$/, 'our$1'));
    if (/[^aeiou]er(s)?$/.test(w)) tries.push(w.replace(/er(s)?$/, 're$1'));
    if (/iz(e|es|ed|ing|ation)$/.test(w)) tries.push(w.replace(/iz(e|es|ed|ing|ation)$/, 'is$1'));
    if (/ense$/.test(w)) tries.push(w.replace(/ense$/, 'ence'));
    if (/^gray/.test(w)) tries.push(w.replace(/^gray/, 'grey'));
    if (/og$/.test(w)) tries.push(`${w}ue`);
    // "favorite", "behavior": one "or" inside the word
    for (let k = w.indexOf('or'); k > 0; k = w.indexOf('or', k + 1)) if (!/[aeiou]/.test(w[k - 1])) tries.push(`${w.slice(0, k)}our${w.slice(k + 2)}`);
    return tries.find((t) => lexicon().has(t) || synonymOf(t)) ?? null;
}
let NO_DERIVE = false;
const candidates = (w) => lexicon().get(w) || viaSynonym(w) || (NO_DERIVE ? null : derivedCandidates(w))
    || (britishOf(w) ? candidates(britishOf(w)) : null) || (NO_DERIVE ? null : againVerb(w)) || [];
/** "redevelop", "rebuild", "re-amend": a verb done again, read as the verb (only a verb, and only where the word is no word of its own). */
function againVerb(w) {
    const m = /^re-?([a-z]{4,})$/.exec(w);
    if (!m) return null;
    const vs = candidates(m[1]).filter((c) => c.pos === 'v');
    return vs.length ? vs : null;
}
// (a word the lexicon has in one part of speech may have a synonym in another: "host" the crowd, "host" the verb "receive")
const ofPos = (w, pos) => candidates(w).find((c) => c.pos === pos) || (lexicon().has(w) ? (viaSynonym(w) || []).find((c) => c.pos === pos) : null)
    // ("awarded": given, where "award" is a gift as a noun)
    || (pos === 'v' && VERB_SENSES[w] ? (lexicon().get(VERB_SENSES[w]) || []).find((c) => c.pos === 'v') : null)
    // ("a 3–2 win": a victory, where "win" is only a verb)
    || (pos === 'n' && NOUN_SENSES[w] ? (lexicon().get(NOUN_SENSES[w]) || []).find((c) => c.pos === 'n') : null) || null;

/**
 * A derived meaning read off an English suffix, by the gloss the language's
 * own derivation gives it ("leader": "one who leads"), with what it is made
 * of, so a language that never made the word can coin it (coinDerived).
 */
const DERIVED = new Map();
const DERIVATION_OF = new Map(DERIVATIONS.map((d) => [d.key, d]));
function derivedCandidates(w) {
    if (w.length < 5) return null;
    for (const rule of SUFFIXES) {
        if (!rule.re.test(w)) continue;
        const stem = w.replace(rule.re, '');
        if (stem.length < (rule.minStem ?? 2)) continue;
        // ("ran faster", "came closer": a quality's comparative, not one who fasts or closes)
        if (rule.affix === 'AGENT' && /er$/.test(w) && degreeOf(w)) continue;
        for (const base of rule.bases(stem)) {
            const c = (lexicon().get(base) || viaSynonym(base) || []).find((x) => x.pos === rule.from);
            if (!c) continue;
            const gloss = DERIVATION_OF.get(rule.affix).gloss(c.gloss, c.pos);
            if (!DERIVED.has(gloss)) DERIVED.set(gloss, { base: c.gloss, affix: rule.affix, pos: rule.to });
            return [{ gloss, pos: rule.to }];
        }
    }
    return null;
}

/**
 * A noun used as a verb, as English uses "work" and "rain" ("they work in
 * the fields", "it rains"): its tense from the ending, the word made by
 * coinDerived. Only where a verb must stand, never to read a sentence.
 */
function convertedVerb(w) {
    for (const [t, tense] of [[w, 'PRS'], [w.replace(/s$/, ''), 'PRS'], [w.replace(/ed$/, ''), 'PST'], [w.replace(/d$/, ''), 'PST'], [w.replace(/(.)\1ed$/, '$1'), 'PST'], [w.replace(/ing$/, ''), 'PROG'], [w.replace(/ing$/, 'e'), 'PROG'], [w.replace(/(.)\1ing$/, '$1'), 'PROG']]) {
        if (t.length < 3) continue;
        const n = ofPos(t, 'n');
        if (!n) continue;
        const gloss = `${n.gloss.replace(/\s*\(.*\)$/, '')} (v)`;
        if (!DERIVED.has(gloss)) DERIVED.set(gloss, { base: n.gloss, affix: 'CONV', pos: 'v' });
        return { gloss, tense };
    }
    return null;
}
/** The -ing of a noun English uses as a verb ("is raining", "has been working"), and no thing or quality itself ("it was evening"). */
const convertedIng = (w) => /.{3}ing$/.test(w) && !nounOf(w) && !adjOf(w) && !verbOf(w) && !!convertedVerb(w);
/** A verb used as a noun ("a fight", "his love"): the language's abstract noun of it. */
function convertedNoun(w) {
    const v = verbOf(w);
    if (!v || (v.tense !== 'PRS' && v.tense !== 'PROG')) return null;
    const gloss = DERIVATION_OF.get('ABSTRACT').gloss(v.gloss.replace(/\s*\(.*\)$/, ''), 'v');
    if (!DERIVED.has(gloss)) DERIVED.set(gloss, { base: v.gloss, affix: 'ABSTRACT', pos: 'n' });
    return gloss;
}

/** A noun's lemma and number. */
function nounOf(w) {
    if (ofPos(w, 'n')) return { gloss: ofPos(w, 'n').gloss, plural: false };
    if (IRREGULAR_PLURALS[w] && ofPos(IRREGULAR_PLURALS[w], 'n')) return { gloss: ofPos(IRREGULAR_PLURALS[w], 'n').gloss, plural: true };
    const tries = [];
    if (w.endsWith('ies')) tries.push(`${w.slice(0, -3)}y`);
    if (w.endsWith('men')) tries.push(`${w.slice(0, -3)}man`);
    if (w.endsWith('ves')) tries.push(`${w.slice(0, -3)}f`, `${w.slice(0, -3)}fe`);
    if (w.endsWith('es')) tries.push(w.slice(0, -2));
    if (w.endsWith('s')) tries.push(w.slice(0, -1));
    for (const t of tries) if (ofPos(t, 'n')) return { gloss: ofPos(t, 'n').gloss, plural: true };
    return null;
}
/** A verb's lemma and the tense its form says. */
function verbOf(w) {
    // (a time of day or year is never a doing: "morning" is no "mourning", "the morning light" no weeping light)
    if (/ing$/.test(w) && TIME_NOUNS.has(nounOf(w)?.gloss)) return null;
    if (IRREGULAR_VERBS[w]) return { gloss: ofPos(IRREGULAR_VERBS[w][0], 'v')?.gloss ?? IRREGULAR_VERBS[w][0], tense: IRREGULAR_VERBS[w][1] };
    // ("rebuilt", "re-elected": done again, in a past English makes irregular)
    const again = /^re-?([a-z]{4,})$/.exec(w);
    if (again && IRREGULAR_VERBS[again[1]] && !lexicon().has(w)) return verbOf(again[1]);
    // a verb of the lexicon as it stands; a word known only by a synonym or a suffix is tried as an inflected form first ("established": establish, past)
    const own = (lexicon().get(w) || []).find((c) => c.pos === 'v');
    if (own) return { gloss: own.gloss, tense: 'PRS' };
    const whole = ofPos(w, 'v');
    const tries = [];
    if (w.endsWith('ies')) tries.push([`${w.slice(0, -3)}y`, 'PRS']);
    if (w.endsWith('es')) tries.push([w.slice(0, -2), 'PRS']);
    if (w.endsWith('s')) tries.push([w.slice(0, -1), 'PRS']);
    if (w.endsWith('ied')) tries.push([`${w.slice(0, -3)}y`, 'PST']);
    if (w.endsWith('ed')) tries.push([w.slice(0, -2), 'PST'], [w.slice(0, -1), 'PST'], [w.slice(0, -3), 'PST']);
    if (w.endsWith('ing')) tries.push([w.slice(0, -3), 'PROG'], [`${w.slice(0, -3)}e`, 'PROG'], [w.slice(0, -4), 'PROG']);
    // (not a verb whose past is a word of its own: "bed" is no "be" in the past, "seed" no "see")
    for (const [t, tense] of tries) if (ofPos(t, 'v') && !(tense === 'PST' && ['be', 'see', 'go', 'do', 'have'].includes(t))) return { gloss: ofPos(t, 'v').gloss, tense };
    // ("founded", "established", "adding": a form English inflects, said with a synonym's verb, keeps its tense; not "need", "exceed", "sing")
    return whole ? { gloss: whole.gloss, tense: /[^e]ed$/.test(w) ? 'PST' : /.{3}ing$/.test(w) ? 'PROG' : 'PRS' } : null;
}
const adjOf = (w) => ofPos(w, 'adj')?.gloss ?? degreeOf(w)?.gloss ?? null;
/**
 * A comparative or superlative ("bigger", "oldest", "happier"): the
 * adjective and "more" or "most", as most languages say them (French plus
 * grand, Spanish el más grande).
 */
/** English's irregular comparatives and superlatives. */
const IRREGULAR_DEGREE = dict({ better: ['good', 'more'], best: ['good', 'most'], worse: ['bad', 'more'], worst: ['bad', 'most'], further: ['far', 'more'], farther: ['far', 'more'], furthest: ['far', 'most'], farthest: ['far', 'most'], closer: ['near', 'more'], closest: ['near', 'most'], elder: ['old', 'more'], eldest: ['old', 'most'] });
/** The degree a word says ("bigger": more; "best": most), where it is a comparative or superlative and not a word of its own. */
const degreeIn = (w) => (IRREGULAR_DEGREE[w] ? { gloss: ofPos(IRREGULAR_DEGREE[w][0], 'adj')?.gloss ?? IRREGULAR_DEGREE[w][0], degree: IRREGULAR_DEGREE[w][1] } : !ofPos(w, 'adj') && degreeOf(w));
function degreeOf(w) {
    // ("the closest well", "farther": a comparative English makes of another word)
    if (IRREGULAR_DEGREE[w] && ofPos(IRREGULAR_DEGREE[w][0], 'adj')) return { gloss: ofPos(IRREGULAR_DEGREE[w][0], 'adj').gloss, degree: IRREGULAR_DEGREE[w][1] };
    const m = /^(.{2,}?)(er|est)$/.exec(w);
    if (!m || ['never', 'over', 'under', 'after', 'other', 'rather', 'either', 'neither', 'whether', 'ever', 'river', 'water', 'number'].includes(w)) return null;
    const degree = m[2] === 'er' ? 'more' : 'most';
    for (const b of [m[1], `${m[1]}e`, m[1].replace(/(.)\1$/, '$1'), m[1].replace(/i$/, 'y')]) {
        const a = ofPos(b, 'adj');
        if (a) return { gloss: a.gloss, degree };
    }
    return null;
}
/** An adverb of the lexicon ("almost", "abroad", "suddenly"), where the word is nothing else. */
const advOf = (w) => (TIME_WORDS.has(w) ? null : ofPos(w, 'adv') && !nounOf(w) && !verbOf(w) && !adjOf(w) ? ofPos(w, 'adv').gloss : null);
/** An adverb in -ly said with its adjective, as most languages say one ("quickly": "fast"). */
// ("notably", "comparably": the adjective in -able)
const lyAdverb = (w) => (/ly$/.test(w) && w.length > 4 ? [w.slice(0, -2), `${w.slice(0, -3)}y`, `${w.slice(0, -2)}e`, w.slice(0, -4), ...(/bly$/.test(w) ? [`${w.slice(0, -1)}e`] : [])].map(adjOf).find(Boolean) ?? null : null);

/** The senses (english.js), longest first, as one pass over the sentence. */
let SENSE_RE = null;
// (a whole word, not part of one joined by a hyphen: "per-venue" is no "for-venue")
let REWRITE_RES = null;
const rewrites = () => (REWRITE_RES ??= REWRITES.map(([re, to]) => [new RegExp(re, 'g'), to]));
const senseRe = () => (SENSE_RE ??= new RegExp(`(?<![\\w-])(${Object.keys(SENSES).sort((a, b) => b.length - a.length).map((k) => k.replace(/\s+/g, '\\s+')).join('|')})(?![\\w-])`, 'g'));

// ---------------------------------------------------------------------------
// English: the analysis
// ---------------------------------------------------------------------------

/**
 * The months, as the calendar names them (lexicon/calendar.js: the snow
 * moon, the frost moon...), read as one word each. March and May only
 * written with a capital and not first, as they are a verb and a modal
 * otherwise ("March to the city!", "May you live long").
 */
const MONTH_RE = /\b(January|February|March|April|May|June|July|August|September|October|November|December|january|february|april|june|july|august|september|october|november|december)\b/g;
function markMonths(sentence) {
    // ('"May I come in?"', "May you live long": "May" opening the sentence, past a quotation mark, or before a pronoun is the verb)
    return sentence.replace(MONTH_RE, (m, w, off) => (/^(March|May)$/.test(w) && (!sentence.slice(0, off).replace(/["\u201c\u201d'\u2018\u2019(]/g, '').trim() || (w === 'May' && /^\s+(?:I|you|he|she|it|we|they|not)\b/.test(sentence.slice(off + w.length)))) ? m : `month_${ENGLISH_MONTHS.findIndex((x) => x.toLowerCase() === w.toLowerCase()) + 1}`));
}

/**
 * "Amcha is bordered by Inrea to the west, Ocaun to the north, and the
 * Haanian Ocean to the east": each neighbour with its own side, said as a
 * clause of its own ("Inrea borders Amcha to the west, Ocaun borders Amcha
 * to the north..."), as the passive's one agent cannot hold a quarter each.
 * Only where every part ends in its quarter of the sky.
 */
const QUARTER = String.raw`(?:north|south|east|west)(?:-?(?:east|west))?`;
const SIDE_RE = new RegExp(String.raw`^(.+?)\s+(?:(?:to|on|in)\s+the\s+|)(${QUARTER}(?:\s+and\s+${QUARTER})*)$`, 'i');
/** "A to the west, B and C to the north, and D to the south and east": [, who, side] for each part, or null where one has no side. */
function sideParts(rest) {
    // (split after each quarter, at a comma, a semicolon or an "and" that does not join two quarters)
    const parts = rest.split(new RegExp(String.raw`(?<=\b${QUARTER})\s*(?:[,;]\s*(?:and\s+)?|\s+and\s+(?!(?:the\s+)?${QUARTER}\b))`, 'i')).map((x) => x.trim()).filter(Boolean);
    const sides = parts.map((x) => SIDE_RE.exec(x));
    // (each a few words naming who, no clause: not "shares borders with A to the north; also borders B, and has...")
    return parts.length < 2 || sides.some((x) => !x || /\bborders?\b|^with\b/i.test(x[1]) || x[1].split(/\s+/).length > 10) ? null : sides;
}
/** "on the northeast by Raledria, on the northwest by Lake Uterri, the south by the ocean": the same, the side said first. */
function sidesFirst(rest) {
    const lead = String.raw`(?:(?:to|on|in)\s+)?the\s+(${QUARTER}(?:\s+and\s+${QUARTER})*)\s+by\s+`;
    // (split before each side; the lookahead without its capture, or split would keep the quarter as a part)
    const next = String.raw`(?:(?:to|on|in)\s+)?the\s+${QUARTER}(?:\s+and\s+${QUARTER})*\s+by\s+`;
    const parts = rest.split(new RegExp(String.raw`\s*(?:[,;]\s*(?:and\s+)?|\s+and\s+)(?=${next})`, 'i')).map((x) => x.trim()).filter(Boolean);
    const sides = parts.map((x) => { const q = new RegExp(String.raw`^${lead}(.+)$`, 'i').exec(x); return q ? [x, q[2], q[1]] : null; });
    return parts.length < 2 || sides.some((x) => !x) ? null : sides;
}
function bordersEach(sentence) {
    // ("Lycroa, officially the Federal Republic of Lycroa is a country": the commas the wiki left out, so its other name is said beside it)
    sentence = sentence.replace(/^([^,]+?),?\s+(?:officially|formally)\s+(the\s+[^,]+?),?\s+(is|was|are|were)\b/, '$1, officially $2, $3');
    sentence = sentence.replace(/^([^,]+?)\s+or\s+(?:simply\s+)?(the\s+[^,]+?),\s+(is|was|are|were)\b/, '$1, or $2, $3')
        .replace(/^(An? [^,]{3,60}), ((?:\p{Lu}[\p{L}'-]*)(?: \p{Lu}[\p{L}'-]*)*) (is|was|are|were|has|had)\b/u, '$2, $1, $3');
    // ("Curata is a country in Atirha, bordered by Raledria on the north, Fincen to the east...": the country is "it" of each clause)
    const tail = /^(.+?),\s+bordered\s+by\s+(.+?)\s*([.!?])?$/i.exec(sentence.trim());
    if (tail && !/\bbordered\s+by\b/i.test(tail[1])) {
        const each = bordersEach(`It is bordered by ${tail[2]}${tail[3] ?? '.'}`);
        if (!/^It is bordered/.test(each)) return `${tail[1]}; ${each.replace(/^The\b/, 'the')}`;
    }
    // ("it borders Darewa and Lycroa to the east, Emara to the south...": the verb said again for each, "and borders Emara to the south")
    const active = /^(.*?\b(?:borders|border|bordered)\s+)(?!by\b)(.+?)\s*([.!?])?$/i.exec(sentence.trim());
    if (active && !/\b(?:is|are|was|were)\s+bordered\b/i.test(active[1])) {
        const ps = sideParts(active[2]);
        const verb = /(\S+)\s+$/.exec(active[1])[1];
        if (ps) return `${active[1]}${ps.map(([, who, side], k) => `${k ? `${verb} ` : ''}${who} to the ${side}`).join(ps.some(([, who]) => /\sand\s/i.test(who)) ? '; and ' : ', and ')}${active[3] ?? '.'}`;
    }
    const m = /^(.+?)\s+(is|are|was|were)\s+bordered\s+(.+?)\s*([.!?])?$/i.exec(sentence.trim());
    if (!m) return sentence;
    const [, subj, be, after, end] = m;
    // ("bordered on the northeast by Raledria, on the northwest by Lake Uterri": the side first, then who)
    const sides = /^by\s+/i.test(after) ? sideParts(after.replace(/^by\s+/i, '')) : sidesFirst(after);
    if (!sides) return sentence;
    const obj = /^it$/i.test(subj) ? 'it' : /^they$/i.test(subj) ? 'them' : subj.replace(/^The\b/, 'the');
    const verb = /^(was|were)$/i.test(be) ? 'bordered' : 'borders';
    const pairs = sides.some(([, who]) => /\sand\s/i.test(who));
    return `${sides.map(([, who, side], k) => `${k === 0 ? who : who.replace(/^The\b/, 'the')} ${/\sand\s/i.test(who) && verb === 'borders' ? 'border' : verb} ${obj} to the ${side}`).join(pairs ? '; and ' : ', and ')}${end ?? '.'}`;
}
/**
 * "the twelfth-largest country", "the thirty-third", "the fortieth": an ordinal
 * past "tenth" written as its figure's ("12th"), so it is read as one
 * (ORDINALS has the first ten as words).
 */
const ORD_UNITS = dict({ first: 1, second: 2, third: 3, fourth: 4, fifth: 5, sixth: 6, seventh: 7, eighth: 8, ninth: 9 });
const ORD_TEENS = dict({ eleventh: 11, twelfth: 12, thirteenth: 13, fourteenth: 14, fifteenth: 15, sixteenth: 16, seventeenth: 17, eighteenth: 18, nineteenth: 19 });
const TENS = dict({ twenty: 20, thirty: 30, forty: 40, fifty: 50, sixty: 60, seventy: 70, eighty: 80, ninety: 90 });
const ORD_TENS = dict({ twentieth: 20, thirtieth: 30, fortieth: 40, fiftieth: 50, sixtieth: 60, seventieth: 70, eightieth: 80, ninetieth: 90 });
function ordinalWords(sentence) {
    return sentence.replace(/\b(?:(twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety)-(first|second|third|fourth|fifth|sixth|seventh|eighth|ninth)|(eleventh|twelfth|thirteenth|fourteenth|fifteenth|sixteenth|seventeenth|eighteenth|nineteenth)|(twentieth|thirtieth|fortieth|fiftieth|sixtieth|seventieth|eightieth|ninetieth))\b/gi,
        (m, tens, unit, teen, tenth) => `${tens ? TENS[tens.toLowerCase()] + ORD_UNITS[unit.toLowerCase()] : teen ? ORD_TEENS[teen.toLowerCase()] : ORD_TENS[tenth.toLowerCase()]}th`);
}
function tokenise(sentence) {
    // "the 5th", "1st May": the number; "450,000": one figure; "3–1": a score, kept as written (a word of letters till it is read)
    const letters = (n) => String(n).replace(/\d/g, (d) => 'abcdefghij'[d]);
    // ("To reach the temple, follow the river": a purpose put first goes after the clause it is the purpose of, "follow the river to reach
    // the temple"; "First, wash the rice": to begin with)
    sentence = sentence.replace(/^\s*To ([a-z]+)\b([^,]{0,60}), (.+?)([.!?]?)\s*$/, (m, v, rest, main, end) => (verbOf(v) && !nounOf(v) ? `${main} to ${v}${rest}${end}` : m))
        .replace(/^\s*(?:First|Firstly), /, 'In the beginning, ')
        // (and with no comma before a phrase or a person, "First the north wind blew", "First we ate"; "Second, the river rose": then)
        .replace(/^\s*(?:First|Firstly) (?=(?:the|a|an|his|her|their|its|our|my|we|i|you|he|she|they|it)\b)/i, 'In the beginning, ')
        .replace(/^\s*(?:Second|Secondly|Third|Thirdly),? (?=(?:the|a|an|his|her|their|its|our|my|we|i|you|he|she|they|it)\b)/i, 'Then, ');
    // (the wiki's own spaces and dashes: "61&nbsp;million", "3&ndash;1")
    sentence = sentence.replace(/&nbsp;/g, ' ').replace(/&ndash;/g, '–').replace(/&mdash;/g, ', ').replace(/&amp;/g, ' and ')
        // (an address on the web is no English: "https://en.wikipedia.org/..."; a link written [text](address "title") is its text;
        // "wikipedia:developing_country" is the words after the prefix)
        .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1').replace(/\s*\(?https?:\/\/\S+\)?/g, '')
        .replace(/\bwikipedia:(\S+)/gi, (m, w) => w.replace(/_/g, ' '))
        // (a dash standing between words, "Two teams - Iainoa and Astye - were eliminated", is a comma)
        .replace(/\s[-–—]\s/g, ', ')
        // (a measure given again in another unit, in brackets, "7,491,042 square kilometres (4,654,717 sq mi)", said once)
        .replace(/\s*\(\s*(?:(?:around|about|approximately|roughly|nearly|over|c\.|ca\.)\s*)?[−-]?[\d,.]+\s*(?:sq\.?\s*|square\s+)?(?:mi²|mi2|mi|km|km2|km²|miles|kilometres|kilometers|metres|meters|ft|acres|in|inches|°\s*[CF])\s*\)/gi, '')
        // ("The Best Player award (the FLLA Vairan Ball) was given", "Areoix Lie (representing the ACFVL)": an aside in brackets that is a thing
        // or a participle is said between commas, as the same thing said again; any other, "(Ayuma)", "(Group C)", loses only its brackets)
        // ("its three largest metropolitan areas (excluding Albiran) are": one that leaves out or takes in is a phrase on its noun, no aside)
        .replace(/\s*\(((?:excluding|including|except|besides|without)\s[^(),;]{1,70})\)/gi, ' $1')
        .replace(/\s*\(((?:the|a|an|his|her|its|their|[a-z]+ing|[a-z]+ed)\s[^(),;]{1,70})\)/gi, ', $1,').replace(/,\s*(?=[.!?;:,])/g, '')
        // ("The Central Business district (CBD) has": an abbreviation in brackets is the name said again, left out)
        // (two capitals or a figure: "(CBD)", "(SiO2)"; not a name, "(Ayuma)")
        .replace(/\s*\((?=[A-Za-z0-9]*[A-Z0-9][a-z]*[A-Z0-9])[A-Z][A-Za-z0-9]{1,6}\)/g, '')
        // ("By late-1689", "in mid-1720": the time and its year)
        .replace(/\b(late|early|mid)-(\d)/gi, '$1 $2')
        // ("in the mid 14th century", "in mid 1720": in the middle of it)
        .replace(/\b(in|by|until|from|since|during) (?:the )?mid (?=\d|the\b|[a-z]+(?:th|st|nd|rd) century)/g, '$1 the middle of ')
        // ("the soldiers built last winter", "they will leave next week": a time, with a preposition, not "last" the verb or the object;
        // not "the last winter of the war", the final one)
        .replace(/(?<!\b(?:the|this|that|its|his|her|their|our|my|your|a|an) )\b([Ll]ast|[Nn]ext) (week|month|winter|summer|spring|autumn|night|century|decade|season|morning|evening)\b/g,
            (m, w, t) => `${w[0] === w[0].toUpperCase() ? 'In' : 'in'} the ${/^l/i.test(w) ? 'previous' : 'next'} ${t}`)
        // ("The temple was so beautiful that people came": very beautiful, so they came)
        .replace(/\bso ([a-z]+) that (?=(?:the|a|an|he|she|it|they|we|i|you|people|many|nobody|no|everyone|some|his|her|its|their|our|my)\b)/g, (m, a) => (adjOf(a) || ['much', 'many'].includes(a) ? `very ${a}, so ` : m))
        // ("he had lied before": told lies, not lay down)
        .replace(/\blied\b/g, 'told lies')
        // ("Alzuria, and specifically Ealdorii, holds religious significance": the one singled out between commas is the second of a pair)
        .replace(/, and (?:specifically|especially|particularly|notably|above all) ([^,]{1,40}), /g, ' and $1 ')
        // ("was able to maintain its independence": could; "is able to": can)
        .replace(/\b(was|were) (?:not )?able to\b/g, (m) => (/not/.test(m) ? 'could not' : 'could')).replace(/\b(is|are|am) (?:not )?able to\b/g, (m) => (/not/.test(m) ? 'cannot' : 'can'))
        // ("as big as yours", "different from mine", "the horse is hers": a possessive standing for its thing, "your one")
        .replace(/\b(as|than|from|like|is|was|are|were|and|or) (mine|yours|ours|theirs|hers)\b/g, (m, w, p) => `${w} ${{ mine: 'my', yours: 'your', ours: 'our', theirs: 'their', hers: 'her' }[p]} one`)
        // ("The award was, at the time, presented as recognition": the phrase between commas after its auxiliary goes after the verb)
        .replace(/\b(is|are|was|were), ((?:at|in|on|by|for|during|after|before|from)\s[^,]{1,40}), ([a-z]+(?:ed|en))\b/g, '$1 $3 $2');
    sentence = ordinalWords(bordersEach(sentence.replace(/^\s*(?:Note|NB|N\.B\.)\s*:\s*/i, '').replace(/, bounded by\b/g, ', bordered by')))
        // ("an island country in west Quia": the quarter of a place named after it, "western Quia")
        .replace(/\b(north|south|east|west)\s+(?=\p{Lu}\p{Ll})/gu, (m, q) => `${q}ern `);
    // ("from 4 to 26 June 1720", "between 1 and 29 June": each day with its month)
    sentence = markMonths(sentence).replace(/\b(\d{1,2})\s+(to|and)\s+(\d{1,2})\s+(month_\d+)/g, '$1 $4 $2 $3 $4')
        .replace(/\b(\d+)(?:st|nd|rd|th)(?:-|\b)(?!\s*(?:of\s+)?month_)/g, (m, n) => `ordinalz${letters(n)} `).replace(/\b(\d+)(st|nd|rd|th)\b/g, '$1').replace(/(\d),(?=\d{3}\b)/g, '$1§')
        .replace(/\b(\d+)\s*[–-]\s*(\d+)\b/g, (m, a, b) => `scorez${letters(a)}z${letters(b)}`)
        // "2.72 goals", "13.3 million": a decimal, kept as written as a score is
        .replace(/\b(\d+)\.(\d+)\b/g, (m, a, b) => `decimalz${letters(a)}z${letters(b)}`)
        // "the 1730s", "the 50s": the decade, as written
        .replace(/\b(\d{3}0|\d0)s\b/g, (m, a) => `decadez${letters(a)}`);
    let s = ` ${sentence.toLowerCase()} `
        .replace(/\b(it|he|she|that|what|where|who|there|here|how|this)[’']s\b/g, '$1 is')
        // "you all", "all of you", "both of you": the plural "you"
        .replace(/\byou all\b/g, 'yall').replace(/\b(all|both) of you\b/g, 'yall').replace(/\byou two\b(?!\s+[a-z]+s\b)/g, 'yall')
        // "let's go": the hortative, a "we" that takes in the listener
        .replace(/\blet[’']s\b/g, 'let_us').replace(/\blet us\b/g, 'let_us')
        .replace(/\b([a-z]+)-most\b/g, '$1 most')
        // ("Today's Republic of Acrana became independent": the modern one)
        .replace(/\btoday[’']s\b/g, 'the modern')
        // ("the quadrennial international tournament": before its noun a regular one, so the phrase stays whole; said of it, "every four years")
        .replace(/\b(?:quadrennial|biennial)\s+(?!(?:is|was|are|were|and|or|in|of)\b)(?=[a-z])/g, 'regular ')
        .replace(/\bannual\s+(?!(?:is|was|are|were|and|or|in|of)\b)(?=[a-z])/g, 'year ')
        .replace(/([a-z]s)[’'](?=\s+[a-z])/g, (m, w, at, all) => (/(^|\s)['‘][a-z]/.test(all) ? m : `${w} 's`))
        .replace(/[’']s\b/g, ' \'s')
        .replace(/n[’']t\b/g, ' not')
        .replace(/\bcan not\b/g, 'can not')
        .replace(/\bwo not\b/g, 'will not')
        .replace(/[’']ll\b/g, ' will')
        .replace(/[’']re\b/g, ' are')
        .replace(/[’']m\b/g, ' am')
        .replace(/[’']ve\b/g, ' have')
        .replace(/[’']d\b/g, ' would');
    // "he used to live": he did live, the past (not "is used to", a passive)
    s = s.replace(/(\S+) used to ([a-z]+)/g, (m, before, v) => (verbOf(v) && !AUX.has(v) && !['is', 'are', 'was', 'were', 'be', 'been', 'am'].includes(before) ? `${before} did ${v}` : m));
    // whole turns said more plainly ("too old to fight", "holy is your name"; english.js REWRITES)
    for (const [re, to] of rewrites()) s = s.replace(re, to);
    // "too cold", "so early", "such a fine day": very (before the senses make "too" "also" and "so" "thus")
    const quality = (w) => !!(adjOf(w) || advOf(w) || lyAdverb(w) || QUANT[w]);
    s = s.replace(/\b(too|so) ([a-z]+)/g, (m, w, next) => (quality(next) ? `very ${next}` : m)).replace(/\bsuch (an?) /g, '$1 very ');
    // "as soon as": when; "as tall as her brother": tall like her brother (the equative, as most languages say it: Japanese ani to onaji kurai, "like")
    // ("walked as far as the bridge": to it)
    s = s.replace(/\bas soon as\b/g, 'when').replace(/(?<!\b(?:is|are|was|were|be|been|am) )\bas far as\b(?= (?:the|a|an|his|her|its|their|our|my|\p{Lu}))/gu, 'to').replace(/\bas ([a-z]+) as\b/g, (m, a) => (quality(a) ? `${a} like` : m));
    // ("a biodiversity hotspot as well as the unique Virauza Region": and, before "as well" becomes "also")
    s = s.replace(/\bas well as\b/g, 'and');
    // ("resulting in prolonged political instability": causing it, not "the result in the final", a noun)
    // (the verb only: "resulted in", "resulting in", "would result in"; not "the best result in their history")
    s = s.replace(/\bresulted in\b/g, 'caused').replace(/\bresulting in\b/g, 'causing').replace(/\b(would|will|could|can|may|might|to|did|does|do) result in\b/g, '$1 cause');
    // ("the highest figure recorded by any FLLA World Cup to date": until now)
    s = s.replace(/\bto date\b(?! (?:the|a|an|of|from)\b)/g, 'until now');
    // ("albeit being classed as a Flawed Democracy": although)
    s = s.replace(/\balbeit\b/g, 'although');
    // ("through the 1672, 1676, 1680 and 1684 editions": years in a list, each its own, joined)
    s = s.replace(/\b(\d{3,4}), (?=\d{3,4}\b(?!,\d))/g, '$1 and ');
    // ("is the seat of the Ukhdari Arraby Association": where it sits, its centre, no chair; ", bounded by the mountains": bordered)
    s = s.replace(/\bthe seat of\b/g, 'the centre of');
    // (", as it is not possible to devise", ", as it accounts for 9%": "as" before a clause of its own is because)
    s = s.replace(/, as (it|they|he|she|we|this|there) (is|are|was|were|has|have|had|does|did|can|could|will|would|[a-z]+s)\b/g, (m, who, v) => (AUX.has(v) || verbOf(v)?.tense === 'PRS' || (convertedVerb(v) && !verbOf(v)) ? `, because ${who} ${v}` : m));
    // "neither the king nor the queen came": the king and the queen, and the clause said with "not" (analyseEnglish)
    s = s.replace(/\bneither (.+?) nor /g, 'neither_nor $1 and ');
    // "were either newly built or extensively redeveloped": the "or" says the choice, "either" goes
    s = s.replace(/\beither (?=.+?\bor\b)/g, '');
    // ("She has lived here since she was a child", "the town has grown since the war ended": before a clause, after a perfect, the time
    // from which, "from the time when"; else "because")
    if (/\b(?:has|have|had)\s+(?:not\s+|never\s+|always\s+)?(?:been|[a-z]+(?:ed|en|wn|ght|ung|ne))\b/.test(s)) {
        s = s.replace(/\b(?:ever )?since (?=((?:i|you|he|she|it|we|they|(?:the|its|their|his|her|our|my|a|an)(?: [a-z]+){1,3})) ([a-z]+)\b)/g, (m, subj, v) => (AUX.has(v) || (verbOf(v)?.tense === 'PST' && !nounOf(v)) ? 'from the time when ' : m));
    }
    // "since the war", "since 1700", "since its founding": from then, a preposition (before a clause, "since I was a child", it is "because")
    s = s.replace(/\b(?:ever )?since (?=(?:the|its|their|his|her|our|my|your|a|an|this|these|those)\b|\d|month_)/g, 'from ');
    // ("has since been a republic", "have since grown": has been a republic since then, not "because")
    s = s.replace(/\b(has|have|had) since ((?:been|become|[a-z]+ed|grown|risen|fallen|gone)\b[^,.;!?]*?)(?=\s*(?:[,.;!?]|\band\b|\bbut\b|\bthough\b|\balthough\b|$))/g, '$1 $2 since then');
    // ("has generally experienced": usually, between an auxiliary and its verb; before a quality, "generally warm", it stays)
    s = s.replace(/\b(has|have|had|is|are|was|were) generally (?=[a-z]+(?:ed|en)\b)/g, '$1 usually ');
    // ("a total of 58 cautions and 3 dismissals": in a match's counts, yellow and red cards)
    s = s.replace(/\b(\d[\d§]*|decimalz[a-j]+z[a-j]+) cautions\b/g, '$1 yellow cards').replace(/\b(\d[\d§]*) dismissals\b/g, '$1 red cards');
    // ("since then": from that time)
    s = s.replace(/\b(?:ever )?since then\b/g, 'from that time');
    // (and before anything else with no verb of its own before the next comma: "since Halric Ostley in 1748", "since prehistoric times")
    s = s.replace(/\b(?:ever )?since (?=([^,.;:!?]*))/g, (m, rest) => {
        const ws = rest.toLowerCase().match(/[a-z]+/g) || [];
        const finite = ws.some((w) => AUX.has(w) || (!!verbOf(w) && !nounOf(w) && !adjOf(w) && verbOf(w).tense !== 'PROG'));
        return ws.length && !finite ? 'from ' : m;
    });
    // "the first to be hosted by Etirha", "she is the first woman to win the prize": the one that was (or has been) so, a relative clause as the
    // languages say it (after "is", the one that has; else the one that did)
    s = s.replace(/\b(?:(is|are) )?(the (?:first|second|third|fourth|fifth|sixth|seventh|eighth|ninth|tenth|last|next|only)(?: [a-z'-]+){0,6}?) to (be )?([a-z]+)\b/g, (m, cop, np, be, v) => {
        // (not where a verb comes between, "the only one required to produce", whose "to" is that verb's)
        if (np.split(' ').slice(2).some((x) => !!verbOf(x) && !nounOf(x))) return m;
        const lead = cop ? `${cop} ${np}` : np;
        if (be) return `${lead} that ${cop ? 'has been' : 'was'} ${v}`;
        const vv = verbOf(v);
        if (!vv || vv.tense !== 'PRS' || AUX.has(v)) return m;
        return `${lead} that ${cop ? 'has ' : ''}${englishPast(v)}`;
    });
    // "first by goal difference and then by goals scored": then, which says the "and" too (and "and although", "and when": the second word)
    s = s.replace(/\band then\b/g, 'then').replace(/\band (?=(?:although|though|when|if|because|while|after|before|until|unless)\b)/g, '');
    // "the first time the trophy was awarded", "the last time they met": the time when it was
    s = s.replace(/\b(the (?:first|second|third|last|only|next) time) (?=(?:the|a|an|his|her|their|its|our|my|he|she|they|we|i|you|it)\b)/g, '$1 when ');
    // "500 square kilometres": the measure as written ("sq kilometres"), not a town's square
    s = s.replace(/\bsquare (kilomet(?:re|er)s?|miles?|met(?:re|er)s?)\b/g, 'sq $1');
    // "the region known as the Demeeri": the region that is called so (not "he is known as the king", nor between commas, a participle there)
    // (nor after a word that says how it is known, ", commonly known as Amchan,", which is the participle)
    // ("formerly known as Esduna", "and historically known as the Caldiev Islands": a name it had, said as one)
    s = s.replace(/,? (?:and )?(?:formerly|historically|once|originally|previously|initially) known as /g, ', which was known as ');
    const ADV_KNOWN = 'commonly|also|locally|widely|popularly|often|sometimes|historically|formerly|officially|usually|generally';
    s = s.replace(new RegExp(`(?<!\\b(?:is|are|was|were|be|been|being|became|become|${ADV_KNOWN}|,)) (?:(?:${ADV_KNOWN}) )?known as `, 'g'), ' that is called ')
        // (", commonly known as Amchan,": the participle between commas, its "commonly" said by the participle alone)
        .replace(new RegExp(`, (?:${ADV_KNOWN}) known as `, 'g'), ', known as ');
    // ("Finae, officially the Republic of Finae, and formerly known as Esduna until 1640, is a country": a second name between commas)
    s = s.replace(new RegExp(`, and (?:(?:${ADV_KNOWN}) )?(?:that is called|known as) `, 'g'), ', known as ');
    // "the 1664 tournament having been awarded but abandoned": it had been; ", having been suspended from the competition": because it had been
    // (not opening the sentence, "Having been crowned, the king...", a participle there)
    s = s.replace(/, having been /g, ', because had been ').replace(/(?<=[a-z0-9§)] )having been\b/g, 'had been');
    // "with each team playing the other three sides in its group": while each team was playing them
    s = s.replace(/\bwith ((?:each|every|one|the|all|both|two|three|four|its|their|his|her)(?: [a-z'-]+){1,3}?) ([a-z]+ing)\b/g, (m, np, ing) => {
        const words = np.split(' '), last = words[words.length - 1];
        if (verbOf(ing)?.tense !== 'PROG' || words.some((x) => AUX.has(x) || CONJ.has(x) || PREPS[x]) || !nounOf(last)) return m;
        const plural = /^(all|both|two|three|four)$/.test(words[0]) || nounOf(last).plural;
        return `while ${np} ${plural ? 'were' : 'was'} ${ing}`;
    });
    // (a name before the -ing too: "The competition resumed in 1668 with Eldjo hosting twelve teams")
    // (in the clause's own time, "Arbiya is a nation, with Lycroan serving as..."; not "with Alqiran trading posts", the -ing a quality of a noun)
    s = s.replace(/\bwith ([a-z][a-z'-]*) ([a-z]+ing)\b(?! [a-z]+s\b(?! (?:the|a|an)\b))/g, (m, name, ing, at, all) => (new RegExp(`\\bwith ${name.charAt(0).toUpperCase()}${name.slice(1)} ${ing}\\b`).test(sentence) && verbOf(ing)?.tense === 'PROG' && !englishWord(name)
        ? `while ${name} ${/\b(?:is|are|has|have)\b/.test(all.slice(0, at)) && !/\b(?:was|were|had)\b/.test(all.slice(0, at)) ? 'is' : 'was'} ${ing}` : m));
    // "following the war": after it; "the following year": after a year; "the following edition": the next
    s = s.replace(/\bfollowing (?=(?:the|a|an|his|her|their|its|this|that|these|those)\b|\d)/g, 'after ')
        .replace(/\bthe following (day|week|month|year|season|summer|winter|spring|autumn)\b/g, 'after a $1').replace(/\bthe following\b/g, 'the next');
    // "the name is derived from Verstian": comes from it; "it is bounded by the steppe": touches it; "is reflected in": shows in; "is first recorded": recorded first
    s = s.replace(/\b(is|are|was|were) responsible for\b/g, (m, b) => ({ is: 'leads', are: 'lead' })[b] ?? 'led')
        .replace(/\b(is|are|was|were) ([a-z]+ly) (derived from|descended from|bounded by|reflected in)\b/g, '$1 $3 $2');
    s = s.replace(/\b(is|are|was|were) (derived from|descended from|bounded by|reflected in)\b/g, (m, b, what) => {
        const verb = { 'derived from': ['comes', 'come', 'came', 'from'], 'descended from': ['comes', 'come', 'came', 'from'], 'bounded by': ['touches', 'touch', 'touched', ''], 'reflected in': ['shows', 'show', 'showed', 'in'] }[what];
        return `${b === 'is' ? verb[0] : b === 'are' ? verb[1] : verb[2]}${verb[3] ? ` ${verb[3]}` : ''}`;
    }).replace(/\b(is|are|was|were) (first|last) ([a-z]+ed)\b/g, '$1 $3 $2')
        // ("the radio communication first used at the 1708 tournament", "not first awarded until": first after its participle; not "the first
        // awarded", nor one before its noun, "its first published report")
        .replace(/\b(?<!the )first ([a-z]+(?:ed|en))\b/g, (m, v, at, all) => {
            const next = /^\s+([a-z]+)/.exec(all.slice(at + m.length))?.[1];
            return verbOf(v) && !nounOf(v) && !(next && nounOf(next) && !PREPS[next]) ? `${v} first` : m;
        })
        // ("as published by the FLLA on 14 July": as the FLLA published it)
        .replace(/\bas (published|reported|announced|recorded|confirmed|stated|noted|defined) by ((?:the )?[a-z][a-z-]*(?: [a-z][a-z-]*)??)(?= on\b| in\b|[,.;]|$)/g, 'as $2 $1 it');
    // "knockout matches level after 90 minutes were extended", "a tie still level after extra time": the ones that were level
    s = s.replace(/\b([a-z]+) ((?:still )?level) (?=(?:after|on|at|with)\b)/g, (m, n, lev) => (nounOf(n) && !AUX.has(n) && !['were', 'was', 'are', 'is', 'finished', 'remained', 'stayed', 'ended'].includes(n) ? `${n} that ${nounOf(n).plural ? 'were' : 'was'} ${lev} ` : m));
    // "an estimated 11 million people": about 11 million
    s = s.replace(/\ban estimated (?=\d)/g, 'about ');
    // "it is located in the north": it lies there
    s = s.replace(/\b(is|are|was|were) (?:located|situated)\b/g, (m, b) => ({ is: 'lies', are: 'lie' })[b] ?? 'lay');
    // "the squad consisted of 18 players", "is made up of": had 18 players
    // (", comprising the A, the B and the C, were built": which had them, a relative clause between commas)
    s = s.replace(/, comprising\b/g, `, which ${/\b(?:was|were|had)\b/.test(s) ? 'had' : 'have'}`);
    s = s.replace(/\b(is|are|was|were) (?:comprised|composed|made up) of\b/g, (m, b) => ({ is: 'has', are: 'have' })[b] ?? 'had')
        .replace(/\bconsist(s|ed|ing)? of\b/g, (m, e) => ({ s: 'has', ed: 'had', ing: 'having' })[e] ?? 'have')
        .replace(/\bcompris(es|ed|ing|e)\b/g, (m, e) => ({ es: 'has', ed: 'had', ing: 'having' })[e] ?? 'have');
    // "18 players, two of whom were goalkeepers", "all three of which were won": a clause of its own, "and two of them..."
    s = s.replace(/, ((?:(?:all|most|some|none|both|each|many|several|few|half|one|two|three|four|five|six|seven|eight|nine|ten|\d+) ){1,2})of (?:whom|which)\b/g, ', and $1of them')
        .replace(/, the (first|last|second|third) of (?:whom|which)\b/g, ', and the $1 of them')
        .replace(/, of (?:whom|which) ((?:all|most|some|none|both|each|many|several|few|half|one|two|three|four|five|six|seven|eight|nine|ten|\d+))\b/g, ', and $1 of them')
        .replace(/, ((?:decimalz[a-j]+z[a-j]+|\d+|much|more|less|part|parts|half)(?: (?:hundred|thousand|million|billion))?) of (?:whom|which)\b/g, ', and $1 of them')
        // (", which, before the invasions, was estimated": the phrase within the relative clause, its commas gone)
        .replace(/, (which|who), ((?:before|after|in|during|by|on|at|from|under|with|for|since|until)\b[^,]{1,60}), /g, ', $1 $2 ');
    // what English says with words the lexicon has no meaning for, said with ones it has ("everyone": "all people")
    s = s.replace(/\bworldwide\s+([a-z]+)/g, (m, w2) => ((nounOf(w2) || adjOf(w2)) && !verbOf(w2) ? `global ${w2}` : m));
    s = s.replace(senseRe(), (m) => SENSES[m.replace(/\s+/g, ' ')] ?? m).replace(/ {2,}/g, ' ');
    // "in or around the host cities", "during and after the war": the second of two prepositions said of the one thing (not "with or without")
    const pw = Object.keys(PREPS).filter((x) => !/\s|without|except/.test(x)).join('|');
    s = s.replace(new RegExp(`\\b(?:${pw}) (?:or|and) (${pw}) `, 'g'), '$1 ');
    for (const p of PHRASES()) s = s.replace(new RegExp(`\\b${p}\\b`, 'g'), p.replace(/\s/g, '_'));
    // "a 32-panel hand-stitched construction": a figure and a noun, then a noun and a participle, before a noun is that
    // noun with the participle as its quality, "of 32 panels" ("a stitched construction of 32 panels")
    s = s.replace(/\b(\d[\d,§]*)-([a-z]+) ([a-z]+)-([a-z]+) ([a-z]+)(?![\w-])/g, (m, n, x, x2, done, noun) => {
        const v = verbOf(done);
        if (!nounOf(x) || !nounOf(x2) || !v || !['PST', 'PRF'].includes(v.tense) || /ing$/.test(done) || done === 'based' || !nounOf(noun) || (verbOf(noun) && !nounOf(noun))) return m;
        return `${done} ${noun} of ${n} ${englishPlural(x)}`;
    });
    // "the 300-seat parliament", "a 16-team tournament": a figure and a noun before another noun is that noun "of 300 seats"
    // (before two nouns, "the 22-player squad rule", the second is the head: "the squad rule of 22 players"; not before three)
    // (a figure in thousands too, "a 48,000-seat venue"; not before a word hyphened to the next, "the 32-panel hand-stitched construction")
    s = s.replace(/\b(\d[\d,§]*)-([a-z]+) ([a-z]+)(?![\w-])(?: ([a-z]+)(?![\w-]))?/g, (m, n, x, y, z, at, all) => {
        if (!nounOf(x) || !nounOf(y) || verbOf(y) && !nounOf(y)) return m;
        if (z && nounOf(z) && !PREPS[z]) {
            const third = /^\s+([a-z]+)/.exec(all.slice(at + m.length))?.[1];
            return third && nounOf(third) && !PREPS[third] && !AUX.has(third) ? m : `${y} ${z} of ${n} ${englishPlural(x)}`;
        }
        return `${y} of ${n} ${englishPlural(x)}${z ? ` ${z}` : ''}`;
    })
        // (any other figure hyphened to a word is the figure and the word: "the 32-panel hand-stitched construction")
        .replace(/\b(\d[\d§]*)-([a-z]+)\b/g, '$1 $2');
    // "the group-stage fixtures", "the second-largest city", "a twenty-four-team field": a compound of words English knows, read as its words
    // (not a name, "Areoix-Lie", nor one ending in a verb's form, "short-lived", "city-states", which would read as a verb)
    // ("a gold-coloured ball", "silver-coloured": of that colour, said with the colour)
    s = s.replace(/\b([a-z]+)-colou?red\b/g, '$1');
    const named = new Set((sentence.match(/\p{Lu}\p{L}*(?:-\p{L}+)+/gu) || []).map((x) => x.toLowerCase()));
    // ("Anymna's post-independence history", "the pre-war period": the noun after or before the thing, "history after independence"; not a name, "the Pre-History Period")
    s = s.replace(/\b(pre|post)-([a-z]+) ([a-z]+)\b/g, (m, when, what, noun) => (!named.has(`${when}-${what}`) && nounOf(what) && nounOf(noun) && !verbOf(noun) ? `${noun} ${when === 'pre' ? 'before' : 'after'} ${what}` : m));
    // "hand-stitched shirts", "a tournament-issued ball", "the government-owned company", "rain-fed farming": a noun and a
    // past participle before a noun is said as the participle, the noun's quality ("stitched shirts"): said as "shirts
    // stitched by hand" it read well alone but broke the wiki's long noun phrases ("state-led efforts to increase...")
    // "newly-built", "widely-held": the adverb and the participle, which the translator reads as the noun's quality;
    // "well-known" is famous, "well-developed" developed (its "well" a degree the languages leave unsaid)
    // (not "-based", "land-based" is based on the land, nor a first part that is a degree, "self-made", "half-built")
    s = s.replace(/\bwell-known\b/g, 'famous').replace(/\b([a-z]+ly)-([a-z]+)\b/g, (m, adv, p) => (lyAdverb(adv) && verbOf(p) && ['PST', 'PRF'].includes(verbOf(p).tense) ? `${adv} ${p}` : m))
        .replace(/\b(?:well|ill)-([a-z]+)\b/g, (m, p) => (verbOf(p) && ['PST', 'PRF'].includes(verbOf(p).tense) && !/ing$/.test(p) ? p : m));
    const DEGREE_FIRST = new Set(['self', 'half', 'ever', 'much', 'long', 'short', 'high', 'low', 'far', 'fast', 'hard', 'new', 'old', 'full', 'free', 'so', 'part', 'over', 'under', 'out', 'up', 'down']);
    s = s.replace(/\b([a-z]+)-([a-z]+) ([a-z]+)(?![\w-])/g, (m, x, done, noun) => {
        const v = verbOf(done);
        if (named.has(`${x}-${done}`) || !v || !['PST', 'PRF'].includes(v.tense) || /ing$/.test(done) || done === 'based' || DEGREE_FIRST.has(x)) return m;
        if (!nounOf(x) || verbOf(x) && !nounOf(x) || !nounOf(noun) || (verbOf(noun) && !nounOf(noun)) || PREPS[noun] || AUX.has(noun)) return m;
        return `${done} ${noun}`;
    });
    const known = (p, last) => p.length > 1 && englishWord(p) && !(last && verbOf(p) && /(s|ed|ing)$/.test(p));
    const allKnown = (ps) => ps.every((p, k) => known(p, k === ps.length - 1));
    s = s.replace(/[a-z]+(?:-[a-z]+)+/g, (m, at, all) => {
        if (named.has(m) || englishWord(m)) return m;
        const parts = m.split('-');
        // (one ending in -ing before a noun is a quality of it: "the highest-scoring fixture", "a long-running dispute")
        const nextWord = /^\s+([a-z]+)/.exec(all.slice(at + m.length))?.[1];
        if (/ing$/.test(parts[parts.length - 1]) && nextWord && nounOf(nextWord) && !verbOf(nextWord) && parts.every((p) => englishWord(p))) return parts.join(' ');
        // (nor one ending in a particle, "kick-off", "shoot-out", a noun English made of a verb and its particle)
        if (PREPS[parts[parts.length - 1]]) return m;
        for (let k = parts.length - 1; k >= 1; k--) if (numberGlosses(parts.slice(0, k).join('-')) && allKnown(parts.slice(k))) return `${parts.slice(0, k).join('-')} ${parts.slice(k).join(' ')}`;
        return allKnown(parts) ? parts.map((x) => (typeof SENSES[x] === 'string' && !/\s/.test(SENSES[x]) && SENSES[x] ? SENSES[x] : x)).join(' ') : m;
    });
    // (a name's 's is not part of it: "Ukhdari's capital")
    const raw = (sentence.match(/[A-Za-zÀ-ɏ'’-]+|[.,!?;:]/g) || []).map((t) => t.replace(/['’]s?$/, ''));
    // a capital mid-sentence is a name; so is one at the start that is no English word ("Borshavi is big")
    // (one English knows only by reading a suffix off it is a name: "Arten" is no "art-en")
    const plainEnglish = (w) => { NO_DERIVE = true; try { return englishWord(w); } finally { NO_DERIVE = false; } };
    // (nor an adverb English builds, opening the sentence before its comma: "Topographically, the desert")
    const adverbFirst = (t, i) => i === 0 && raw[1] === ',' && /^\p{Lu}[a-z]{3,}(?:ically|ally|ously|ively|fully|lessly|ently|antly|arly|ably|ibly)$/u.test(t);
    const caps = new Set(raw.filter((t, i) => /^\p{Lu}/u.test(t) && (i > 0 || !(plainEnglish(t.toLowerCase()) || adverbFirst(t, i)))).map((t) => t.toLowerCase()));
    // a name of two words, joined by the caller ("Port_Kahina"), is one name
    const isName = (t) => caps.has(t) || (t.includes('_') && t.split('_').every((p) => caps.has(p)));
    // Andah's own farm species are words, not names, though written with a capital (lexicon/relabel.js): "Farl" is the old "dog"
    const score = (t) => { const m = /^scorez([a-j]+)z([a-j]+)$/.exec(t); return m ? m.slice(1).map((x) => x.replace(/[a-j]/g, (c) => 'abcdefghij'.indexOf(c))).join('–') : null; };
    const decimal = (t) => { const m = /^decimalz([a-j]+)z([a-j]+)$/.exec(t); return m ? m.slice(1).map((x) => x.replace(/[a-j]/g, (c) => 'abcdefghij'.indexOf(c))).join('.') : null; };
    const decade = (t) => { const m = /^decadez([a-j]+)$/.exec(t); return m ? `${m[1].replace(/[a-j]/g, (c) => 'abcdefghij'.indexOf(c))}s` : null; };
    const ordinal = (t) => { const m = /^ordinalz([a-j]+)$/.exec(t); return m ? m[1].replace(/[a-j]/g, (c) => 'abcdefghij'.indexOf(c)) : null; };
    const toks = s.match(/[a-zÀ-ɏ_'-]+\d*|\d+(?:§\d{3})*|[.,!?;:]/g)?.map((t) => (ordinal(t) ? { w: ordinal(t), proper: false, ordinal: true } : score(t) ? { w: score(t), proper: true, score: true }
        : decimal(t) ? { w: decimal(t), proper: true, decimal: true } : decade(t) ? { w: decade(t), proper: true, decimal: true }
            // the measures the world borrows as they are written ("kilometres", "sq mi"), kept as names are
            : UNITS.has(t) ? { w: t, proper: true, name: true }
        : /§/.test(t) ? { w: t.replace(/§/g, ''), proper: false, grouped: true }
            // (a name English has no plain word for is only a name, however its ending reads: "Arten")
            : readGloss(t) ? { w: readGloss(t), proper: false } : { w: t.replace(/_/g, ' '), proper: isName(t), name: isName(t) && !plainEnglish(t.replace(/_/g, ' ')) })) || [];
    // "United Delet", "New Ayre", "Port Kahina": an English word that begins names, written with a capital before a name, is part of it
    for (let k = toks.length - 2; k >= 0; k--) {
        if (!toks[k + 1].name || !NAME_LEADS.has(toks[k].w) || toks[k].name || !(toks[k].proper || k === 0)) continue;
        toks[k + 1] = { ...toks[k + 1], w: `${toks[k].w} ${toks[k + 1].w}` };
        toks.splice(k, 1);
    }
    // "the Estadio Federal Jungui", "the Lirika Federal Arena": an English word written with a capital between two names is part of the name
    for (let k = toks.length - 2; k > 0; k--) {
        if (!toks[k].proper || toks[k].name || !toks[k - 1].name || !toks[k + 1].name) continue;
        toks[k - 1] = { ...toks[k - 1], w: `${toks[k - 1].w} ${toks[k].w} ${toks[k + 1].w}` };
        toks.splice(k, 2);
    }
    // "Halvik Sorent scored twice": two names side by side, neither an English word, are one name (a person's own name and the family's)
    for (let k = toks.length - 1; k > 0; k--) if (toks[k].name && toks[k - 1].name) { toks[k - 1] = { ...toks[k - 1], w: `${toks[k - 1].w} ${toks[k].w}` }; toks.splice(k, 1); }
    // "the Lurimah Field", "Dy Sports Complex", "the FLLA Council": English words written with a capital after a name, the last a kind of place
    // or body names are given, are the name's own nouns, read so though they are verbs too ("Field", "Park"); any other such run is part of the
    // name ("Areoix Lie", "Vury Brandy Pudding")
    const titled = (t) => !!t && t.proper && !t.name && !t.score && !t.decimal && /^[a-z]+$/.test(t.w) && !UNITS.has(t.w)
        && !DETS.has(t.w) && !PREPS[t.w] && !CONJ.has(t.w) && !AUX.has(t.w) && !PRONOUNS[t.w] && t.w !== 'i';
    for (let k = toks.length - 1; k > 0; k--) {
        if (!toks[k - 1].name || toks[k - 1].kinds || !titled(toks[k])) continue;
        let j = k;
        while (titled(toks[j])) j++;
        const run = toks.slice(k, j).map((t) => t.w);
        if (NAME_KINDS.has(run[run.length - 1]) && nounOf(run[run.length - 1]) && run.every((x) => nounOf(x) || adjOf(x) || verbOf(x))) toks[k - 1] = { ...toks[k - 1], kinds: run };
        else toks[k - 1] = { ...toks[k - 1], w: `${toks[k - 1].w} ${run.join(' ')}` };
        toks.splice(k, j - k);
    }
    // "the most one-sided final the competition has produced", "the largest city the country had built": a relative clause with no word to
    // open it, after a superlative, an ordinal or "only", whose subject is a noun (with a pronoun, "the man I saw", extractRelatives finds it)
    for (let k = toks.length - 4; k > 1; k--) {
        const head = toks[k];
        if ((!nounOf(head.w) && head.w !== 'final') || head.proper || !['the', 'his', 'her', 'its', 'their', 'our', 'my', 'your'].includes(toks[k + 1].w) || !nounOf(toks[k + 2].w)) continue;
        const after = toks[k + 3];
        if (!(['has', 'had', 'have', 'was', 'were', 'is', 'are', 'would', 'will', 'could', 'can', 'might', 'should', 'must'].includes(after?.w) || (verbOf(after?.w ?? '')?.tense === 'PST' && !nounOf(after.w)))) continue;
        const lead = toks.slice(Math.max(0, k - 4), k).map((t) => t.w);
        if (!lead.some((x) => x === 'most' || x === 'only' || ORDINALS[x] || x === 'last' || /[^e]est$/.test(x))) continue;
        toks.splice(k + 1, 0, { w: 'that', proper: false });
    }
    // "the groups were each contested", "they all came": a quantifier floated off its noun, kept on the verb for readClause to put back
    for (let k = toks.length - 2; k > 0; k--) {
        if (!['each', 'all', 'both'].includes(toks[k].w) || !isVerbish(toks[k + 1]) || DETS.has(toks[k + 1].w)) continue;
        const before = toks[k - 1];
        if (AUX.has(before.w) || SUBJECT_PRONOUNS.has(before.w) || nounOf(before.w)?.plural) { toks[k + 1] = { ...toks[k + 1], float: QUANT[toks[k].w] }; toks.splice(k, 1); }
    }
    return toks;
}

/** Whether a word is English the analyser knows: a word of the lexicon, any form of one, or a word of the grammar. */
export function englishWord(w) {
    return !!(candidates(w).length || nounOf(w) || verbOf(w) || adjOf(w) || PRONOUNS[w] || PREPS[w] || numberGlosses(w) || QUANT[w] || INTERJ[w] || WH[w]
        || CONJ.has(w) || TIME_WORDS.has(w) || SENSES[w] != null || lyAdverb(w)
        // the months (markMonths), "whose", "nothing", and a noun English uses as a verb ("ended", "worked": convertedVerb)
        || ENGLISH_MONTHS.some((m) => m.toLowerCase() === w) || ['whose', 'nothing', 'something', 'someone', 'used'].includes(w) || ORDINALS[w] || IRREGULAR_DEGREE[w] || convertedVerb(w)
        || ['the', 'a', 'an', 'this', 'that', 'these', 'those', 'not', 'will', 'do', 'does', 'did', 'can', 'could', 'should', 'would', 'shall', 'may', 'ought', 'must', 'to', 'there', 'is', 'are', 'was', 'were', 'am', 'been', 'being', 'have', 'has', 'had'].includes(w));
}

/**
 * Verbs that take what is said, known or thought as a clause of its own
 * (31 Oct 2026): "he said that the king died", "I think the war is over".
 */
const COMP_VERBS = new Set(['say', 'tell', 'know', 'think', 'believe', 'hope', 'fear', 'feel', 'expect', 'wish', 'remember', 'forget', 'see', 'hear', 'learn', 'understand', 'notice', 'dream',
    'promise', 'decide', 'mean', 'doubt', 'imagine', 'pretend', 'show', 'teach', 'warn', 'remind', 'agree', 'guess', 'suppose', 'admit', 'deny', 'explain', 'announce', 'claim', 'report', 'answer', 'write', 'find', 'prove', 'swear',
    'ask', 'wonder']);
const compVerb = (t) => { const v = t && verbOf(t.w); return !!v && COMP_VERBS.has(v.gloss.replace(/\s*\(.*\)$/, '')); };

/**
 * Whether what starts at i is a clause said or thought after the verb
 * before it: "that" and a clause, or a clause with no "that" ("I think the
 * war is over"), whose verb shows it is a clause of its own (after "see",
 * "hear" and the like a bare verb is theirs: "I saw the king die").
 */
function complementAt(tokens, i, cur) {
    // (not a word after "the", "this": "the mean age of the players was", where "mean" says no thought; nor a noun after a preposition,
    // "In reaction, Easuhura then invaded")
    const lastVerb = [...cur].reverse().find((t, k, rev) => verbOf(t.w) && !AUX.has(t.w) && !DETS.has(rev[k + 1]?.w) && !(!!nounOf(t.w) && !!PREPS[rev[k + 1]?.w]));
    if (!lastVerb || !compVerb(lastVerb)) return false;
    // nothing after the verb but the one told ("told the king")
    const after = cur.slice(cur.lastIndexOf(lastVerb) + 1);
    if (after.some((t) => verbOf(t.w) || PREPS[t.w])) return false;
    const that = tokens[i].w === 'that';
    // (a question within may follow the one told or asked: "he told his wife what had happened", "I asked the guard where the king was")
    const toldWh = WH[tokens[i].w] && tokens[i].w !== 'which' && ['tell', 'ask', 'show', 'teach', 'remind', 'warn'].includes(verbOf(lastVerb.w).gloss.replace(/\s*\(.*\)$/, '')) && after.length <= 4
        && (() => { const [np, j] = readNP(cur, cur.lastIndexOf(lastVerb) + 1, new Set()); return !!np && j === cur.length; })();
    if (!that && after.length && !toldWh) return false;
    // "nobody knows where the treasure is", "I asked who came": a question within, its wh-word its marker
    if (WH[tokens[i].w] && tokens[i].w !== 'which') {
        const rest = tokens.slice(i + 1);
        const until = rest.findIndex(atBoundary);
        return (until < 0 ? rest : rest.slice(0, until)).some(isVerbish);
    }
    const [np, j0] = readNP(tokens, that ? i + 1 : i, new Set());
    // (past an adverb before the verb: "said that everyone already knew")
    let j = j0;
    while (tokens[j] && (TIME_WORDS.has(tokens[j].w) || tokens[j].w === 'not' || (/ly$/.test(tokens[j].w) && !!lyAdverb(tokens[j].w))) && isVerbish(tokens[j + 1])) j++;
    const v = tokens[j];
    if (!np || !v) return false;
    if (AUX.has(v.w)) return true;
    // (not a noun after a quality or a name, with no "that": "marked the beginning of Iainoan rule" is no clause "Iainoan rule")
    if (!that && !!nounOf(v.w) && !!tokens[j - 1] && ((!!adjOf(tokens[j - 1].w) && !nounOf(tokens[j - 1].w)) || tokens[j - 1].proper || tokens[j - 1].name)) return false;
    const vv = verbOf(v.w);
    return !!vv && (that || !CAUSE_VERBS.has(verbOf(lastVerb.w).gloss) || vv.tense !== 'PRS');
}

/** Split a sentence into clauses at a conjunction or comma that starts a new subject and verb. */
function splitClauses(tokens) {
    const out = [];
    let cur = [];
    // a verb or an auxiliary; or, opening the sentence, a noun standing as a command's verb ("Work together, and...")
    // (a noun after a subject pronoun is a verb too: "if it rains, ...")
    const afterSubject = (toks, k) => k > 0 && (SUBJECT_PRONOUNS.has(toks[k - 1].w) || toks[k - 1].w === 'it');
    // (not a word after "the" or "its": "the death of its last emperor")
    // (and a noun's verb in its past after a noun: "the group worked, while...", "work" a noun the language makes a verb of)
    const pastAfterNoun = (toks, k) => k > 0 && /ed$/.test(toks[k].w) && (!!nounOf(toks[k - 1].w) || toks[k - 1].proper) && !DETS.has(toks[k - 1].w) && !!convertedVerb(toks[k].w);
    // (an auxiliary after "this" or "that" is a verb still: "This is wrong because...")
    // (or opening what follows "and", before the thing it was done to: "and issued a clarification", "issue" a noun the language makes a verb of)
    const pastOpening = (toks, k) => (k === 0 || (k === 1 && CONJ.has(toks[0].w))) && /ed$/.test(toks[k].w) && !!toks[k + 1] && (DETS.has(toks[k + 1].w) || !!PRONOUNS[toks[k + 1].w]);
    // (nor a noun after "the" and the names or qualities on it: "the centre of the Etirhan state", "a large state")
    const detThrough = (toks, k) => {
        let j = k - 1;
        while (j >= 0 && (toks[j].proper || toks[j].name || (!!adjOf(toks[j].w) && !verbOf(toks[j].w)))) j--;
        // (where it ends its phrase: "the Knac Steppe lies to its south", "the Pashal Elunt state splintered" keep their verbs)
        // (a stretch cut at a comma ends there too, but is no sign: "Under the Dahlii rule, Dahe experienced")
        // (or before the "and" that ends the stretch: "and cultural centre of the Etirhan state | and was the host city")
        const ends = !!toks[k + 1] && (!!toks[k + 1].ends || ['.', '!', '?', 'of'].includes(toks[k + 1].w));
        return j < k - 1 && j >= 0 && DETS.has(toks[j].w) && ends && !/(?:s|ed)$/.test(toks[k].w);
    };
    // (nor a noun after a number, not a year: "Three awards and one prize were presented")
    // (or a plural after qualities that follow an article or a number: "Three individual awards and one prize were presented")
    const pluralAfterQualities = (toks, k) => {
        if (!/[^s]s$/.test(toks[k].w) || !nounOf(toks[k].w)?.plural || AUX.has(toks[k].w)) return false;
        let j = k - 1;
        while (j >= 0 && ((!!adjOf(toks[j].w) && !verbOf(toks[j].w)) || !!ADJ_SENSES[toks[j].w])) j--;
        return j < k - 1 && j >= 0 && (DETS.has(toks[j].w) || (!!numberGlosses(toks[j].w) && !/^\d{4}$/.test(toks[j].w)));
    };
    const hasVerb = (toks, opening = false) => toks.some((t, k) => (verbOf(t.w) && !(k > 0 && DETS.has(toks[k - 1].w) && !AUX.has(t.w)) && !(k > 0 && !!numberGlosses(toks[k - 1].w) && !/^\d{4}$/.test(toks[k - 1].w) && !!nounOf(t.w) && !AUX.has(t.w)) && !pluralAfterQualities(toks, k) && !(!!nounOf(t.w) && !AUX.has(t.w) && detThrough(toks, k))) || ['will', 'can', 'must'].includes(t.w) || ((afterSubject(toks, k) || pastAfterNoun(toks, k) || pastOpening(toks, k)) && !!convertedVerb(t.w)))
        || (opening && toks.length > 1 && nounCommand(toks, 0));
    // (a part of a list whose only verb is an -ing before the noun it ends on is a thing: ", broadcasting infrastructure and the volunteers")
    // (or each word that is a verb too is a noun after an article, a quality or a noun: "international trade", "the rule of law";
    // not one in -ed or -ing, nor a verb in -s after a noun, "the road leads")
    const nounSeg = (seg) => seg.length > 0 && !PREPS[seg[0].w] && !CONJ.has(seg[0].w)
        && (DETS.has(seg[0].w) || !!QUANT[seg[0].w] || !!numberGlosses(seg[0].w) || !!adjOf(seg[0].w) || !!nounOf(seg[0].w) || !!seg[0].proper) && !!nounOf(seg[seg.length - 1].w) && seg.every((t, k) => !verbOf(t.w) || (!!nounOf(t.w) && k > 0 && !/(ed|ing)$/.test(t.w)
        && (DETS.has(seg[k - 1].w) || !!adjOf(seg[k - 1].w) || !!nounOf(seg[k - 1].w)) && !(/s$/.test(t.w) && !!nounOf(seg[k - 1].w) && !nounOf(seg[k - 1].w).plural && !ADJ_SENSES[seg[k - 1].w])));
    // (the -ing right before a noun or a quality, and no "being" or "having": ", being both the extraction and..." is a participle)
    const thingList = (seg) => !hasVerb(seg) || nounSeg(seg) || (seg.length >= 2 && /ing$/.test(seg[0].w) && !['being', 'having', 'doing', 'getting'].includes(seg[0].w)
        && (!!nounOf(seg[1].w) || !!adjOf(seg[1].w)) && !!nounOf(seg[seg.length - 1].w) && !seg.slice(1).some((t) => isVerbish(t) && !nounOf(t.w)));
    for (let i = 0; i < tokens.length; i++) {
        const t = tokens[i];
        // "he said that the king died", "I think the war is over", "nobody knows where the treasure is": what is said, a clause of its own marked as such
        if (cur.length && !CONJ.has(t.w) && ![',', ':', ';', '.', '!', '?'].includes(t.w) && complementAt(tokens, i, cur)) {
            out.push(cur);
            cur = [{ w: 'that', proper: false, comp: true }];
            if (t.w === 'that') continue;
        }
        // ("a centralised, unitary state", "a large, densely populated city": a comma between two qualities of the noun after them is nothing)
        // (the first quality after an article, a number or another quality: not "where descending warm, dry air")
        const qBefore = cur[cur.length - 2];
        if (t.w === ',' && cur.length && !!adjOf(cur[cur.length - 1].w) && !nounOf(cur[cur.length - 1].w) && !cur[cur.length - 1].proper && tokens[i + 1] && !tokens[i + 1].proper
            && !!qBefore && (DETS.has(qBefore.w) || !!QUANT[qBefore.w] || !!numberGlosses(qBefore.w) || (!!adjOf(qBefore.w) && !verbOf(qBefore.w)) || PRONOUNS[qBefore.w]?.[2] === 'poss') && (!!adjOf(tokens[i + 1].w) || (/^[a-z]+$/.test(tokens[i + 1].w) && !englishWord(tokens[i + 1].w)))
            && !nounOf(tokens[i + 1].w) && [tokens[i + 2], tokens[i + 3]].some((x) => x && !!nounOf(x.w) && !verbOf(x.w)?.tense?.match(/PST/))) continue;
        // ("Land and water are important", "Trade and mining were": two things opening the sentence, their "are" to come, are one subject,
        // not a command and a clause, though "land" and "trade" are verbs too)
        const pair = ['and', 'or'].includes(t.w) && !out.length && cur.length === 1 && !!nounOf(cur[0].w) && !!nounOf(tokens[i + 1]?.w ?? '')
            && ['are', 'were'].includes(tokens[i + 2]?.w);
        // ("can then be recycled": "then" between an auxiliary and its verb is when, no new clause)
        const thenWithin = t.w === 'then' && AUX.has(cur[cur.length - 1]?.w ?? '') && !!tokens[i + 1] && (isVerbish(tokens[i + 1]) || ['be', 'been'].includes(tokens[i + 1].w));
        // (a semicolon after a clause with its verb always ends it: "...to the south; and the Vihsanna Ocean and Nasuanian Sea border it")
        // (where what follows opens with "and" or has a verb before its next comma)
        if (t.w === ';' && hasVerb(cur, !out.length)) {
            const after = tokens.slice(i + 1), cut = after.findIndex((x) => [',', ';', ':'].includes(x.w));
            if (CONJ.has(after[0]?.w) || hasVerb(cut < 0 ? after : after.slice(0, cut))) { out.push(cur); cur = []; continue; }
        }
        if ((CONJ.has(t.w) || t.w === ',' || t.w === ':' || t.w === ';') && !pair && !thenWithin && hasVerb(cur, !out.length)) {
            const rest = tokens.slice(i + 1);
            // (past a linking word that is a preposition too, opening a phrase: "but after 1719 it surged")
            const lead = CONJ.has(t.w) && CONJ.has(rest[0]?.w) && PREPS[rest[0].w] ? 1 : 0;
            const until = rest.findIndex((x, k) => k >= lead && (CONJ.has(x.w) || [',', ':', ';'].includes(x.w)));
            const next = until < 0 ? rest : rest.slice(0, until);
            // "land and water": one noun after "and" is a second thing, though "water" is a verb too
            const rest1 = next.filter((x) => !CONJ.has(x.w) && !['.', '!', '?'].includes(x.w));
            // ("and universal health care", "and water supply": a singular noun before a verb's bare form that is a noun too is one thing, no clause)
            const lastW = rest1[rest1.length - 1]?.w ?? '', prevW = rest1[rest1.length - 2]?.w ?? '';
            // (only that noun phrase: what comes before the two nouns is its article and qualities)
            // (after "and" or "or" only: after "when" or "because" the clause runs on past the next "and")
            const nounPair = ['and', 'or'].includes(t.w) && rest1.length >= 2 && !!nounOf(lastW) && (!/s$/.test(lastW) || ['species', 'series'].includes(lastW)) && !!nounOf(prevW) && !nounOf(prevW).plural && prevW !== 'people'
                && rest1.slice(0, -2).every((x) => DETS.has(x.w) || (quality(x) && !verbOf(x.w) && !nounOf(x.w)));
            // (nor the next of a list after a comma: "responsible for business, international trade, and enterprise")
            const listNext = t.w === ',' && nounSeg(rest1) && ['and', 'or', ','].includes(rest[until]?.w) && (!!nounOf(cur[cur.length - 1]?.w ?? '') || !!cur[cur.length - 1]?.proper);
            // ("after Taval, Emara, and Praesyu demanded its independence": the last of names a linking word opened, their verb to come, no clause)
            let li = cur.length - 1;
            while (li >= 0 && (cur[li].proper || cur[li].name || [',', 'and'].includes(cur[li].w))) li--;
            const namesOpened = t.w === 'and' && !!next[0]?.proper && li < cur.length - 3 && (li < 0 || ['after', 'before', 'until', 'when', 'while', 'because', 'since', 'as', 'if', 'although', 'though', 'once'].includes(cur[li].w))
                && cur.slice(li + 1).some((x) => [',', 'and'].includes(x.w)) && isVerbish(next[1]);
            if (namesOpened) { cur.push(t); continue; }
            // (and the linking word's clause runs past that list to its verb)
            if (CONJ.has(t.w) && !['and', 'or', 'but'].includes(t.w) && rest[0]?.proper) {
                let k = 0;
                while (rest[k] && (rest[k].proper || rest[k].name || [',', 'and'].includes(rest[k].w))) k++;
                if (k > 2 && isVerbish(rest[k]) && !nounOf(rest[k].w)) { out.push(cur); cur = [t]; continue; }
            }
            // (its full stop kept, so a noun ending the sentence is seen to end it: "and cultural centre of the Etirhan state.")
            if (hasVerb([...next.filter((x) => !CONJ.has(x.w)), ...(CONJ.has(rest[until]?.w) ? [{ w: rest[until].w, ends: true }] : [])]) && !(rest1.length === 1 && nounOf(rest1[0].w)) && !nounPair && !listNext) {
                out.push(cur);
                cur = CONJ.has(t.w) ? [t] : [];
                if (t.w === ',' && tokens[i + 1]) tokens[i + 1] = { ...tokens[i + 1], afterComma: true };
                continue;
            }
        }
        // "the man, the woman and the child came": a comma between things not yet said anything of is "and"
        if (t.w === ',' && cur.length && !hasVerb(cur)) {
            const rest = tokens.slice(i + 1);
            const until = rest.findIndex((x) => CONJ.has(x.w) || [',', ':', ';'].includes(x.w));
            const next = until < 0 ? rest : rest.slice(0, until);
            // (a name with its kind is a noun so: "the venues, Birska Memorial Stadium, Fryokar City Stadium and...")
            // (and names in a row, the list going on: "Prstreula, Ohtina and United Delet border it"; not "the king, Halric, died")
            // (or a name after a thing with its kind, inside a phrase: "including the famous Iuntega archipelago, Espirm and Malumil")
            const names = next.length === 1 && next[0].name && (cur[cur.length - 1].name || (!!nounOf(cur[cur.length - 1].w) && cur.some((t) => t.w === 'with'))) && ['and', 'or', ','].includes(rest[until]?.w);
            // (after an opening phrase too, where the first name had a comma before it: "In 1384, Athnul, Ethana and...")
            const listAfterOpening = names && !!PREPS[cur[0].w] && !!cur[cur.length - 1].afterComma;
            // (not a phrase on what came before: "A third dispute, of an administrative rather than sporting character, arose")
            if (next.length && !PREPS[next[0].w] && thingList(next) && (nounOf(next[next.length - 1].w) || next[next.length - 1].kinds || names || ['the', 'a', 'an', 'my', 'his', 'her', 'our', 'their'].includes(next[0].w))
                && (nounOf(cur[cur.length - 1].w) || cur[cur.length - 1].proper) && !TIME_WORDS.has(cur[0].w) && (!PREPS[cur[0].w] || listAfterOpening || (names && CONJ.has(cur[0].w) && cur.slice(1).every((x) => x.proper || x.name || x.w === 'and')))) { cur.push({ w: 'and', proper: false }); continue; }
        }
        // "the government built roads, schools and hospitals": a comma in a list after the verb is "and" too
        if (t.w === ',' && cur.length && hasVerb(cur) && (nounOf(cur[cur.length - 1].w) || cur[cur.length - 1].proper)) {
            const rest = tokens.slice(i + 1);
            const until = rest.findIndex((x) => CONJ.has(x.w) || [',', ':', ';', '.', '!', '?'].includes(x.w));
            const next = until < 0 ? rest : rest.slice(0, until);
            if (next.length && thingList(next) && !PREPS[next[0].w] && (nounOf(next[next.length - 1].w) || next[next.length - 1].proper) && ([',', 'and', 'or'].includes(rest[until]?.w))) { cur.push({ w: 'and', proper: false }); continue; }
        }
        if (![',', ':', ';'].includes(t.w)) cur.push(t);
        // (the comma dropped, the word after it still ends a noun phrase before it: "Across the host nation, the tournament was")
        else if (tokens[i + 1]) tokens[i + 1] = { ...tokens[i + 1], afterComma: true };
    }
    if (cur.length) out.push(cur);
    return out;
}

/**
 * A command with a noun for its verb ("Work together", "Trade with them"):
 * the first word is a noun the lexicon has no verb for, and what follows it
 * is no verb but a preposition, an adverb, a pronoun, a determiner or the end.
 */
function nounCommand(toks, i) {
    const w = toks[i]?.w, after = toks[i + 1]?.w;
    if (!w || verbOf(w) || PRONOUNS[w] || TIME_WORDS.has(w) || ['the', 'a', 'an'].includes(w) || !convertedVerb(w)) return false;
    // (nor a time before "later" or "ago": "Years later, a carriage stopped")
    if (TIME_NOUNS.has(nounOf(w)?.gloss) && ['later', 'ago', 'earlier'].includes(after)) return false;
    // (not a noun with a phrase on it and then its own verb: "Qualification for the World Cup begins")
    if (PREPS[after]) { const [pp, j] = readNP(toks, i + 2, new Set()); if (pp && isVerbish(toks[j])) return false; }
    return !after || !!PREPS[after] || !!PRONOUNS[after] || !!advOf(after) || TIME_WORDS.has(after) || ['the', 'a', 'an', 'this', 'that', '.', '!'].includes(after);
}

/**
 * Relative clauses (31 Oct 2026): "the king, who was old, died", "the man
 * who stole the horse", "the house that Jack built", "the house I live in"
 * is not read (it has no word to say it is one), "the town where I was
 * born", "the man whose son died", "the day that he came". Each is taken
 * out of the sentence before it is split into clauses, read as a clause of
 * its own with a gap where the noun it is about would stand, and hung on
 * that noun (np.rel), so the sentence around it reads as if it were not
 * there: "the king died".
 */
const REL_WORDS = new Set(['who', 'whom', 'which', 'that', 'whose', 'where', 'when']);
const AUX = new Set(['do', 'does', 'did', 'will', 'shall', 'can', 'could', 'should', 'ought', 'may', 'might', 'must', 'would', 'am', 'is', 'are', 'was', 'were', 'have', 'has', 'had', 'be', 'been', 'being']);
const DETS = new Set(['the', 'a', 'an', 'this', 'that', 'these', 'those', 'my', 'your', 'his', 'her', 'its', 'our', 'their']);
/** Nouns whose "that" says what they hold ("the news that the king died"), not which one is meant. */
const CONTENT_NOUNS = new Set(['news', 'fact', 'idea', 'hope', 'belief', 'rumour', 'rumor', 'sign', 'proof', 'story', 'word', 'thought', 'fear', 'chance', 'feeling', 'promise', 'claim', 'report', 'message', 'truth']);
/** Verbs whose "that" after a person is what is told them ("he told the king that the city fell"). */
const TELL_VERBS = new Set(['tell', 'show', 'teach', 'warn', 'promise', 'remind', 'ask', 'answer']);
// (and a verb English makes of a noun, in its past: "defeated", "ended", where the word is no noun itself)
const isVerbish = (t) => !!t && (AUX.has(t.w) || !!verbOf(t.w) || (/[^e]ed$/.test(t.w) && t.w.length > 5 && !nounOf(t.w) && !!(nounOf(t.w.slice(0, -2)) || nounOf(t.w.slice(0, -1)))));
const atBoundary = (t) => !t || [',', ';', ':', '.', '!', '?'].includes(t.w);
/** Whether "no" at k counts what follows it ("no man", "no bespoke trophy") rather than answering ("No, I will not go"). */
// (a participle before a noun is of what it counts too: "no rotating cup was awarded", "no opening match")
const noCounts = (toks, k) => { const n = toks[k + 1]; return !atBoundary(n) && !PRONOUNS[n.w] && !AUX.has(n.w) && !['no', 'yes'].includes(n.w) &&!(verbOf(n.w) && !nounOf(n.w) && !(/(ing|ed|en)$/.test(n.w) && !!nounOf(toks[k + 2]?.w ?? ''))) && !CONJ.has(n.w); };
/** Whether a word, after the one before it, still belongs to a noun phrase ("the horse", "drink water"), so a noun that is a verb too is the noun. */
const inNP = (prev) => !!prev && (DETS.has(prev) || !!PREPS[prev] || !!numberGlosses(prev) || !!QUANT[prev] || (!!adjOf(prev) && !nounOf(prev)) || (!!verbOf(prev) && !AUX.has(prev)));

function tellBefore(toks, h) {
    let k = h - 1;
    while (k >= 0 && (DETS.has(toks[k].w) || (adjOf(toks[k].w) && !verbOf(toks[k].w)))) k--;
    const v = k >= 0 ? verbOf(toks[k].w) : null;
    return !!v && TELL_VERBS.has(v.gloss.replace(/\s*\(.*\)$/, ''));
}

/**
 * Where a relative clause without commas ends: past its own verb and what
 * that verb governs, at the main clause's verb ("the man who sold the horse
 * | died", "the book that I read | was old"), or at the clause's end where
 * the main verb came first ("I saw the man who stole the horse |.").
 */
function relativeEnd(toks, s, h) {
    const stop = (t) => atBoundary(t) || (CONJ.has(t.w) && !['and', 'or'].includes(t.w) && !PREPS[t.w]);
    let v = -1;
    for (let j = s; j < toks.length && !stop(toks[j]); j++) if (isVerbish(toks[j]) && !(nounOf(toks[j].w) && j > s && inNP(toks[j - 1].w))) { v = j; break; }
    if (v < 0) return s;
    // its verb: auxiliaries, "not", adverbs, the verb, and a "to" and a second verb
    let j = v;
    while (toks[j] && (AUX.has(toks[j].w) || toks[j].w === 'not' || TIME_WORDS.has(toks[j].w) || advOf(toks[j].w))) j++;
    // (the verb itself, after any auxiliaries; not a noun after "has": "who has horses")
    if (j === v || (toks[j] && verbOf(toks[j].w) && !nounOf(toks[j].w))) j++;
    while (toks[j]?.w === 'to' && verbOf(toks[j + 1]?.w ?? '')) j += 2;
    // the main clause's own verb came before the noun: the relative runs to the clause's end (or an "and" that starts another clause)
    let from = h;
    while (from > 0 && !atBoundary(toks[from - 1]) && !CONJ.has(toks[from - 1].w)) from--;
    const mainBefore = toks.slice(from, h).some(isVerbish);
    let end = toks.length;
    for (let k = j; k < toks.length; k++) {
        const t = toks[k];
        if (stop(t)) { end = k; break; }
        // ("who built the city and who ruled it died": a second relative clause starts at the "and", read as one of its own by extractRelatives)
        if (['and', 'or', 'but'].includes(t.w) && ['who', 'which', 'that'].includes(toks[k + 1]?.w) && isVerbish(toks[k + 2])) return k;
        if (CONJ.has(t.w)) {
            const after = toks.slice(k + 1);
            const until = after.findIndex(atBoundary);
            if (mainBefore && (until < 0 ? after : after.slice(0, until)).some(isVerbish)) return k;
            // ("who sold the horse and bought a cow died": a verb right after "and" is the clause's second, the sentence's verb comes later)
            if (!mainBefore && ['and', 'or', 'but'].includes(t.w) && isVerbish(toks[k + 1])) {
                k++;
                while (toks[k + 1] && (AUX.has(toks[k + 1].w) || toks[k + 1].w === 'not')) k++;
                if (verbOf(toks[k + 1]?.w ?? '') && AUX.has(toks[k].w)) k++;
            }
            continue;
        }
        // (a noun after "me", "him", "them" is the thing given them: "who brings me water | will have")
        if (!mainBefore && (AUX.has(t.w) || (verbOf(t.w) && (!nounOf(t.w) || !(inNP(toks[k - 1]?.w) || ['me', 'him', 'us', 'them'].includes(toks[k - 1]?.w)))))) return k;
    }
    // no verb of the main clause found, and it has none before the noun: a noun used as its verb ("the people who live in the city work hard")
    if (!mainBefore) for (let k = j + 1; k < end; k++) if (convertedVerb(toks[k].w) && (nounOf(toks[k - 1].w) || toks[k - 1].proper) && !inNP(toks[k - 1].w)) return k;
    return end;
}

/** The relative clause's own clause, and where its gap is: -> { gap, prep, clause, word, human } or null where it is none. */
function readRelative(w, body, head, prep, missing) {
    body = body.filter((t) => !['.', '!', '?'].includes(t.w));
    if (!body.length || !body.some((t) => isVerbish(t) || convertedVerb(t.w))) return null;
    const plural = !!nounOf(head.w)?.plural;
    const human = ['who', 'whom', 'whose'].includes(w) ? true : w === 'which' ? false : null;
    const gapPron = { w: plural ? 'they' : human ? 'he' : 'it', proper: false };
    // a preposition left at the end ("the house that I live in") belongs to the gap
    let trailing = null;
    if (!prep && body.length > 1 && PREPS[body[body.length - 1].w]) { trailing = body[body.length - 1].w; body = body.slice(0, -1); }
    const timeHead = TIME_NOUNS.has(nounOf(head.w)?.gloss);
    const p = prep || trailing || (w === 'where' ? 'in' : w === 'when' || (w === 'that' && timeHead) ? 'at' : null);
    if (w === 'when' && !timeHead) return null;
    if (w === 'whose') {
        // "whose son died", "whose horse I bought": what it owns is the clause's subject or its object
        const owned = [{ w: plural ? 'their' : 'his', proper: false }, ...body];
        const [np, j] = readNP(owned, 0, missing);
        if (!np) return null;
        const rest = owned.slice(j);
        if (isVerbish(rest[0]) || rest[0]?.w === 'not') return { gap: 'possessor', owned: 'subject', clause: readClause(owned, missing, false), word: w, human: true };
        const c = readClause(rest, missing, false);
        if (!c.verb || c.object || !c.subject) return null;
        c.object = np;
        return { gap: 'possessor', owned: 'object', clause: c, word: w, human: true };
    }
    const subjectGap = !p && (isVerbish(body[0]) || body[0].w === 'not' || ((advOf(body[0].w) || TIME_WORDS.has(body[0].w)) && isVerbish(body[1])));
    if (subjectGap) {
        // "which staged the opening match and was the only ground": a second verb of the same one, after "and", "but" or "or"
        // (or "... and which was presented": the relative word said again)
        const again = (k) => ['which', 'who', 'that'].includes(body[k + 1]?.w) && isVerbish(body[k + 2]);
        const cut = body.findIndex((t, k) => k > 0 && ['and', 'but', 'or'].includes(t.w) && (isVerbish(body[k + 1]) || body[k + 1]?.w === 'not' || again(k)));
        const first = cut > 0 ? body.slice(0, cut) : body;
        const c = readClause([gapPron, ...first], missing, false);
        if (!c.verb) return null;
        const more = [];
        if (cut > 0) {
            const m = readClause([gapPron, ...body.slice(cut + (again(cut) ? 2 : 1))], missing, false);
            if (m.verb) more.push({ link: body[cut].w, clause: m, gap: m.passive ? 'object' : 'subject' });
        }
        // "the city that was built by the king": a passive's subject is the one done to, which readClause has made the object
        return { gap: c.passive ? 'object' : 'subject', clause: c, word: w, human, more };
    }
    const c = readClause(body, missing, false);
    if (!c.verb || !c.subject || c.imperative) return null;
    if (p) return { gap: 'oblique', prep: p, clause: c, word: w, human };
    // the object's place empty: "the horse that I sold"; with an object there, the one given to ("the man whom I gave the bread")
    // (but after a verb that makes or names, the thing there is what the gap was made: "the boy, whom everyone called a fool")
    if (c.object && !c.predicate && !c.recipient && !c.passive && MAKES_INTO.test(c.verbForm ?? '')) { c.predicate = { np: c.object }; c.object = null; return { gap: 'object', clause: c, word: w, human }; }
    if (c.object || c.predicate) return w === 'that' ? null : { gap: 'oblique', prep: 'to', clause: c, word: w, human };
    return { gap: 'object', clause: c, word: w, human };
}

/**
 * Whether the clause (or, `whole`, the sentence) has a finite verb before position h ("was an international tournament | contested by"),
 * not a word a determiner makes a noun of, nor one used as a quality ("the reigning champions").
 */
function finiteIn(toks, h, whole = false) {
    let from = whole ? 0 : h;
    while (from > 0 && !atBoundary(toks[from - 1]) && !CONJ.has(toks[from - 1].w)) from--;
    // (not a verb in -s opening the clause before a preposition, a doing named: "Attempts at a settlement happened over the century")
    for (let k = from; k < h; k++) if (AUX.has(toks[k].w) || (['PST', 'PRS'].includes(verbOf(toks[k].w)?.tense) && !nounOf(toks[k].w) && !DETS.has(toks[k - 1]?.w)
        && !(k === 0 && /[^s]s$/.test(toks[k].w) && !!PREPS[toks[k + 1]?.w]))) return true;
    return false;
}

/**
 * Whether a past form is the participle too ("held", "built", "known", "contested"), so it can stand after its noun as "which was held";
 * not a past only ("went", "came", "saw"), which after a noun is the clause's verb.
 */
/** Participles that say a state ("known as", "situated in"), true when the clause around them is, not something done once. */
const STATE_PARTICIPLES = new Set(['known', 'called', 'named', 'nicknamed', 'situated', 'located', 'considered', 'regarded', 'owned', 'governed', 'ruled', 'bordered',
    'surrounded', 'inhabited', 'populated', 'dominated', 'covered', 'based', 'centred', 'centered', 'headquartered', 'recognised', 'recognized', 'listed', 'ranked', 'linked', 'connected', 'divided']);
const PURE_PAST = new Set(['came', 'became', 'ran', 'overcame']);
function participleForm(w) {
    const irr = IRREGULAR_VERBS[w];
    if (!irr) return /(ed|en|wn|lt)$/.test(w);
    if (irr[1] === 'PRF') return true;
    if (irr[1] !== 'PST' || PURE_PAST.has(w)) return false;
    return !Object.values(IRREGULAR_VERBS).some(([l, t]) => l === irr[0] && t === 'PRF');
}
/**
 * Whether position h is in a phrase said again after a noun, ", the quadrennial tournament | contested by", the sentence's verb before it: the
 * phrase opens after a comma with a determiner, a noun or a name before that comma (not a clause's verb: "when the king died, the soldiers fought").
 */
function inApposition(toks, h) {
    let from = h;
    while (from > 0 && !atBoundary(toks[from - 1]) && !CONJ.has(toks[from - 1].w)) from--;
    const before = toks[from - 2];
    return toks[from - 1]?.w === ',' && DETS.has(toks[from]?.w) && !!before && (before.proper || (!!nounOf(before.w) && !verbOf(before.w))) && finiteIn(toks, from - 1, true);
}
/** Whether an auxiliary comes later in the clause ("teams eliminated at the same stage | are ranked"): the participle before it is no verb of the clause. */
function auxAfter(toks, s) {
    const AUXES = ['is', 'are', 'was', 'were', 'has', 'have', 'had', 'will', 'can', 'could', 'would', 'may', 'might', 'must', 'should', 'shall'];
    let k = s;
    // (past "and" another thing too: "the budget allocated by the federation and the government of Lycroa | was")
    for (; k < toks.length && !atBoundary(toks[k]) && !(CONJ.has(toks[k].w) && !(toks[k].w === 'and' && DETS.has(toks[k + 1]?.w ?? ''))); k++) if (AUXES.includes(toks[k].w)) return true;
    // (or right after the comma that ends the phrase: "The Solana, the trophy commissioned by the association, was presented")
    return toks[k]?.w === ',' && AUXES.includes(toks[k + 1]?.w);
}

/**
 * Whether the clause's own verb comes after a participle's phrase ("the company owned by the government | built the
 * stadium", "the soldiers camped by the river | ate"): a preposition at `s`, its noun phrase, then a verb in the past
 * or the present that is no noun. Then the participle before it is no verb of the clause.
 */
function verbAfterPhrase(toks, s) {
    if (!PREPS[toks[s]?.w]) return false;
    const [np, j] = readNP(toks, s + 1, new Set());
    const v = np && toks[j] && !atBoundary(toks[j]) ? verbOf(toks[j].w) : null;
    if (!v || !['PST', 'PRS'].includes(v.tense) || nounOf(toks[j].w) || AUX.has(toks[j].w)) return false;
    // (followed by what a verb takes, a thing, a quality or the end: not by a preposition, as a participle of its own is,
    // "the electricity generated in 1764", "companies existed under lease", nor by an adverb and one, "settled only after")
    const next = toks[j + 1];
    return !next || atBoundary(next) || (!PREPS[next.w] && !(advOf(next.w) && PREPS[toks[j + 2]?.w ?? '']) && !CONJ.has(next.w));
}

/** Take each relative clause out of the sentence and hang it on its noun. */
const SUBJECT_PRONOUNS = new Set(['i', 'you', 'he', 'she', 'we', 'they']);
function extractRelatives(toks, missing) {
    for (let r = 1; r < toks.length; r++) {
        const w = toks[r].w;
        // "the man I saw", "the day we met": a relative clause with no word to say it is one
        // (not after a phrase opening the sentence, its noun the last word before them: "In the morning he thanked her")
        const zero = SUBJECT_PRONOUNS.has(w) && isVerbish(toks[r + 1]) && !(!!PREPS[toks[0]?.w] && !toks.slice(1, r).some((t) => (isVerbish(t) && !nounOf(t.w)) || t.w === ','));
        // "the army, led by the king, crossed", "the temple, built in 800, is old": a participle between commas, "which was led..."
        const vw = verbOf(w);
        const participle = !zero && !REL_WORDS.has(w) && toks[r - 1].w === ',' && !!vw && ['PST', 'PRF'].includes(vw.tense) && !AUX.has(w);
        // "an international tournament contested by the national teams", "the last edition contested for eight years": a participle right after its noun,
        // a preposition after it and the clause's own verb before (not "the soldiers fought by the river", where it is the clause's verb)
        // "a village called Bero lies on the coast", "there is a river called the Amu": a name given after its noun is "which is called Bero",
        // the clause's own verb before it or after the name (not "the king called Verusa to war", where "called" is that verb)
        // (with the kind of thing after a name the article opens: "called the Machiis desert")
        const nameEnd = (k) => { const the = toks[k]?.w === 'the' && !!toks[k + 1]?.proper; if (the) k++; if (!toks[k]?.proper) return -1; while (toks[k]?.proper) k++; if (the && nounOf(toks[k]?.w ?? '') && !PREPS[toks[k].w]) k++; return k; };
        const naming = !zero && !participle && ['called', 'named', 'nicknamed'].includes(w) && nameEnd(r + 1) > 0 && !!nounOf(toks[r - 1].w) && !PRONOUNS[toks[r - 1].w] && !toks[r - 1].proper
            && (finiteIn(toks, r - 1) || isVerbish(toks[nameEnd(r + 1)]) || auxAfter(toks, nameEnd(r + 1)));
        const reduced = naming || (!zero && !participle && !REL_WORDS.has(w) && !!vw && ['PST', 'PRF'].includes(vw.tense) && participleForm(w) && !AUX.has(w)
            && (!!PREPS[toks[r + 1]?.w] || ['is', 'are', 'was', 'were'].includes(toks[r + 1]?.w) || (['only', 'later', 'first', 'then'].includes(toks[r + 1]?.w) && !!PREPS[toks[r + 2]?.w]))
            && (toks[r - 1].proper || (!!nounOf(toks[r - 1].w) && !PRONOUNS[toks[r - 1].w])) && (finiteIn(toks, r - 1) || auxAfter(toks, r + 1) || inApposition(toks, r - 1) || (!toks[r - 1].proper && verbAfterPhrase(toks, r + 1))));
        // "the rules governing the game were changed", "the regulations governing late replacement were administered": a doing in -ing
        // right after its noun, with what it governs and the clause's own verb to come, is "which govern" (not "a replacement rotating
        // trophy", the -ing a quality before its noun; nor a verb's own -ing, "were governing")
        const ingReduced = !zero && !participle && !reduced && /ing$/.test(w) && vw?.tense === 'PROG' && !AUX.has(toks[r - 2]?.w ?? '')
            && !!nounOf(toks[r - 1].w) && !PRONOUNS[toks[r - 1].w] && !toks[r - 1].proper && !AUX.has(toks[r + 1]?.w ?? '')
            && (((DETS.has(toks[r + 1]?.w) || !!toks[r + 1]?.proper || (!!adjOf(toks[r + 1]?.w ?? '') && !nounOf(toks[r + 1].w) && !!nounOf(toks[r + 2]?.w ?? '')))
            && auxAfter(toks, r + 1))
                // (or after the clause's own verb, a preposition next: "it is a desert spanning across Quia", not a time, "spent years fighting")
                // (nor "the second penalty kicking in history", a shoot-out, the -ing the end of the noun)
                || (!!PREPS[toks[r + 1]?.w] && toks[r + 1].w !== 'of' && !TIME_NOUNS.has(nounOf(toks[r - 1].w)?.gloss) && toks[r - 1].w !== 'penalty' && finiteIn(toks, r - 1)));
        if ((!REL_WORDS.has(w) && !zero && !participle && !reduced && !ingReduced) || (toks[r].proper && !zero)) continue;
        // "the cup, which had been awarded since 1668 and which was presented to the winners": a second one on the same noun, after "and"
        if (['who', 'which', 'that'].includes(w) && ['and', 'but', 'or'].includes(toks[r - 1]?.w) && toks[r - 2]?.rel) {
            const owner = toks[r - 2];
            let end = relativeEnd(toks, r + 1, r - 2);
            if (end < 0) end = toks.length;
            const lacking = new Set();
            const rel2 = readRelative(w, toks.slice(r + 1, end), owner, null, lacking);
            if (rel2 && ['subject', 'object'].includes(rel2.gap)) {
                for (const m of lacking) missing.add(m);
                toks[r - 2] = { ...owner, rel: { ...owner.rel, more: [...(owner.rel.more || []), { link: toks[r - 1].w, clause: rel2.clause, gap: rel2.gap }] } };
                toks.splice(r - 1, end - r + 1);
                r = r - 2;
                continue;
            }
        }
        // "the house in which I live": the preposition goes with the gap
        const prep = !zero && PREPS[toks[r - 1].w] && ['which', 'whom'].includes(w) ? toks[r - 1].w : null;
        // (", in which ...": the comma before the preposition makes it one between commas too)
        const comma = !zero && (prep ? toks[r - 2]?.w === ',' : toks[r - 1].w === ',');
        const h = r - 1 - (prep ? 1 : 0) - (comma ? 1 : 0);
        const head = toks[h];
        // (or "the first", "the last", "the only": "the first for which the cup was played")
        // (or a superlative or a kind of people after "the": "the youngest, whom everyone called a fool", "the poor, who")
        const standing = ((ORDINALS[head?.w] || ['last', 'only', 'same'].includes(head?.w) || degreeOf(head?.w ?? '')?.degree === 'most' || PEOPLE_ADJS.has(adjOf(head?.w ?? ''))) && toks[h - 1]?.w === 'the') || head?.w === 'final';
        // (and a word English has no meaning for after a determiner or a quality: "a bicameral legislature that is called the National Diet")
        const unknownNoun = /^[a-z][a-z-]*$/.test(head?.w ?? '') && !englishWord(head.w) && !!toks[h - 1] && (DETS.has(toks[h - 1].w) || !!adjOf(toks[h - 1].w) || !!nounOf(toks[h - 1].w) || (/^[a-z]+$/.test(toks[h - 1].w) && !englishWord(toks[h - 1].w)));
        // (or a doing in -ing after its article or quality: "decided by a penalty kicking, in which Verusa prevailed")
        const doingHead = /ing$/.test(head?.w ?? '') && !!convertedNoun(head.w) && !!toks[h - 1] && (DETS.has(toks[h - 1].w) || !!nounOf(toks[h - 1].w) || !!adjOf(toks[h - 1].w));
        // (or "someone", "something", "nothing": "anyone who steals will be punished")
        const someHead = ['someone', 'something', 'nothing'].includes(head?.w);
        if (!head || !(head.proper || standing || unknownNoun || doingHead || someHead || (nounOf(head.w) && !PRONOUNS[head.w] && !TIME_WORDS.has(head.w) && !numberGlosses(head.w)))) continue;
        if ((w === 'that' || zero) && (CONTENT_NOUNS.has(head.w) || tellBefore(toks, h))) continue;
        // (one with no word to open it runs to the clause's end, a conjunction or another verb)
        // (an auxiliary ends it though a noun too: "the material contained in the warheads can then be recycled")
        // (not a participle that is a quality after its article: "rising from a stylised coastal landscape")
        let stop = naming ? nameEnd(r + 1) : reduced || ingReduced ? toks.findIndex((t, k) => k > r && (atBoundary(t) || CONJ.has(t.w) || (isVerbish(t) && !PREPS[t.w] && (!nounOf(t.w) || AUX.has(t.w))
            && !(['the', 'a', 'an', 'its', 'their', 'his', 'her', 'our', 'my', 'your'].includes(toks[k - 1].w) && ['PST', 'PRF', 'PROG'].includes(verbOf(t.w)?.tense) && !AUX.has(t.w)))))
            : comma ? toks.findIndex((t, k) => k > r && atBoundary(t)) : relativeEnd(toks, zero ? r : r + 1, h);
        if (stop < 0) stop = toks.length;
        // ("the budget allocated by the federation and the federal government of Lycroa was 760 million": "and" another of its doers,
        // the clause's own auxiliary straight after)
        if (reduced && toks[stop]?.w === 'and' && toks.slice(r, stop).some((t) => t.w === 'by') && DETS.has(toks[stop + 1]?.w ?? '')) {
            const [pair, j2] = readNP(toks, stop + 1, new Set());
            if (pair && AUX.has(toks[j2]?.w ?? '')) stop = j2;
        }
        // (one between commas with a list in it runs on to the comma before the sentence's verb: "four of the venues, which had the Estadio
        // Mantraal, the Vairana Arena and the Lurimah Field, were built", ", comprising Dy Sports Complex, Ezrum Coliseum and ..., were")
        if ((comma || ((reduced || ingReduced || participle) && toks[r - 1]?.w === ',')) && toks[stop]?.w === ',' && toks[stop + 1] && !isVerbish(toks[stop + 1])) {
            let k = stop;
            while (toks[k]?.w === ',' && toks[k + 1] && !isVerbish(toks[k + 1])) { const n = toks.findIndex((t, k2) => k2 > k && atBoundary(t)); if (n < 0) break; k = n; }
            const span = toks.slice(stop + 1, k);
            // (each part between its commas a thing: no phrase on a preposition, no "while", no verb)
            const things = span.every((t, q) => (!CONJ.has(t.w) || ['and', 'or'].includes(t.w)) && !(PREPS[t.w] && (q === 0 || span[q - 1].w === ',')) && !['who', 'whom', 'whose', 'which', 'that'].includes(t.w));
            // (its commas the list's "and")
            // (or, for one marked by its word, to the sentence's end: ", which serves as the hub for its political, cultural, and economic activities.")
            const toEnd = comma && ['which', 'who', 'whom', 'whose'].includes(w) && (!toks[k] || ['.', '!', '?'].includes(toks[k].w));
            if (((toks[k]?.w === ',' && isVerbish(toks[k + 1])) || toEnd) && things && span.some((t) => t.w === 'and') && !span.some((t) => isVerbish(t) && !nounOf(t.w) && !t.proper)) {
                // (a comma before the list's own "and" goes: "cultural, and economic")
                for (let q = k - 1; q >= stop; q--) if (toks[q].w === ',') { if (['and', 'or'].includes(toks[q + 1]?.w)) { toks.splice(q, 1); k--; } else toks[q] = { w: 'and', proper: false }; }
                stop = k;
            }
        }
        // (the words it lacks counted only once it is taken as one)
        const lacking = new Set();
        // (or at the sentence's end, after its verb: "a trophy, the Wulfen, commissioned by the federation.")
        // (a finite verb before it, not one used as a quality: "the reigning champions Verusa, winners of the cup, qualified" has its verb still to come)
        const atEnd = (!toks[stop] || ['.', '!', '?', ';'].includes(toks[stop].w)) && finiteIn(toks, h, true);
        if (participle && !((toks[stop]?.w === ',' && isVerbish(toks[stop + 1])) || atEnd)) continue;
        // (the doing in -ing as the time of the clause around it: "were changed", which governed; "are", which govern)
        // (or before it, where none follows: "It was a river flowing into the sea")
        const ingAux = () => (['was', 'were', 'had'].includes((toks.slice(stop).find((t) => AUX.has(t.w)) ?? toks.slice(0, r).reverse().find((t) => AUX.has(t.w)))?.w) ? 'was' : 'is');
        // ("The Dyrswo Desert, also known as the Dyrswo Steppe, is": a participle that says a state, not a happening, holds when its clause does)
        const stateAux = () => (STATE_PARTICIPLES.has(w) ? ingAux() : 'was');
        const rel = ingReduced ? readRelative('which', [{ w: ingAux(), proper: false }, ...toks.slice(r, stop)], head, null, lacking)
            : participle || reduced ? readRelative('which', [{ w: stateAux(), proper: false }, ...toks.slice(r, stop)], head, null, lacking)
            : readRelative(zero ? 'that' : w, toks.slice(zero ? r : r + 1, stop), head, prep, lacking);
        if (!rel) continue;
        // with no word to mark it, only where its own clause keeps a verb ("in the morning we eat", "one day he went" are no relative clauses)
        if (zero) {
            let from = h, to = stop;
            while (from > 0 && !atBoundary(toks[from - 1]) && !CONJ.has(toks[from - 1].w)) from--;
            while (to < toks.length && !atBoundary(toks[to]) && !CONJ.has(toks[to].w)) to++;
            if (![...toks.slice(from, h + 1), ...toks.slice(stop, to)].some(isVerbish)) continue;
            if (TIME_NOUNS.has(nounOf(head.w)?.gloss) && toks[h - 1]?.w !== 'the') continue;
        }
        for (const m of lacking) missing.add(m);
        rel.restrictive = !comma;
        // (a second on a noun that has one already is said with it, "and": "a trophy rising from a coastal landscape, framed by seven bands")
        toks[h] = head.rel && (participle || naming) && ['subject', 'object'].includes(rel.gap) ? { ...head, rel: { ...head.rel, more: [...(head.rel.more || []), { link: 'and', clause: rel.clause, gap: rel.gap }] } } : { ...head, rel };
        // (the closing comma goes with it; the opening one, before a preposition too)
        const to = comma && toks[stop]?.w === ',' ? stop + 1 : stop;
        toks.splice(h + 1, to - h - 1);
        r = h;
    }
    return toks;
}

/**
 * "Borshavi, the capital of Ukhdari, lies on the coast": a noun phrase
 * between commas after a name or a noun, with the verb after it, is the
 * same thing said again (np.appos), said beside it.
 */
function extractAppositions(toks, missing) {
    for (let k = 1; k < toks.length - 2; k++) {
        if (toks[k].w !== ',') continue;
        const head = toks[k - 1];
        if (!(head.proper || (nounOf(head.w) && !PRONOUNS[head.w]))) continue;
        const lacking = new Set();
        // ("The Lunava National Stadium, in the host capital Lunava, was": a phrase between commas, the verb after it, said on the noun)
        if (PREPS[toks[k + 1]?.w] && toks[k + 1].w !== 'of') {
            let [pp, j2] = readNP(toks, k + 2, lacking);
            // (with a name said again within it: ", including the nation's capital, Shabiran, are")
            if (pp && toks[j2]?.w === ',' && toks[j2 + 1]?.name && toks[j2 + 2]?.w === ',' && isVerbish(toks[j2 + 3])) { pp.appos = { det: null, num: null, quant: null, adjs: [], head: null, pron: null, possessor: null, plural: false, and: null, proper: toks[j2 + 1].w }; j2 += 2; }
            // (only on a subject before its verb, and not before an -ing: "was 5.91 billion, against costs of 4.05 billion, yielding a surplus")
            if (pp && (pp.head || pp.proper) && toks[j2]?.w === ',' && isVerbish(toks[j2 + 1]) && !/ing$/.test(toks[j2 + 1].w) && !toks.slice(0, k).some(isVerbish)) {
                toks[k - 1] = { ...head, ppAside: { prep: toks[k + 1].w, np: pp } };
                toks.splice(k, j2 + 1 - k);
                for (const m of lacking) missing.add(m);
                continue;
            }
        }
        // ("The wolves, hungry and cold, came down": qualities between commas on the subject, said as its qualities)
        if (!!adjOf(toks[k + 1]?.w ?? '') && !verbOf(toks[k + 1].w) && !toks.slice(0, k).some(isVerbish)) {
            let q = k + 1;
            const qualities = [];
            const quality1 = (t) => !!t && !!adjOf(t.w) && !verbOf(t.w);
            while (toks[q] && (quality1(toks[q]) || (['and', 'or', 'but'].includes(toks[q].w) && qualities.length) || (toks[q].w === ',' && qualities.length && quality1(toks[q + 1])))) { if (quality1(toks[q])) qualities.push(toks[q]); q++; }
            if (toks[q]?.w === ',' && isVerbish(toks[q + 1])) { toks.splice(k, q + 1 - k); toks.splice(k - 1, 0, ...qualities); k += qualities.length - 1; continue; }
        }
        // (", or the Federal Estijan Republic,": another name for it, after "or")
        const orName = toks[k + 1]?.w === 'or' && DETS.has(toks[k + 2]?.w) ? 1 : 0;
        // (", formerly a soldier,": what it was, said again with "former")
        // (", now a general,": what it is now, said again)
        const once = !orName && ['formerly', 'previously', 'once', 'originally', 'now'].includes(toks[k + 1]?.w) && DETS.has(toks[k + 2]?.w) ? 1 : 0;
        let [np, j] = readNP(toks, k + 1 + orName + once, lacking);
        if (np && once && toks[k + 1].w !== 'now') np.adjs = [adjOf('former') ?? 'former', ...np.adjs];
        // (a list said again: "the venues, Birska Memorial Stadium, Fryokar City Stadium and Komiros Field, were built")
        // (only after a plural noun: after a name, "A, B, C and D, were", the commas are the list's own)
        for (let tail = np; np && !head.proper && !!nounOf(head.w)?.plural && toks[j]?.w === ',' && toks[j + 1] && !isVerbish(toks[j + 1]);) {
            const [more, j2] = readNP(toks, j + 1, lacking);
            if (!more || !(more.head || more.proper)) break;
            while (tail.and) tail = tail.and;
            tail.and = more; j = j2;
        }
        // (or at the sentence's end, after its verb: "... by Halvor Marzeti, his fourth goal of the tournament.")
        // (after a name, with phrases of its own to the end: "the capital of Etirha, an Atirhan economy and the sixth-largest national
        // economy by nominal GDP in the world.")
        const pps = [];
        if (np && head.proper && (np.det || np.possessor) && !toks.slice(k + 1, j).some((t) => /ing$/.test(t.w) && verbOf(t.w)?.tense === 'PROG')) {
            let jj = j;
            while (toks[jj] && PREPS[toks[jj].w] && toks[jj].w !== 'to') { const [pp, j3] = readNP(toks, jj + 1, lacking); if (!pp) break; pps.push({ prep: toks[jj].w, np: pp }); jj = j3; }
            if (pps.length && (!toks[jj] || ['.', '!', '?'].includes(toks[jj].w))) j = jj; else pps.length = 0;
        }
        const last = (!toks[j] || ['.', '!', '?'].includes(toks[j].w)) && toks.slice(0, k).some(isVerbish);
        // (names after a name, "the famous Iuntega archipelago, Espirm and Malumil,", are the list going on, not the first said again)
        // (in a list a word opened: "including", "such as"; not "the two qualifiers from Group C, Lycroa and Eldjo,", the two said again)
        const listOpened = (() => { for (let q = k - 1; q >= 0 && toks[q].w !== ','; q--) if (['with', 'like', 'include', 'includes', 'included'].includes(toks[q].w)) return true; return false; })();
        if (np && listOpened && (head.proper || (!!nounOf(head.w) && !!toks[k - 2]?.proper)) && np.proper && !np.det && !!np.and) continue;
        if (!np || np.pron || !(np.head || np.proper) || !(np.det || np.proper || np.possessor || np.label) || (last && !np.det && !np.possessor && !!np.and) || !((toks[j]?.w === ',' && isVerbish(toks[j + 1])) || last)) continue;
        if (pps.length) {
            let tail = np; while (tail.and) tail = tail.and;
            tail.pp = pps[0]; for (let q = 1; q < pps.length; q++) pps[q - 1].np.pp ??= pps[q];
        }
        toks[k - 1] = { ...head, appos: np };
        toks.splice(k, (last ? j : j + 1) - k);
        for (const m of lacking) missing.add(m);
    }
    return toks;
}

/** English words that begin a place's name, before the name itself ("United Delet", "New Ayre", "Port Kahina", "North Raverian"). */
const NAME_LEADS = new Set(['united', 'new', 'north', 'south', 'east', 'west', 'northern', 'southern', 'eastern', 'western', 'upper', 'lower', 'great', 'greater',
    'grand', 'old', 'saint', 'st', 'port', 'mount', 'lake', 'cape', 'fort', 'san', 'santa', 'house']);
/** The kinds of place and body English names with a word after the name ("the Lurimah Field", "the Zoekal Desert", "the FLLA Council"). */
const NAME_KINDS = new Set(['arena', 'stadium', 'field', 'park', 'ground', 'grounds', 'complex', 'coliseum', 'hall', 'palace', 'square', 'street', 'road', 'avenue', 'bridge',
    'gate', 'tower', 'castle', 'fortress', 'cathedral', 'church', 'temple', 'shrine', 'monastery', 'abbey', 'university', 'college', 'school', 'academy', 'library', 'museum',
    'theatre', 'hospital', 'airport', 'station', 'harbour', 'bay', 'gulf', 'sea', 'ocean', 'strait', 'channel', 'lake', 'river', 'falls', 'mountains', 'mountain', 'hills',
    'hill', 'range', 'plateau', 'plain', 'plains', 'valley', 'desert', 'forest', 'island', 'islands', 'peninsula', 'coast', 'delta', 'basin', 'canal', 'dam', 'federation',
    'confederation', 'union', 'league', 'council', 'committee', 'assembly', 'parliament', 'party', 'army', 'navy', 'company', 'bank', 'republic', 'kingdom', 'empire',
    'cup', 'trophy', 'award', 'prize', 'games', 'championship', 'tournament', 'treaty', 'war', 'revolution', 'dynasty', 'province', 'region', 'state', 'county',
    'district', 'city', 'town', 'village', 'centre', 'market', 'garden', 'gardens', 'wall', 'mine', 'port', 'reef', 'marsh', 'swamp', 'glacier', 'volcano', 'canyon', 'group']);
/** Measures written as the world writes them, kept as written (the languages have no word of their own for a kilometre). */
const UNITS = new Set(['tonne', 'tonnes', 'tons', 'mm', 'cm', 'km', 'km2', 'kilometre', 'kilometres', 'kilometer', 'kilometers', 'mi', 'mile', 'miles', 'sq', 'metre', 'metres', 'meter', 'meters', 'hectare', 'hectares', 'km²', 'm²']);
/** Titles and parts a person or a side holds, said before the name ("the hosts Lycroa", "forward Halvor Marzeti"). */
const ROLE_WORDS = new Set(['host', 'hosts', 'holder', 'holders', 'champion', 'champions', 'winner', 'winners', 'forward', 'midfielder', 'defender', 'goalkeeper', 'captain', 'striker', 'winger',
    'player', 'coach', 'manager', 'secretary', 'capital', 'city', 'town', 'port', 'name', 'term', 'word', 'title', 'river', 'island', 'province', 'ship',
    'king', 'queen', 'emperor', 'empress', 'prince', 'princess', 'president', 'chancellor', 'minister', 'general', 'admiral', 'vocalist', 'singer', 'poet', 'composer', 'architect', 'sculptor']);
/** A quality before a noun: an adjective, or a word English has no meaning for ("political", "forested"). */
const quality = (t) => !!t && /^[a-z]+$/.test(t.w) && (!!adjOf(t.w) || !englishWord(t.w)) && !CONJ.has(t.w) && !DETS.has(t.w);
/** Whether qualities from k run on to a noun ("economic | instability", "forested | hills"); a word with no meaning last may be the noun. */
function nounAhead(toks, k) {
    let j = k;
    while (toks[j] && (quality(toks[j]) || (['and', 'or', 'but'].includes(toks[j].w) && quality(toks[j + 1]))) && !nounOf(toks[j].w)) j++;
    return (!!toks[j] && !!nounOf(toks[j].w)) || (j > k && !englishWord(toks[j - 1].w));
}
/** Words that say how near a number is ("over 62 million", "about 3,000"), and the word the languages say it with. */
const APPROX = dict({ over: 'more', under: 'less', about: 'almost', around: 'almost', approximately: 'almost', roughly: 'almost', nearly: 'nearly', almost: 'almost' });
/** How many words at k say how near the number after them is: one ("over"), two ("more than"), or none. */
function approxAt(toks, k) {
    const num = (t) => !!t && (!!numberGlosses(t.w) || !!t.decimal);
    // (not a year: "about 1700 the king died", "over 1700" with no noun after it)
    const year = (k2) => /^\d{4}$/.test(toks[k2]?.w ?? '') && !toks[k2].grouped && !nounOf(toks[k2 + 1]?.w ?? '') && !numberGlosses(toks[k2 + 1]?.w ?? '');
    if (APPROX[toks[k]?.w] && num(toks[k + 1]) && !year(k + 1)) return 1;
    if (['more', 'less', 'fewer'].includes(toks[k]?.w) && toks[k + 1]?.w === 'than' && num(toks[k + 2])) return 2;
    return 0;
}
/** One noun phrase, from position i: -> [np, next index]. */
function readNP(toks, i, missing, { compound = true, objectAt = false } = {}) {
    const start = i;
    const np = { det: null, num: null, quant: null, adjs: [], head: null, pron: null, possessor: null, plural: false, and: null, proper: null };
    let any = false;
    for (; i < toks.length; i++) {
        const { w, proper } = toks[i];
        // ("the throne of Easuhura, while Lycroa was regaining": "while" after a name opens a clause, no noun of time)
        if (w === 'while' && (np.proper || np.head) && !np.det) break;
        // ("Espirm and Malumil lie in the northwest": "lie" after a name, before where, is the verb, the place where they lie)
        if (['lie', 'lies'].includes(w) && np.proper && !np.head && !!PREPS[toks[i + 1]?.w]) break;
        // (a name after a dropped comma starts a phrase of its own once this one has its noun or number: "Despite having one of the
        // highest levels, Easuhura has")
        if (toks[i].afterComma && (toks[i].name || toks[i].proper) && (np.head || np.num || np.possessor || np.dem || np.pron)) break;
        // a determiner after the head starts the next noun phrase ("gave the child a knife")
        if (w === 'the' || w === 'a' || w === 'an') {
            if (np.head || np.pron || np.proper || np.unknown || np.figure != null) break;
            np.det = w === 'the' ? 'def' : 'indef'; any = true; continue;
        }
        if ((w === 'this' || w === 'that' || w === 'these' || w === 'those') && !np.head) { np.dem = w === 'this' || w === 'these' ? 'this' : 'that'; if (w === 'these' || w === 'those') np.plural = true; any = true; continue; }
        // "the first king", "the fifth day": an ordinal, the language's own where it has one, else its number standing by the noun
        if (ORDINALS[w] && !np.head && toks[i + 1] && (nounOf(toks[i + 1].w) || adjOf(toks[i + 1].w) || QUANT[toks[i + 1].w])) { np.adjs.push(ORDINALS[w]); any = true; continue; }
        // ("she was the first", "the first for which the cup was played": the ordinal standing for what it counts)
        if (ORDINALS[w] && (np.det || np.possessor) && !np.head) { np.adjs.push(ORDINALS[w]); if (toks[i].rel) np.rel = toks[i].rel; any = true; continue; }
        // "the only title", "its only win": the single one (not "only" the adverb, which the clause takes)
        if (w === 'only' && (np.det || np.possessor) && !np.head && toks[i + 1] && (nounOf(toks[i + 1].w) || adjOf(toks[i + 1].w) || QUANT[toks[i + 1].w] || !englishWord(toks[i + 1].w))) { np.adjs.push(adjOf('single') ?? 'single'); any = true; continue; }
        // "the final", "in the final": the last match
        // (not before a name: "in the final Arten beat Emara")
        if (w === 'final' && (np.det || np.quant) && !np.head && !(toks[i + 1] && !toks[i + 1].name && (nounOf(toks[i + 1].w) || adjOf(toks[i + 1].w) || (verbOf(toks[i + 1].w)?.tense === 'PRS' && !/s$/.test(toks[i + 1].w) && !AUX.has(toks[i + 1].w))))) { np.adjs.push(adjOf('last') ?? 'last'); np.head = 'match (game)'; if (toks[i].rel) np.rel = toks[i].rel; any = true; continue; }
        // "nothing", "something", "someone": its own word where the lexicon has one, else "some person"
        if (['nothing', 'something', 'someone'].includes(w) && !np.head && !np.pron) { if (w === 'someone') { np.quant ??= 'some'; np.head = 'person'; } else np.head = w; if (toks[i].rel) np.rel = toks[i].rel; any = true; continue; }
        // "the top two teams", "the bottom two": where they stand, a quality before the number
        if (['top', 'bottom'].includes(w) && !np.head && numberGlosses(toks[i + 1]?.w ?? '') && nounOf(w)) { np.adjs.push(nounOf(w).gloss); any = true; continue; }
        // "a population of over 62 million", "about 3,000", "more than 300": how near the number is, a word before it
        const near = approxAt(toks, i);
        if (near && !np.head && !np.num) { np.approx = APPROX[w] ?? (w === 'more' ? 'more' : 'less'); i += near - 1; any = true; continue; }
        // "the 85th largest nation", "the 15th century", "in the 34th minute": a figure's ordinal, the first three as their words, the rest
        // their number standing by the noun, as "fifth" does (ORDINALS)
        if (toks[i].ordinal && !np.head) { np.adjs.push(...({ 1: ['first'], 2: ['second (ordinal)'], 3: ['third'] })[w] ?? numberGlosses(w)); any = true; continue; }
        const ng = numberGlosses(w);
        if (ng && !np.head) {
            if (toks[i].grouped) np.grouped = true;
            // "three million", "two hundred": a multiplier after a number joins it
            np.numParts = np.numParts && ['hundred', 'thousand', 'million', 'billion', 'trillion'].includes(ng[0]) ? [...np.numParts, ...ng] : ng;
            np.num = np.numParts.join(' '); np.figure = /^\d+$/.test(w) ? +w : null; any = true;
            // ("the 1660 edition": a year after "the", before its noun, counts nothing; the noun says its own number)
            np.yearLike = np.det === 'def' && np.figure >= 1000 && np.figure < 2100 && !toks[i].grouped && !np.quant && !np.adjs.length;
            if (np.num !== 'one' && !np.yearLike) np.plural = true;
            // ("two of the men", "one of the largest cities": the number out of what follows, said as its owner, the partitive genitive of Latin and Russian)
            if (toks[i + 1]?.w === 'of' && (DETS.has(toks[i + 2]?.w) || PRONOUNS[toks[i + 2]?.w])) {
                const [whole, j] = readNP(toks, i + 2, missing);
                // (the verb after it is the clause's, though a noun too: "five of the ten largest cities lie in the basin")
                if (whole) { np.possessor = whole; i = j - 1; if (isVerbish(toks[j])) { i = j; break; } }
            }
            continue;
        }
        // a month (markMonths), as the calendar names it: "in June", "11 June 1760" (the number before it its day, the one after its year)
        const mo = /^month (\d+)$/.exec(w);
        if (mo && !np.head && !np.pron) {
            np.head = 'moon'; np.month = +mo[1]; any = true;
            if (np.num) { np.day = np.numParts; np.num = null; np.numParts = null; np.plural = false; }
            const yr = numberGlosses(toks[i + 1]?.w ?? '');
            if (yr && /^\d+$/.test(toks[i + 1].w)) { np.year = yr; i++; }
            continue;
        }
        // ("no" is "none of" before what it counts; else it is the answer "No")
        if (QUANT[w] && !np.head && !(w === 'no' && !any && !noCounts(toks, i))) {
            // "the second half": half as a thing, after "the" or a quality
            if (w === 'half' && (np.det || np.adjs.length) && !np.quant) { np.head = 'half'; any = true; continue; }
            np.quant = QUANT[w]; any = true;
            // "each of the soldiers", "some of them": the quantity of what follows
            if (toks[i + 1]?.w === 'of') { i++; np.quantOf = true; }
            continue;
        }
        if (PRONOUNS[w] && !np.head && !np.pron) {
            const [gloss, person, kind] = PRONOUNS[w];
            if (kind === 'poss' || (kind === 'objposs' && toks[i + 1] && (nounOf(toks[i + 1].w) || adjOf(toks[i + 1].w)))) { np.possessor = { pron: { gloss, person } }; any = true; continue; }
            if (any && !np.quantOf) break;
            np.pron = { gloss, person };
            any = true; i += 1;
            break;
        }
        if (w === '\'s' && (np.head || np.proper)) {
            // "the man's house": what came so far is the possessor
            const owner = { ...np };
            Object.assign(np, { det: null, num: null, quant: null, adjs: [], head: null, pron: null, possessor: owner, plural: false, proper: null });
            continue;
        }
        // ("In 1765 Acetoa had...": a year standing alone ends before a name, but for the calendar's own era, "1765 AFA")
        if (toks[i].name && np.figure >= 1000 && np.figure < 10000 && !np.grouped && !np.det && !np.head && !['afa', 'bfa'].includes(w) && !UNITS.has(w.split(' ')[0])) break;
        if (toks[i].name && !np.head && !np.pron && !np.proper) {
            np.proper = w; any = true; if (toks[i].rel) np.rel = toks[i].rel; if (toks[i].appos) np.appos = toks[i].appos; if (toks[i].ppAside) np.pp ??= toks[i].ppAside;
            // ("the Ravohni Sports Park": the park named Ravohni, "sports" a quality of it)
            if (toks[i].kinds) {
                const ks = toks[i].kinds, last = nounOf(ks[ks.length - 1]);
                for (const x of ks.slice(0, -1)) np.adjs.push(nounOf(x)?.gloss ?? adjOf(x) ?? verbOf(x).gloss);
                np.head = last.gloss; if (last.plural) np.plural = true;
                // (and a noun after them that ends the phrase, "the FLLA Council meeting of 18 March": the meeting, the council a quality of it)
                const endsAt = (t) => atBoundary(t) || AUX.has(t.w) || !!PREPS[t.w] || CONJ.has(t.w) || isVerbish(t);
                while (toks[i + 1] && !toks[i + 1].proper && nounOf(toks[i + 1].w) && !PRONOUNS[toks[i + 1].w] && !AUX.has(toks[i + 1].w)
                    && !(verbOf(toks[i + 1].w) && /(s|ed)$/.test(toks[i + 1].w) && !nounOf(toks[i + 1].w).plural) && endsAt(toks[i + 2])) {
                    const nn = nounOf(toks[++i].w);
                    np.adjs.push(np.head); np.head = nn.gloss; np.plural = nn.plural;
                }
            }
            continue;
        }
        // "the hosts Lycroa", "Lycroan forward Halvor Marzeti": a name after the title or part it holds, the name with its kind (a name before them, whose it is)
        // (or a doer's noun, "the explorer Breturside", "broadcaster Pelai Mwenza")
        if ((ROLE_WORDS.has(w) || (/(?:er|or|ist)$/.test(w) && !!nounOf(w) && !verbOf(w))) && toks[i + 1]?.name && !np.pron && !(np.head && np.proper)) {
            // (a noun before it is a quality of the part: "the home forward Joren Khaldari")
            if (np.head) { np.adjs.push(np.head); np.head = null; }
            const n = nounOf(w);
            np.head = n?.gloss ?? 'player (sport)'; if (n?.plural) np.plural = true;
            if (np.proper) np.possessor ??= { proper: np.proper, adjs: [] };
            i++; np.proper = toks[i].w; if (toks[i].rel) np.rel = toks[i].rel; if (toks[i].appos) np.appos = toks[i].appos; if (toks[i].ppAside) np.pp ??= toks[i].ppAside; any = true; continue;
        }
        // "the opening match", "the remaining fixtures", "the entered teams": a participle before a noun is a quality of it, said with its verb
        // (after a name too, "the MAFVL qualifying tournament"; an -ing English also makes a noun of, before a noun)
        // "a standard of living", "without conceding a goal": a doing in -ing opening a phrase after a preposition is the doing
        // (not before a noun it is a quality of: "of hosting rights", "in shipping containers")
        // (or as a verb's object before a comma or "and": "include mining, tourism and services")
        if (i === start && (!!PREPS[toks[i - 1]?.w] || (objectAt && [',', 'and', 'or'].includes(toks[i + 1]?.w))) && verbOf(w)?.tense === 'PROG' && !nounOf(w) && !nounOf(toks[i + 1]?.w ?? '') && convertedNoun(w)) { np.head = convertedNoun(w); any = true; continue; }
        // ("Attempts at reform failed", "calls for change": a bare verb alone after a preposition, but "to", is the doing)
        // (not after one that opens a clause too: "in the days before surrender was reduced")
        if (i === start && !!PREPS[toks[i - 1]?.w] && !['to', 'than', 'as', 'like'].includes(toks[i - 1].w) && !CONJ.has(toks[i - 1].w) && verbOf(w)?.tense === 'PRS' && !/s$/.test(w) && !nounOf(w) && !adjOf(w) && !PRONOUNS[w] && !AUX.has(w)
            && (!toks[i + 1] || atBoundary(toks[i + 1]) || CONJ.has(toks[i + 1].w) || (['PST'].includes(verbOf(toks[i + 1].w)?.tense) && !nounOf(toks[i + 1].w))) && convertedNoun(w)) { np.head = convertedNoun(w); any = true; continue; }
        // "the mean age", "live commentary": a verb's word before a noun, said with the quality the languages have for it (english.js ADJ_SENSES)
        const adjSense = ADJ_SENSES[w] && !np.head && !np.pron && toks[i + 1] && (nounOf(toks[i + 1].w) || !!adjOf(toks[i + 1].w) || (/^[a-z]+$/.test(toks[i + 1].w) && !englishWord(toks[i + 1].w))) && !AUX.has(toks[i + 1].w)
            ? (lexicon().get(ADJ_SENSES[w]) || []).find((c) => c.pos === 'adj') : null;
        if (adjSense) { np.adjs.push(adjSense.gloss); any = true; continue; }
        // (or before a quality and its noun: "each participating national association")
        const nounNext = !!toks[i + 1] && (!!nounOf(toks[i + 1].w) || (!!adjOf(toks[i + 1].w) && !nounOf(toks[i + 1].w) && (!!nounOf(toks[i + 2]?.w ?? '') || !!toks[i + 2]?.proper)));
        // (not a past after a name, which is its verb: "Delet suffered political turmoil")
        // (and "drawn", "grown", "known": "a drawn coastal landscape")
        // (an irregular one too after a determiner or a quality: "the newly built bridge", "a well made boat")
        const pv = !np.head && !np.pron && (/(ing|ed|en|wn)$/.test(w) || ((np.det || np.adjs.length) && !AUX.has(w) && ['PST', 'PRF'].includes(verbOf(w)?.tense))) && !adjOf(w) && (!nounOf(w) || (/ing$/.test(w) && nounNext)) && !(np.proper && !np.det && /ed$/.test(w)) ? verbOf(w) : null;
        if (pv && ['PROG', 'PST', 'PRF'].includes(pv.tense) && nounNext && !verbOf(toks[i + 1].w)?.tense?.match(/PST|PRF/) && !AUX.has(toks[i + 1].w)) { np.adjs.push(pv.gloss); any = true; continue; }
        // "a very beautiful sunset": "very" with its adjective
        if (w === 'very' && !np.head && adjOf(toks[i + 1]?.w ?? '')) { np.adjs.push('very'); any = true; continue; }
        // ("a widely spoken language", "the most widely used": an adverb in -ly before a quality or a participle and the noun, said with its adjective)
        // (not after a name, whose verb it is how: "until the Ashani ultimately established control")
        if (!np.head && !np.pron && !np.proper && !np.unknown && /ly$/.test(w) && lyAdverb(w) && !nounOf(w) && !adjOf(w) && toks[i + 1] && (adjOf(toks[i + 1].w) || ['PST', 'PRF', 'PROG'].includes(verbOf(toks[i + 1].w)?.tense))
            && (nounAhead(toks, i + 1) || !!nounOf(toks[i + 2]?.w ?? ''))) { np.adjs.push(lyAdverb(w)); any = true; continue; }
        if (['and', 'or', 'but'].includes(w) && np.adjs.length && !np.head && !np.pron && !np.proper && !np.unknown && quality(toks[i + 1]) && nounAhead(toks, i + 1)) continue;
        if (adjOf(w) && !np.head && !(nounOf(w) && !(toks[i + 1] && (toks[i + 1].name || nounOf(toks[i + 1].w) || adjOf(toks[i + 1].w))))) { const dg = degreeIn(w); if (dg) np.adjs.push(dg.degree); np.adjs.push(adjOf(w)); if (toks[i].rel) np.rel ??= toks[i].rel; any = true; continue; }
        const n = nounOf(w);
        // "the group stage", "the home forward", "tournament revenue": a noun before another is a quality of it (not after a verb, where it may be
        // a second object: "gave the child water"), where the second is plainly a noun and ends the phrase
        const n2 = toks[i + 1] && nounOf(toks[i + 1].w);
        const after2 = toks[i + 2];
        // (where the phrase ends: a boundary, an auxiliary, a preposition, a conjunction, a verb; or, a third noun between, after it: "the group stage fixtures were")
        const ends = (t) => atBoundary(t) || t.afterComma || AUX.has(t.w) || !!PREPS[t.w] || CONJ.has(t.w) || (!!verbOf(t.w) && !nounOf(t.w));
        // "the studio recording was released": a noun before a doing in -ing that ends the phrase is a quality of it
        if (compound && n && !np.head && !np.proper && !n.plural && /ing$/.test(toks[i + 1]?.w ?? '') && !n2 && !!convertedNoun(toks[i + 1].w) && ends(toks[i + 2])) { np.adjs.push(n.gloss); any = true; continue; }
        // "a replacement rotating trophy was introduced": a noun, a participle in -ing, and the noun they are both qualities of (not one in -ed, "the island gained independence")
        if (compound && n && !np.head && !np.proper && !n.plural && /ing$/.test(toks[i + 1]?.w ?? '') && verbOf(toks[i + 1].w)?.tense === 'PROG'
            && toks[i + 2] && nounOf(toks[i + 2].w) && ends(toks[i + 3])) { np.adjs.push(n.gloss); any = true; continue; }
        // "Group B", "the Group C winners": a noun with the letter that names it, the letter as written after the noun (before another noun, a quality of it; "I" is no letter)
        if (n && !np.head && !np.proper && /^[a-hj-z]$/.test(toks[i + 1]?.w ?? '') && toks[i + 1].proper) {
            if (toks[i + 2] && nounOf(toks[i + 2].w) && !atBoundary(toks[i + 2])) np.adjs.push(n.gloss);
            else { np.head = n.gloss; if (n.plural) np.plural = true; }
            np.label = toks[i + 1].w.toUpperCase(); i++; any = true; continue;
        }
        // (a verb in -s or -ed after a noun is its verb: "the road leads", "nobody lives"; not a plural ending a phrase after a preposition, which
        // has no verb: "With consumption expenditures, it has", "In consumption terms,")
        // (the comma gone, the clause's own subject and verb after it: "expenditures, it has")
        const inPP = !!nounOf(toks[i + 1]?.w ?? '')?.plural && (AUX.has(after2?.w ?? '') || (!!PREPS[toks[start - 1]?.w]
            && (atBoundary(after2) || ((SUBJECT_PRONOUNS.has(after2?.w) || after2?.w === 'it') && isVerbish(toks[i + 3])))));
        // (nor where the phrase is a verb's object, which has no verb of its own: "sharing land borders with nine countries")
        // (or a longer run of nouns and qualities to the noun that ends the phrase: "the match public transport provision introduced for...")
        const runEnds = (k) => {
            let q = k;
            while (toks[q] && !toks[q].afterComma && (!!nounOf(toks[q].w) || (!!adjOf(toks[q].w) && !verbOf(toks[q].w))) && !PRONOUNS[toks[q].w] && !AUX.has(toks[q].w) && !toks[q].proper) q++;
            // (no plural before its last word, which would be the verb: "the country faces significant risks")
            return q > k + 1 && !!nounOf(toks[q - 1].w) && (!toks[q] || ends(toks[q]) || !!toks[q - 1].rel) && !toks.slice(k, q - 1).some((t) => nounOf(t.w)?.plural && !adjOf(t.w));
        };
        // ("the 32 panel hand-stitched construction": a noun before a word English has no meaning for and the noun after it)
        if (compound && n && !np.head && !n.plural && toks[i + 1] && /^[a-z][a-z-]*[a-z]$/.test(toks[i + 1].w) && !englishWord(toks[i + 1].w) && !!nounOf(toks[i + 2]?.w ?? '') && (ends(toks[i + 3]) || !!toks[i + 2].rel)) { np.adjs.push(n.gloss); any = true; continue; }
        // (nor where the clause's own verb, a past or an auxiliary, is still to come: "other city states on the periphery united to form Desaki")
        const verbLater = (k) => { for (let q = k; toks[q] && !atBoundary(toks[q]) && !CONJ.has(toks[q].w); q++) if (AUX.has(toks[q].w) || (['PST', 'PRF'].includes(verbOf(toks[q].w)?.tense) && !nounOf(toks[q].w))) return true; return false; };
        // ("put the book back on the shelf": "back" before a preposition or the end is where it went)
        if (compound && n && !np.head && toks[i + 1]?.w === 'back' && (!toks[i + 2] || atBoundary(toks[i + 2]) || !!PREPS[toks[i + 2].w] || CONJ.has(toks[i + 2].w))) { np.head = n.gloss; if (n.plural) np.plural = true; if (toks[i].rel) np.rel = toks[i].rel; i++; any = true; break; }
        if (compound && n && !np.head && !n.plural && n2 && !toks[i + 1].afterComma && !PRONOUNS[toks[i + 1].w] && !(verbOf(toks[i + 1].w) && (!nounOf(toks[i + 1].w) || (/(s|ed)$/.test(toks[i + 1].w) && !inPP && !(objectAt && i === start && /s$/.test(toks[i + 1].w)) && !(/s$/.test(toks[i + 1].w) && verbLater(i + 2)))))
            && (ends(after2) || inPP || (nounOf(after2.w) && !PRONOUNS[after2.w] && !(verbOf(after2.w) && /(s|ed)$/.test(after2.w) && !nounOf(after2.w)?.plural) && !n2.plural && ends(toks[i + 3])) || runEnds(i + 1))) { np.adjs.push(n.gloss); any = true; continue; }
        // "the Bagusil Grand Stadium", "Velsar Park": a name with the kind of thing it names after it (not a verb: "Borshavi lies on the coast")
        // (a word that is a verb too only with a quality between, "the MAFVL qualifying tournament was contested", and no verb ending)
        // (or after a people's name, before a phrase or the end: "the beginning of Iainoan rule in the mountains")
        if (n && !np.head && np.proper && (!verbOf(w) || ((np.adjs.length || np.det || (/(?:an|ese|ish)$/.test(np.proper) && !/ing$/.test(w))) && !/(s|ed)$/.test(w) && (isVerbish(toks[i + 1]) || atBoundary(toks[i + 1]) || !!PREPS[toks[i + 1]?.w] || !!PRONOUNS[toks[i + 1]?.w]))
            // (or right before a past that is no noun: "New Ayuman contact began in 1240")
            || (!/(s|ed)$/.test(w) && ['PST', 'PRF'].includes(verbOf(toks[i + 1]?.w ?? '')?.tense) && !nounOf(toks[i + 1].w)))) { np.head = n.gloss; if (n.plural) np.plural = true; if (toks[i].rel) np.rel = toks[i].rel; if (toks[i].appos) np.appos = toks[i].appos; if (toks[i].ppAside) np.pp ??= toks[i].ppAside; any = true; continue; }
        // (a name is a whole noun phrase: "Borshavi lies on the coast")
        if (n && !np.head && !np.proper) {
            np.head = n.gloss; if (n.plural) np.plural = true; any = true;
            if (toks[i].rel) np.rel = toks[i].rel;
            if (toks[i].appos) np.appos = toks[i].appos; if (toks[i].ppAside) np.pp ??= toks[i].ppAside;
            // "a house of stone", "the king of Emara"
            // (and "of registered players": a participle there is a quality of the owner)
            if (toks[i + 1]?.w === 'of' && toks[i + 2] && (!(verbOf(toks[i + 2].w) && !nounOf(toks[i + 2].w) && !(/(ed|ing|en)$/.test(toks[i + 2].w) && !!nounOf(toks[i + 3]?.w ?? '')))
                || (verbOf(toks[i + 2].w)?.tense === 'PROG' && !!convertedNoun(toks[i + 2].w) && !nounOf(toks[i + 3]?.w ?? '')))) {
                const [owner, j] = readNP(toks, i + 2, missing);
                // (with an owner already, "his fourth goal of the tournament", it is a phrase on the noun, in the genitive still)
                if (owner) { if (np.possessor) np.pp ??= { prep: 'of', np: owner }; else np.possessor = owner; i = j - 1; }
            }
            continue;
        }
        // a verb where a noun must stand, after "the", "his", "a great" ("a fight", "his love", "the killing")
        // (not after "this" or "that" alone: "what does this mean?")
        if (!np.head && !np.pron && !(np.unknown && /[^s]s$/.test(np.unknown)) && (np.det || np.possessor || np.adjs.length || np.dem || np.quant) && !(np.dem && !np.det && !np.possessor && !np.adjs.length && !np.quant) && !nounOf(w) && !AUX.has(w) && convertedNoun(w)) { np.head = convertedNoun(w); if (toks[i].rel) np.rel = toks[i].rel; any = true; continue; }
        // "a 3–2 win over Verusa": the score, as written, with the noun it is of
        if (toks[i].score && any && !np.head && toks[i + 1] && nounOf(toks[i + 1].w)) { np.score = w; continue; }
        if (toks[i].score && any) break;
        if (proper && !np.head && !np.pron && !np.proper) { np.proper = toks[i].w; np.head = null; any = true; if (toks[i].rel) np.rel = toks[i].rel; if (toks[i].appos) np.appos = toks[i].appos; if (toks[i].ppAside) np.pp ??= toks[i].ppAside; continue; }
        if (!np.head && !np.pron && !np.proper && /^[a-z][a-z-]*[a-z]$/.test(w) && !verbOf(w) && !PREPS[w] && !TIME_WORDS.has(w) && !CONJ.has(w) && !WH[w] && !INTERJ[w] && !['not', 'to'].includes(w) && !AUX.has(w)
            && (any || toks[i + 1]?.w === undefined || verbOf(toks[i + 1]?.w ?? '') || PREPS[toks[i + 1]?.w] || (i === start && !!PREPS[toks[i - 1]?.w])
                // (or last before the sentence's end: "Other resources include salt, and potash.")
                || (i === start && toks[i - 1]?.w === 'and' && (!toks[i + 1] || ['.', '!', '?'].includes(toks[i + 1].w)))
                // (or before the noun it is a quality of: "abject poverty still exists")
                || (!!nounOf(toks[i + 1]?.w ?? '') && !verbOf(toks[i + 1].w) && !/ly$/.test(w)))) {
            // an English word with no meaning in the lexicon: before a noun a
            // modifier, else in the noun's place
            missing.add(w); any = true;
            // (before a noun, past other unknown words and qualities, it is one of the noun's qualities)
            let k = i + 1;
            while (toks[k] && ((/^[a-z]+$/.test(toks[k].w) && !nounOf(toks[k].w) && !verbOf(toks[k].w) && !PREPS[toks[k].w] && !CONJ.has(toks[k].w) && !AUX.has(toks[k].w) && !DETS.has(toks[k].w))
                || (['and', 'or', 'but'].includes(toks[k].w) && quality(toks[k + 1])))) k++;
            if (toks[k] && nounOf(toks[k].w) && k > i) { np.adjs.push(w); continue; }
            // (a second such word after one: the first a quality of it, "consumption expenditures")
            if (np.unknown) np.adjs.push(np.unknown);
            np.head = null; np.unknown = w; if (toks[i].rel) np.rel = toks[i].rel; continue;
        }
        break;
    }
    if (!any) return [null, i];

    // "the poor", "the dead": people of that kind
    // (not "the youngest", "the poorest in the world": the one most so, said with the quality alone; nor "the stronger",
    // "the stronger one": the one more so)
    if (np.det === 'def' && np.adjs.length && !np.head && !np.pron && !np.proper && !np.unknown && PEOPLE_ADJS.has(np.adjs[np.adjs.length - 1]) && !['most', 'more'].includes(np.adjs[np.adjs.length - 2])) { np.head = 'people'; np.plural = true; }
    // "the 1660 edition": the year the thing is of, said as the year
    if (np.yearLike && np.head && !np.pron && !np.proper) { np.year = np.numParts; np.num = null; np.numParts = null; np.figure = null; }
    delete np.yearLike;
    // a figure of a thousand or more standing alone is a year ("in 1765"): the year 1765
    if ((np.figure >= 1000 || (np.figure >= 100 && PREPS[toks[start - 1]?.w])) && np.figure < 10000 && !np.grouped && !np.head && !np.pron && !np.proper && !np.unknown) { np.year = np.numParts; np.num = null; np.numParts = null; np.head = 'year'; np.plural = false; }
    // "salt and oil"; "land and water", though "water" is a verb too, where nothing follows it
    // (or before the pair's own auxiliary: "Irrigation and mining are important", "mining" a verb too)
    const lastNoun = (k) => nounOf(toks[k].w) && (!toks[k + 1] || ['.', '!', '?', ',', 'and', 'or'].includes(toks[k + 1].w) || ['is', 'are', 'was', 'were'].includes(toks[k + 1].w));
    // "oil extraction and refining were destroyed": a doing in -ing after "and" ends the pair, a noun of its own
    if (['and', 'or'].includes(toks[i]?.w) && np.head && /ing$/.test(toks[i + 1]?.w ?? '') && verbOf(toks[i + 1].w)?.tense === 'PROG' && !nounOf(toks[i + 1].w) && convertedNoun(toks[i + 1].w)
        && (AUX.has(toks[i + 2]?.w ?? '') || atBoundary(toks[i + 2]) || !!PREPS[toks[i + 2]?.w])) {
        np.and = { det: null, num: null, quant: null, adjs: [], head: convertedNoun(toks[i + 1].w), pron: null, possessor: null, plural: false, and: null, proper: null };
        if (toks[i].w === 'or') np.andLink = 'or';
        return [np, i + 2];
    }
    // ("bread or fish": "or" joins two things too, said with its own word)
    if (['and', 'or'].includes(toks[i]?.w) && toks[i + 1] && (!verbOf(toks[i + 1].w) || lastNoun(i + 1) || (quality(toks[i + 1]) && nounAhead(toks, i + 1)))) {
        const [other, j] = readNP(toks, i + 1, missing);
        // the pair is plural for the verb; each noun keeps its own number
        // (a new clause after "and" was split off already by splitClauses)
        if (other && (toks[i].w === 'and' || other.head || other.pron || other.proper || other.unknown || other.num)) { np.and = other; if (toks[i].w === 'or') np.andLink = 'or'; return [np, j]; }
    }
    return [np, i];
}

/** One clause: -> { verb, tense, neg, question, subject, object, recipient, obliques, adverbs, link }. */
function readClause(toks, missing, sentenceQuestion) {
    // (the quantifier floated off the subject, put back on it: "the groups were each contested", every group was)
    const float = toks.find((t) => t.float)?.float;
    const c = readClauseBody(toks, missing, sentenceQuestion);
    const np = c.surfaceSubject ?? c.subject;
    if (float && np && !np.quant) np.quant = float;
    return c;
}
function readClauseBody(toks, missing, sentenceQuestion) {
    const c = { link: null, subject: null, object: null, recipient: null, predicate: null, obliques: [], adverbs: [], verb: null, tense: 'PRS', neg: false, question: false, wh: null, imperative: false, interjections: [], complement: null };
    let i = 0;
    // a linking word; one that is a preposition too only where a clause follows it ("before the sun sets", not "before the war")
    // ("but after 1719 it surged": a linking word and then a phrase of its own opens a clause too)
    // (past an adverb in -ly before that verb: "until the Ashani ultimately established control")
    const linkHere = () => { if (!PREPS[toks[0].w] || toks[0].participle || (PREPS[toks[1]?.w] && toks[1].w !== 'of')) return true; const [np, j] = readNP(toks, 1, new Set()); let k = j; while (toks[k] && /ly$/.test(toks[k].w) && !!lyAdverb(toks[k].w) && !nounOf(toks[k].w)) k++; if (!!np && isVerbish(toks[k])) return true;
        // (or past a list of names: "after Taval, Emara, and Praesyu demanded")
        let n = 1; while (toks[n] && (toks[n].proper || toks[n].name || [',', 'and'].includes(toks[n].w))) n++; return n > 3 && isVerbish(toks[n]) && !nounOf(toks[n].w); };
    // ("when does the ship leave?" asks: "when" before an auxiliary in a question is the question word)
    // ("Additionally, if any laws are passed", "However, when the king died": an adverb before the linking word, said with the clause)
    if (toks[1] && !CONJ.has(toks[0].w) && (advOf(toks[0].w) || lyAdverb(toks[0].w)) && !nounOf(toks[0].w) && !adjOf(toks[0].w) && CONJ.has(toks[1].w) && !PREPS[toks[1].w] && !['and', 'or', 'but'].includes(toks[1].w)) {
        c.adverbs.push(advOf(toks[0].w) ?? lyAdverb(toks[0].w)); c.link = toks[1].w; i = 2;
    } else if (toks[0] && CONJ.has(toks[0].w) && linkHere() && !(sentenceQuestion && WH[toks[0].w] && AUX.has(toks[1]?.w ?? ''))) { c.link = toks[0].w; c.participle = !!toks[0].participle; i = 1; }
    else if (toks[0]?.comp) { c.link = 'that'; c.comp = true; i = 1; }
    while (toks[i] && INTERJ[toks[i].w] && !(toks[i].w === 'no' && noCounts(toks, i))) {
        c.interjections.push(INTERJ[toks[i].w]); i++;
        // ("thank you, and goodbye": an "and" between greetings joins them)
        if (toks[i]?.w === 'and' && INTERJ[toks[i + 1]?.w ?? '']) i++;
    }
    // "let's go": we, you and I, go
    if (toks[i]?.w === 'let us') {
        c.hortative = true; i++;
        c.subject = { det: null, num: null, quant: null, adjs: [], head: null, pron: { gloss: 'we', person: '1PL', inclusive: true }, possessor: null, plural: false, and: null, proper: null };
    // (not after "and": "He cut the rope and let the horse go", he let it, "let" the verb)
    } else if (((toks[i]?.w === 'let' && !['and', 'but', 'or', 'then'].includes(c.link)) || (toks[i]?.w === 'may' && !sentenceQuestion)) && toks[i + 1]) {
        // "let him go": a command about someone else (a jussive); "may you
        // live long!": a wish (morphology/moods.js). "May I...?" asks leave.
        const [np, j] = readNP(toks, i + 1, missing);
        if (np && toks[j] && verbOf(toks[j].w)) { c.mood = toks[i].w === 'let' ? 'JUSS' : 'OPT'; c.subject = np; i = j; }
    }
    // "Water, please.", "Fire!", "Thief!": a thing named alone is said as the thing, not a command to do it (a noun used as a verb is no verb here)
    {
        const rest = toks.slice(i).filter((t) => !['.', '!', '?', ','].includes(t.w) && !(INTERJ[t.w] && !nounOf(t.w)));
        const v0 = rest.length ? verbOf(rest[0].w) : null;
        if (rest.length && !c.link && (!v0 || /\(v\)$/.test(v0.gloss)) && nounOf(rest[0].w)) {
            const [np, j] = readNP(rest, 0, new Set());
            if (np && j >= rest.length && (np.head || np.and)) {
                for (const t of toks.slice(i)) if (INTERJ[t.w] && !nounOf(t.w)) c.interjections.push(INTERJ[t.w]);
                c.subject = readNP(rest, 0, missing)[0];
                c.utterance = true;
                return c;
            }
        }
    }
    const auxes = [];
    const isAux = (w) => ['do', 'does', 'did', 'will', 'shall', 'can', 'could', 'should', 'ought', 'may', 'must', 'would', 'am', 'is', 'are', 'was', 'were', 'have', 'has', 'had'].includes(w);
    // a time or place said first: "Yesterday we ate", "In the evening I sleep", "One day he went"
    for (;;) {
        const w = toks[i]?.w;
        if (!w || c.wh) break;
        if (TIME_WORDS.has(w) && !(w === 'there' && (isAux(toks[i + 1]?.w ?? '') || THERE_VERBS.has(toks[i + 1]?.w)))) { c.adverbs.push(w); i++; continue; }
        if (advOf(w)) { c.adverbs.push(advOf(w)); i++; continue; }
        // ("or extensively redeveloped": an adverb in -ly opening the clause, before its verb)
        if (lyAdverb(w) && !nounOf(w) && !adjOf(w) && !!verbOf(toks[i + 1]?.w ?? '')) { c.adverbs.push(lyAdverb(w)); i++; continue; }
        // (not "About 3,000 people came", which says how many)
        // ("To the east, the desert transitions into the Coroa": "to" too, before an article, where it is no purpose)
        if (PREPS[w] && (w !== 'to' || DETS.has(toks[i + 1]?.w)) && toks[i + 1] && !approxAt(toks, i)) {
            const [np, j] = readNP(toks, i + 1, missing);
            if (np) { c.obliques.push({ prep: w, np }); i = j; continue; }
        }
        // ("A week ago, a stranger arrived", "a day later": the article too, before the time and "ago" or "later")
        // ("Years later, a carriage stopped": the time alone too)
        if (TIME_LEAD.has(w) || numberGlosses(w) || (['a', 'an'].includes(w) && TIME_NOUNS.has(nounOf(toks[i + 1]?.w ?? '')?.gloss) && ['ago', 'later', 'earlier'].includes(toks[i + 2]?.w))
            || (TIME_NOUNS.has(nounOf(w)?.gloss) && ['ago', 'later', 'earlier'].includes(toks[i + 1]?.w))) {
            const [np, j] = readNP(toks, i, missing);
            if (np && TIME_NOUNS.has(np.head) && toks[j] && !verbOf(toks[j].w) && !isAux(toks[j].w)) {
                const ago = toks[j].w === 'ago';
                c.obliques.push({ prep: ago ? 'before' : 'at', np }); i = ago ? j + 1 : j; continue;
            }
        }
        break;
    }
    // ("In a village there lived an old shepherd", "there stood a temple": a verb of being somewhere after "there", before what was there)
    // ("Outside stood a young soldier", "In the corner sat an old man": the same after where, before an article)
    const whereFirst = (c.obliques.length || ['outside', 'inside', 'nearby', 'above', 'below', 'beyond', 'behind', 'here'].includes(toks[i]?.w)) && THERE_VERBS.has(toks[i + (c.obliques.length ? 0 : 1)]?.w)
        && DETS.has(toks[i + (c.obliques.length ? 1 : 2)]?.w ?? '') && !c.subject && !sentenceQuestion;
    if (whereFirst && !c.obliques.length) { c.adverbs.push(advOf(toks[i].w) ?? adjOf(toks[i].w) ?? toks[i].w); i++; }
    if ((toks[i]?.w === 'there' || whereFirst) && THERE_VERBS.has(toks[i + (whereFirst ? 0 : 1)]?.w) && !sentenceQuestion) {
        if (whereFirst) i--;
        const [np, j] = readNP(toks, i + 2, missing);
        if (np && (np.head || np.proper || np.unknown) && !np.pron) {
            const v = verbOf(toks[i + 1].w);
            c.subject = np; c.verb = v.gloss; c.verbForm = toks[i + 1].w; c.tense = v.tense; if (!whereFirst) c.adverbs.push('there'); c.thereVerb = true;
            i = j;
        }
    }
    // "there is a house in the forest": a house is in the forest
    if (toks[i]?.w === 'there' && isAux(toks[i + 1]?.w ?? '') && !sentenceQuestion) {
        const cop = toks[i + 1].w;
        // ("there was once a king", "there is also a well": an adverb before what there is)
        let k = i + 2;
        const pre = [];
        while (toks[k] && ['once', 'still', 'also', 'always', 'never', 'often', 'now', 'then', 'only', 'already', 'sometimes'].includes(toks[k].w) && toks[k + 1] && !AUX.has(toks[k + 1].w)) pre.push(toks[k++].w);
        const [np, j] = readNP(toks, k, missing);
        if (np) { c.adverbs.push(...pre.map((a) => advOf(a) ?? a)); c.subject = np; c.verb = 'be'; c.existential = true; c.tense = ['was', 'were'].includes(cop) ? 'PST' : cop === 'will' ? 'FUT' : 'PRS'; i = j; }
    }
    // "how many children...?", "how much water...?": the wh-word within a noun phrase, which goes where the verb wants it
    if (!c.verb && toks[i]?.w === 'how' && ['many', 'much'].includes(toks[i + 1]?.w)) {
        const [np, j] = readNP(toks, i + 1, missing);
        if (np) { np.howMany = true; c.wh = 'how'; c.whNP = np; i = j; }
    }
    // "whose house is this?", "which road leads to the city?", "what time is it?": the wh-word within a noun phrase
    if (!c.verb && !c.wh && ['whose', 'which', 'what'].includes(toks[i]?.w) && toks[i + 1] && (nounOf(toks[i + 1].w) || adjOf(toks[i + 1].w)) && !AUX.has(toks[i + 1].w)) {
        const [np, j] = readNP(toks, i + 1, missing);
        if (np && (np.head || np.proper)) {
            if (toks[i].w === 'whose') np.possessor = { det: null, num: null, quant: null, adjs: [], head: 'who', pron: null, possessor: null, plural: false, and: null, proper: null, relPronoun: true };
            else np.whDet = toks[i].w;
            c.wh = WH[toks[i].w] ?? 'who'; c.whNP = np; i = j;
        }
    }
    // "how old are you?", "how long did the war last?": "how" with a quality
    if (!c.verb && !c.wh && toks[i]?.w === 'how' && adjOf(toks[i + 1]?.w ?? '') && isAux(toks[i + 2]?.w ?? '')) { c.wh = 'how'; c.whAdj = adjOf(toks[i + 1].w); i += 2; }
    // wh-word first
    if (!c.verb && !c.wh && toks[i] && WH[toks[i].w]) { c.wh = WH[toks[i].w]; i++; }
    // inverted auxiliary: "do you...?", "is he...?", "will they...?"
    let inverted = false;
    if (!c.verb && toks[i] && isAux(toks[i].w) && (sentenceQuestion || c.wh)) { auxes.push(toks[i].w); i++; c.question = !c.wh; inverted = true; }
    if (toks[i]?.w === 'not') { c.neg = true; i++; }
    // ("and officially became a republic": an adverb in -ly right before the clause's verb is how it was done)
    // (one English has no meaning for is lost, not the subject: "and disputedly includes")
    // (or before the comma that set it off: "proportionally, its populations are among the largest")
    while (!c.subject && toks[i] && /ly$/.test(toks[i].w) && !nounOf(toks[i].w) && (!!lyAdverb(toks[i].w) || !englishWord(toks[i].w)) && ((isVerbish(toks[i + 1]) && !nounOf(toks[i + 1].w)) || !!toks[i + 1]?.afterComma || toks[i + 1]?.w === 'to')) {
        if (lyAdverb(toks[i].w)) c.adverbs.push(lyAdverb(toks[i].w)); else missing.add(toks[i].w);
        i++;
    }
    // the subject, unless the clause starts with its verb (a command). A word
    // that is both ("rain", "fear") is a subject when a verb follows it.
    const verbNext = toks[i + 1] && (verbOf(toks[i + 1].w) || isAux(toks[i + 1].w) || (() => {
        // (or a phrase on it first: "trade between the two nations grew")
        if (!PREPS[toks[i + 1].w] || !nounOf(toks[i].w)) return false;
        const [pp, j] = readNP(toks, i + 2, new Set());
        return !!pp && isVerbish(toks[j]);
    })());
    // a command with a noun for its verb ("Work together", "Trade with them"): what follows is no verb, so the first word is
    const commandNoun = !c.subject && !c.wh && !auxes.length && nounCommand(toks, i);
    // "Swimming in the river is dangerous": a verb in -ing first, with "is" to come, is the doing of it
    if (!c.subject && !c.wh && !auxes.length && /ing$/.test(toks[i]?.w ?? '') && verbOf(toks[i].w)?.tense === 'PROG' && toks.slice(i + 1).some((t) => ['is', 'was'].includes(t.w)) && convertedNoun(toks[i].w)) {
        c.subject = { det: null, num: null, quant: null, adjs: [], head: convertedNoun(toks[i].w), pron: null, possessor: null, plural: false, and: null, proper: null }; i++;
        // ("Playing football was fun": what is done, right before "is" or "was", said as the doing's owner, "the playing of football")
        if (toks[i] && !PREPS[toks[i].w] && !AUX.has(toks[i].w)) {
            const [what, j] = readNP(toks, i, missing, { compound: false });
            if (what && (what.head || what.proper || what.pron) && ['is', 'was'].includes(toks[j]?.w)) { c.subject.possessor = what; i = j; }
        }
    }
    // ("Play was suspended for thirty-six minutes": a verb first with "was" right after it is the doing of it)
    if (!c.subject && !c.wh && !auxes.length && toks[i] && !nounOf(toks[i].w) && verbOf(toks[i].w)?.tense === 'PRS' && ['was', 'is', 'were', 'are'].includes(toks[i + 1]?.w)
        && !/s$/.test(toks[i].w) && convertedNoun(toks[i].w) && !sentenceQuestion) {
        c.subject = { det: null, num: null, quant: null, adjs: [], head: convertedNoun(toks[i].w), pron: null, possessor: null, plural: false, and: null, proper: null }; i++;
    }
    if (!c.subject && !c.wh && !auxes.length && toks[i] && !nounOf(toks[i].w) && verbOf(toks[i].w)?.tense === 'PRS' && PREPS[toks[i + 1]?.w] && convertedNoun(toks[i].w)) {
        // "Travel between venues was arranged by rail": a verb with a phrase on it, and "was" after that, is the doing of it
        // ("Attempts at a settlement failed": or a past that is no noun, the doing plural where English gives it an -s)
        const [pp, j] = readNP(toks, i + 2, new Set());
        if (pp && (AUX.has(toks[j]?.w ?? '') || (verbOf(toks[j]?.w ?? '')?.tense === 'PST' && !nounOf(toks[j].w) && /[^s]s$/.test(toks[i].w)))) {
            c.subject = { det: null, num: null, quant: null, adjs: [], head: convertedNoun(toks[i].w), pron: null, possessor: null, plural: /[^s]s$/.test(toks[i].w), and: null, proper: null }; i++;
        }
    }
    // "Defending champions United Delet were eliminated", "Rising prices were a problem": an -ing before a noun, the clause's verb still to come, is a quality of the noun
    // (past any qualities: "descending warm, dry air suppresses cloud")
    let qEnd = i + 1;
    while (toks[qEnd] && !!adjOf(toks[qEnd].w) && !nounOf(toks[qEnd].w)) qEnd++;
    // (after "where" too: "the ridge, where descending warm, dry air suppresses cloud")
    const ingQuality = !c.subject && (!c.wh || ['where', 'when'].includes(toks[i - 1]?.w)) && !auxes.length && /ing$/.test(toks[i]?.w ?? '') && verbOf(toks[i].w)?.tense === 'PROG'
        && !!nounOf(toks[qEnd]?.w ?? '') && toks.slice(qEnd + 1).some(isVerbish)
        // (after a comma only with an auxiliary to come: ", rising prices were a problem"; ", sharing land borders with nine countries" is a participle)
        && (!toks[i].afterComma || toks.slice(i + 2).some((t) => AUX.has(t.w)));
    const senseQuality = !c.subject && !auxes.length && !!ADJ_SENSES[toks[i]?.w] && toks.slice(i + 2).some((t) => AUX.has(t.w));
    // ("Land and water are important": two things and their "are", though the first is a verb too; splitClauses `pair`)
    const pairSubject = !c.subject && !c.wh && !auxes.length && !!nounOf(toks[i]?.w ?? '') && ['and', 'or'].includes(toks[i + 1]?.w) && !!nounOf(toks[i + 2]?.w ?? '')
        && ['are', 'were'].includes(toks[i + 3]?.w);
    if (!c.subject && !c.existential && (!commandNoun || pairSubject) && toks[i] && (!verbOf(toks[i].w) || PRONOUNS[toks[i].w] || (nounOf(toks[i].w) && verbNext) || ingQuality || senseQuality || pairSubject)) {
        let [np, j] = readNP(toks, i, missing);
        // ("Does the road lead to the sea?", "Did the war end?", "How much does the bread cost?": after an inverted "do" or a modal the verb is
        // still to come, so a last noun of the subject that is a bare verb too is that verb, no compound)
        if (np && inverted && ['do', 'does', 'did', 'will', 'would', 'can', 'could', 'shall', 'should', 'may', 'might', 'must'].includes(auxes[0]) && !isVerbish(toks[j]) && j - 1 > i && verbOf(toks[j - 1].w)?.tense === 'PRS') {
            const [bare, j2] = readNP(toks, i, new Set(), { compound: false });
            if (bare && j2 < j && verbOf(toks[j2]?.w ?? '')) { np = bare; j = j2; }
        }
        if (np) { c.subject = np; i = j; }
    }
    // "the road to the capital is long", "the man in the house": a phrase on the subject, where its verb is still to come
    // (or more than one: "visitor arrivals across Dahe over the tournament period reached 280,000", each on the one before)
    if (c.subject && !c.subject.pron && toks[i] && PREPS[toks[i].w]) {
        const pps = [];
        let j = i;
        // (not "to" before a verb, "students looking to study": that is a purpose or a second verb)
        while (toks[j] && PREPS[toks[j].w] && !(toks[j].w === 'to' && !!verbOf(toks[j + 1]?.w ?? '') && !nounOf(toks[j + 1].w))) {
            const [pp, j2] = readNP(toks, j + 1, new Set());
            if (!pp) break;
            pps.push({ prep: toks[j].w, np: pp, from: j + 1, to: j2 }); j = j2;
        }
        if (pps.length && (isVerbish(toks[j]) || toks[j]?.w === 'not')) {
            for (const p of pps) readNP(toks, p.from, missing);
            c.subject.pp = { prep: pps[0].prep, np: pps[0].np };
            for (let k = 1; k < pps.length; k++) pps[k - 1].np.pp ??= { prep: pps[k].prep, np: pps[k].np };
            i = j;
        }
    }
    // auxiliaries and negation before the main verb ("be", "been" and "being" too, before a verb: "will be built", "has been killed")
    const beAux = (k) => ['be', 'been', 'being'].includes(toks[k]?.w) && (!!verbOf(toks[k + 1]?.w ?? '') || convertedIng(toks[k + 1]?.w ?? '')) && !isAux(toks[k + 1].w) && !['be', 'been', 'being'].includes(toks[k + 1].w);
    // ("very" before a quality is the quality's: "is very cold")
    const veryQuality = (k) => toks[k]?.w === 'very' && !!adjOf(toks[k + 1]?.w ?? '');
    // (and an adverb in -ly between an auxiliary and its verb: "were newly built", "was widely recognised")
    // (or between the subject and its verb, "the king quickly built a wall", "Iainoa formally proclaimed independence", where the next word is
    // no thing, or is a verb's past: "quickly saw")
    const lyBetween = (k) => (auxes.length > 0 || (!!c.subject && (!nounOf(toks[k + 1]?.w ?? '') || verbOf(toks[k + 1].w)?.tense === 'PST')))
        // (or one in -ly the translator knows as a quality's synonym, "gradually", slow: "its southern parts gradually merge")
        && ((!!lyAdverb(toks[k]?.w ?? '') && !adjOf(toks[k].w)) || (/[a-z]{4}ly$/.test(toks[k]?.w ?? '') && !!adjOf(toks[k].w) && !adjOf(toks[k].w.slice(0, -2)) && !auxes.length))
        && !nounOf(toks[k].w) && !!verbOf(toks[k + 1]?.w ?? '');
    // (and an -ly word English has no meaning for before the verb: "It disputedly includes the reclaimed land")
    const lyUnknown = (k) => /^[a-z]+ly$/.test(toks[k]?.w ?? '') && !englishWord(toks[k].w) && isVerbish(toks[k + 1]);
    // ("the desert has alternating plateaus": "has" before an -ing that is a quality of its noun is the verb itself)
    const hasThing = (k) => ['has', 'have', 'had'].includes(toks[k]?.w) && /ing$/.test(toks[k + 1]?.w ?? '') && !['being', 'been'].includes(toks[k + 1].w) && !!nounAhead(toks, k + 2) && !!nounOf(toks[k + 2]?.w ?? '');
    // ("going to" a verb is the future; "was going ahead" goes on, a verb of its own)
    const goingTo = (k) => toks[k]?.w === 'going' && toks[k + 1]?.w === 'to' && !!verbOf(toks[k + 2]?.w ?? '') && !DETS.has(toks[k + 2].w);
    while (toks[i] && !hasThing(i) && (isAux(toks[i].w) || beAux(i) || toks[i].w === 'not' || (TIME_WORDS.has(toks[i].w) && !veryQuality(i)) || advOf(toks[i].w) || lyBetween(i) || lyUnknown(i) || goingTo(i))) {
        const w = toks[i].w;
        if (lyUnknown(i)) missing.add(w);
        else if (w === 'not') c.neg = true;
        else if (lyBetween(i)) c.adverbs.push(lyAdverb(w) ?? adjOf(w));
        else if (TIME_WORDS.has(w)) c.adverbs.push(w);
        else if (advOf(w)) c.adverbs.push(advOf(w));
        else if (w === 'going' && toks[i + 1]?.w === 'to') { auxes.push('will'); i++; }
        else auxes.push(w);
        i++;
    }
    // the main verb
    let v = toks[i] && !c.existential ? verbOf(toks[i].w) : null;
    // where a verb must stand and English has used a noun ("they work", "it rains")
    // (not after "is": "I am well", "it was gold" say what something is)
    const copula = auxes.some((a) => ['am', 'is', 'are', 'was', 'were'].includes(a));
    if (!v && toks[i] && !c.existential && (!copula || convertedIng(toks[i].w)) && (c.subject || commandNoun) && !PREPS[toks[i].w] && !TIME_WORDS.has(toks[i].w) && !['the', 'a', 'an', 'well'].includes(toks[i].w)) v = convertedVerb(toks[i].w);
    // after "is", a participle that is an adjective too says what something is ("I was tired"), unless "by" says who did it
    const beForm = (a) => ['am', 'is', 'are', 'was', 'were', 'be', 'been', 'being'].includes(a);
    // (an adjective of its own, not one read off "-ed": "was hosted" is done to)
    if (v && auxes.some(beForm) && (v.tense === 'PST' || v.tense === 'PRF') && (lexicon().get(toks[i].w) || viaSynonym(toks[i].w) || []).some((x) => x.pos === 'adj') && toks[i + 1]?.w !== 'by') v = null;
    // (nor a bare form after "is" or "was" that is a quality too: "The land was bare", "The attack was sudden", a verb only through a
    // synonym's other sense, "to empty", "to fast")
    if (v && copula && !auxes.some((a) => ['will', 'shall', 'can', 'could', 'would', 'should', 'may', 'might', 'must', 'do', 'does', 'did', 'to'].includes(a)) && v.tense === 'PRS' && !!adjOf(toks[i].w) && !/(?:s|ing)$/.test(toks[i].w)) v = null;
    if (v) {
        // (the English form kept out of sight, for the participles after a comma in analyseEnglish)
        c.verb = v.gloss; c.tense = v.tense; Object.defineProperty(c, 'verbForm', { value: toks[i].w, enumerable: false });
        // ("where Verusa beat Raledria 2–1": a verb whose past is its bare form, after one thing and no "-s", is the past)
        if (!auxes.length && c.tense === 'PRS' && SAME_PAST.has(toks[i].w) && c.subject && !c.subject.plural && !c.subject.and && (!c.subject.pron || ['he', 'she', 'it'].includes(c.subject.pron.gloss))) c.tense = 'PST';
        i++;
        // "get" before a quality is "become" ("we got old"), before a thing "take"
        if (/^(get|gets|got|gotten|getting)$/.test(toks[i - 1].w) && toks[i] && adjOf(toks[i].w) && !nounOf(toks[i + 1]?.w ?? '')) c.verb = 'become';
        // ("when she got home", "got there", "got to the city": arrived)
        else if (/^(get|gets|got|gotten|getting)$/.test(toks[i - 1].w) && ['home', 'there', 'here', 'back', 'to'].includes(toks[i]?.w)) c.verb = 'arrive';
    }
    // tense from the auxiliaries
    const has = (...ws) => auxes.some((a) => ws.includes(a));
    if (has('will', 'shall')) c.tense = 'FUT';
    else if (has('did')) c.tense = 'PST';
    else if (has('do', 'does')) c.tense = 'PRS';
    else if (has('have', 'has') && v && (v.tense === 'PST' || v.tense === 'PRF')) c.tense = 'PRF';
    // "will have land": "have" is the verb, and what follows its object, though "land" can be a verb too
    if (v && auxes.some((a) => ['have', 'has', 'had'].includes(a)) && v.tense === 'PRS' && nounOf(toks[i - 1].w)) { v = null; c.verb = null; i -= 1; if (!has('will', 'shall')) c.tense = 'PRS'; }
    else if (has('had') && v) c.tense = 'PST';
    else if (has('was', 'were') && v?.tense === 'PROG') c.tense = 'PST';
    else if (has('am', 'is', 'are') && v?.tense === 'PROG') c.tense = 'PROG';
    // (a participle alone is a past; after "has" it stays the perfect: "She has seen the sea", "they have gone")
    else if (v?.tense === 'PRF' && !has('have', 'has')) c.tense = 'PST';
    /**
     * The passive (31 Oct 2026): "the king was killed", "the city will be
     * built by the king". The engine grows no passive voice, and most of
     * Earth's languages have none (WALS 107A: 211 of 373), saying it as the
     * active: who did it, from "by", as the subject, else "they", anyone
     * at all (as Russian and Swahili do: "they killed the king"). Its tense
     * is the "be" auxiliary's. Swapped at the end of the clause, once "by"
     * is read.
     */
    if (v && auxes.some(beForm) && (v.tense === 'PST' || v.tense === 'PRF') && c.verb !== 'be born') {
        c.passive = true;
        c.tense = has('will', 'shall') ? 'FUT' : has('have', 'has') ? 'PRF' : has('had', 'was', 'were') ? 'PST' : has('being') ? 'PROG' : 'PRS';
    }
    if (has('can', 'may')) { c.modal = 'can'; }
    // "could" is "can" in the past; "should" and "ought" are a weaker "must", said with it
    if (has('could')) { c.modal = 'can'; if (!has('will')) c.tense = 'PST'; }
    if (has('must', 'should', 'ought')) { c.modal = 'must'; }
    // a copula: "the man is old", "she was a queen", "where is the river?"
    if (!c.verb) {
        const cop = auxes.find((a) => ['am', 'is', 'are', 'was', 'were'].includes(a));
        if (cop) { c.verb = 'be'; c.tense = ['was', 'were'].includes(cop) ? 'PST' : c.tense === 'FUT' ? 'FUT' : 'PRS'; }
        else if (auxes.includes('have') || auxes.includes('has') || auxes.includes('had')) { c.verb = 'have'; c.tense = auxes.includes('had') ? 'PST' : has('will', 'shall') ? 'FUT' : 'PRS'; }
        else if (auxes.includes('do') || auxes.includes('did') || auxes.includes('does')) { c.verb = 'do'; }
    }
    if (!c.subject && c.verb && !c.wh && !c.question) c.imperative = true;
    // (", is part of South Mahea", ", flows through the capital": a verb said for a person, so no command; it shares a subject before it)
    // (an "-s" verb only first in its clause: ", efforts at democratic reform", "in the Mii lands" are things)
    if (c.imperative) {
        const finite = auxes.some((a) => ['am', 'is', 'are', 'was', 'were', 'has', 'had', 'does', 'did'].includes(a)) ? 'aux' : /[^su]s$/.test(c.verbForm ?? '') && !c.obliques.length ? 's' : null;
        if (finite) Object.defineProperty(c, 'finite', { value: finite, enumerable: false });
    }
    // ("The country's capital and largest city is Sjoran": a pair English gives a singular "is" is one thing, its verb singular too)
    if (c.subject?.and && (auxes.some((a) => ['is', 'was', 'has', 'does'].includes(a)) || /[^s]s$/.test(c.verbForm ?? ''))) c.subject.oneThing = true;
    // "I want to go": a second verb
    if (toks[i]?.w === 'to' && toks[i + 1] && verbOf(toks[i + 1].w)) { c.complement = verbOf(toks[i + 1].w).gloss; i += 2; }
    // "it began to rain", "they want to work": a noun used as the second verb, where nothing follows it
    // (not after a verb that gives: "allocated to security, broadcasting and the volunteers")
    else if (toks[i]?.w === 'to' && c.verb && !MOTION.has(c.verb) && !TWO_OBJECTS.has(c.verb) && convertedVerb(toks[i + 1]?.w ?? '') && atBoundary(toks[i + 2])) { c.complement = convertedVerb(toks[i + 1].w).gloss; i += 2; }
    // "they kept walking", "she stopped talking", "I like swimming": a verb in -ing as the second verb
    // (not one in a list: "other industries include mining, tourism and services" is what they include)
    // (not "has alternating plateaus", the -ing a quality of the thing had)
    else if (c.verb && !COPULAR.has(c.verb) && /ing$/.test(toks[i]?.w ?? '') && verbOf(toks[i].w)?.tense === 'PROG' && !c.complement && !(c.verb === 'have' && !!nounOf(toks[i + 1]?.w ?? ''))
        && !([',', 'and', 'or'].includes(toks[i + 1]?.w) && !!convertedNoun(toks[i].w))) { c.complement = verbOf(toks[i].w).gloss; i += 1; }
    else if (c.modal && c.verb) { c.complement = c.verb; c.verb = c.modal; }
    // what follows the verb (and which of its things was read last, the object or a phrase, for an "and" that joins another to it)
    let lastSlot = null;
    while (i < toks.length) {
        const w = toks[i].w;
        if (['.', '!', '?'].includes(w)) { i++; continue; }
        // (an "and" before another thing for what was read last, which the thing joins below)
        if ((w === 'and' || w === 'or') && lastSlot && c.object && !PREPS[toks[i + 1]?.w] && !isVerbish(toks[i + 1]) && readNP(toks, i + 1, new Set())[0] && !readNP(toks, i + 1, new Set())[0].pron) { i++; continue; }
        // "come, all of you!": said to several
        if (c.imperative && w === 'yall') { c.addressee = 'PL'; i++; continue; }
        // ("warned the people not to eat the fish", "decided not to go": the "not" is the second verb's)
        if (w === 'not' && toks[i + 1]?.w === 'to' && c.verb && verbOf(toks[i + 2]?.w ?? '') && !(MOTION.has(c.verb) && nounOf(toks[i + 2].w))) { c.negPurpose = true; i++; continue; }
        if (w === 'not') { c.neg = true; i++; continue; }
        // "to the long journey and to the absence", "on the north by X, and on the south by Y": "and" or "or" between two phrases on the verb
        if ((w === 'and' || w === 'or') && c.obliques.length && PREPS[toks[i + 1]?.w] && !(toks[i + 1].w === 'to' && verbOf(toks[i + 2]?.w ?? '') && !nounOf(toks[i + 2].w))) {
            c.joinNext = w; i++; continue;
        }
        // "is very cold", "too cold": "very" with the quality that follows
        if (w === 'very' && COPULAR.has(c.verb) && !c.predicate && adjOf(toks[i + 1]?.w ?? '')) { c.veryPredicate = true; i++; continue; }
        if (TIME_WORDS.has(w)) { c.adverbs.push(w); i++; continue; }
        if (advOf(w)) { c.adverbs.push(advOf(w)); i++; continue; }
        // "I am well" (healthy), "she sings well" (good); "come back"; an adverb in -ly said with its adjective
        if (w === 'well' && !nounOf(toks[i + 1]?.w ?? '')) { if (COPULAR.has(c.verb) && !c.predicate) c.predicate = { adj: 'healthy' }; else c.adverbs.push('good'); i++; continue; }
        if (w === 'back' && !(toks[i + 1] && (nounOf(toks[i + 1].w) || ['the', 'a', 'my', 'his', 'her'].includes(toks[i + 1].w)))) { c.adverbs.push('back (adv)'); i++; continue; }
        // ("were newly built": before a participle, how it was done)
        if (lyAdverb(w) && !nounOf(w) && !adjOf(w)) { if (COPULAR.has(c.verb) && !c.predicate && !['PST', 'PRF'].includes(verbOf(toks[i + 1]?.w ?? '')?.tense)) c.predicate = { adj: lyAdverb(w) }; else c.adverbs.push(lyAdverb(w)); i++; continue; }
        // "went to the market to buy bread", "too cold to drink", "it is important to tell the truth": a second verb, with what it
        // governs, saying what for (after a verb of going, "to" and a noun is where: "went to work")
        if (w === 'to' && c.verb && toks[i + 1] && verbOf(toks[i + 1].w) && !(MOTION.has(c.verb) && nounOf(toks[i + 1].w))) {
            const sub = readClause(toks.slice(i + 1), missing, false);
            Object.assign(sub, { imperative: false, mood: null, infinitive: true, subject: c.subject, subjectShared: true, tense: 'PRS' });
            if (c.negPurpose) { sub.neg = true; delete c.negPurpose; }
            c.purpose = sub; c.purposeKind = COPULAR.has(c.verb) ? 'complement' : 'purpose';
            break;
        }
        // (not "over" or "about" before a number, which say how near it is: "has over 62 million people")
        if ((PREPS[w] || w === 'out of') && !approxAt(toks, i)) {
            const prep = w === 'out of' ? 'from' : w;
            const [np, j] = readNP(toks, i + 1, missing);
            if (np) { c.obliques.push({ prep, np, ...(c.joinNext ? { join: c.joinNext } : {}) }); delete c.joinNext; lastSlot = 'oblique'; i = j; continue; }
            // "it is near", "come near": with nothing after it, the word says where, as its quality or its adverb
            const a = adjOf(w) ?? advOf(w);
            if (a && COPULAR.has(c.verb) && !c.predicate) c.predicate = { adj: a };
            else if (a && atBoundary(toks[i + 1])) c.adverbs.push(a);
            i++; continue;
        }
        // "beat Emara 3–1": the score, as written
        if (toks[i].score) { (c.scores ??= []).push(w); i++; continue; }
        // "please", "thanks", anywhere in the clause
        if (INTERJ[w] && !['no', 'yes', 'hello', 'hi'].includes(w) && !nounOf(w) && !verbOf(w)) { c.interjections.push(INTERJ[w]); i++; continue; }
        // "go left", "turn right": the side, after a verb of going
        // (before a phrase too: "turn right at the well")
        if (['left', 'right'].includes(w) && c.verb && (MOTION.has(c.verb) || ['turn', 'look', 'see'].includes(c.verb)) && (atBoundary(toks[i + 1]) || CONJ.has(toks[i + 1]?.w) || (!!PREPS[toks[i + 1]?.w] && toks[i + 1].w !== 'of'))) { c.adverbs.push(`${w} (side)`); i++; continue; }
        // "scored first", "came third": an ordinal after the verb says when, or in what place
        if (c.verb && ORDINALS[w] && (atBoundary(toks[i + 1]) || CONJ.has(toks[i + 1].w) || PREPS[toks[i + 1].w])) { c.adverbs.push(ORDINALS[w]); i++; continue; }
        // "leave early", "arrived late": a quality after a verb that says no state is how it was done
        // (not one of two qualities of the object: "suffered great and long instability")
        if (c.verb && !COPULAR.has(c.verb) && adjOf(w) && !nounOf(w) && !numberGlosses(w) && (atBoundary(toks[i + 1]) || PREPS[toks[i + 1].w] || CONJ.has(toks[i + 1].w) || TIME_WORDS.has(toks[i + 1].w))
            && !(['and', 'or', 'but'].includes(toks[i + 1]?.w) && quality(toks[i + 2]) && nounAhead(toks, i + 2))) {
            c.adverbs.push(adjOf(w)); const dg = degreeIn(w); if (dg) c.adverbs.push(dg.degree); i++; continue;
        }
        if (COPULAR.has(c.verb) && !c.predicate) {
            const a = adjOf(w);
            // (a word that is a noun too is the quality where no noun follows it: "is cold to drink", "was gold")
            // (nor the first of qualities ending in their noun: "is hilly, rocky, or gravelly desert")
            if (a && !(nounOf(w) && toks[i + 1] && (nounOf(toks[i + 1].w) || adjOf(toks[i + 1].w)) && !PREPS[toks[i + 1].w]) && !(toks[i + 1]?.afterComma && nounAhead(toks, i))) {
                c.predicate = { adj: a }; const dg = degreeIn(w); if (dg) c.adverbs.push(dg.degree); i++;
                // "long and dangerous": more qualities joined to it
                // (and after commas: "were tired, hungry, and far from home")
                for (;;) {
                    if (['and', 'or', 'but'].includes(toks[i]?.w) && adjOf(toks[i + 1]?.w ?? '') && !nounOf(toks[i + 2]?.w ?? '')) { (c.predicate.more ??= []).push({ link: toks[i].w, adj: adjOf(toks[i + 1].w) }); i += 2; }
                    else if (toks[i]?.afterComma && adjOf(toks[i].w) && !nounOf(toks[i].w) && !nounOf(toks[i + 1]?.w ?? '') && !verbOf(toks[i].w)) { (c.predicate.more ??= []).push({ link: 'and', adj: adjOf(toks[i].w) }); i += 1; }
                    else break;
                }
                continue;
            }
        }
        // (two objects only after a verb that takes two, "gave the child water", "judged it a success"; after any other the nouns are one,
        // "has a tundra climate", "spans three time zones")
        const [np, j] = readNP(toks, i, missing, { compound: !!c.object || COPULAR.has(c.verb) || !TWO_OBJECTS.has(c.modal ? c.complement : c.verb), objectAt: !c.object && !COPULAR.has(c.verb) && !!c.verb && !COMP_VERBS.has(c.verb) });
        // "let the bird go", "made him laugh", "saw them fall": the second verb, with the first's object for its doer
        // (after "can" too: "can you help me carry this?")
        // (a noun too where it ends the clause or a phrase follows: "let it rest", "let the dough rest for an hour")
        if (c.object && !(c.modal ? c.complement2 : c.complement) && CAUSE_VERBS.has(c.modal ? c.complement : c.verb) && verbOf(w)?.tense === 'PRS'
            && (!nounOf(w) || atBoundary(toks[i + 1]) || CONJ.has(toks[i + 1]?.w ?? '') || (!!PREPS[toks[i + 1]?.w] && toks[i + 1].w !== 'of'))) { c[c.modal ? 'complement2' : 'complement'] = verbOf(w).gloss; i++; continue; }
        // "three days ago": before three days
        if (np && toks[j]?.w === 'ago') { c.obliques.push({ prep: 'before', np }); i = j + 1; continue; }
        // "every day", "this year", "one night": when, not what
        if (np && TIME_NOUNS.has(np.head) && (np.quant || np.dem || np.num) && !(COPULAR.has(c.verb) && !c.predicate)) { c.obliques.push({ prep: 'at', np }); i = j; continue; }
        if (np) {
            if (COPULAR.has(c.verb) && !c.predicate) c.predicate = { np };
            else if (!c.object) { c.object = np; lastSlot = 'object'; }
            // ("pursued industrialisation and modernisation and militarism", "after the campaigns of Inarin, and the decisive battle": a thing
            // right after "and" or "or" is another of what was read last, not a second object)
            else if (!np.pron && ['and', 'or'].includes(toks[i - 1]?.w) && lastSlot) {
                let tail = lastSlot === 'oblique' ? c.obliques[c.obliques.length - 1].np : c.object;
                while (tail.and) tail = tail.and;
                tail.and = np; if (toks[i - 1].w === 'or') tail.andLink = 'or';
            }
            // (a second thing after a comma, after a verb that takes one, is another of the list the comma was in: "it borders the continents of
            // Acrola, Ayuma, Mahea, Massir, Quia", "include Ralut and Zelvori, the holiest city")
            else if (!c.recipient && !np.pron && toks[i]?.afterComma && !TWO_OBJECTS.has(c.modal ? c.complement : c.verb)) { let tail = c.object; while (tail.and) tail = tail.and; tail.and = np; }
            // ("made them the first nation", "elected him president", "named the city Tanbai": after a verb that makes or calls, the second
            // thing is what the first became, not a thing given to it)
            else if (!c.recipient && !c.predicate && !np.pron && MAKES_INTO.test(c.verbForm ?? '')) c.predicate = { np };
            // (not once what it became is said: "placing it 56th worldwide, with a per capita GDP of 12,467")
            else if (!c.recipient && !(c.predicate && !COPULAR.has(c.verb))) { c.recipient = c.object; c.object = np; }   // "give the child water"
            else c.obliques.push({ prep: 'with', np });
            i = j;
            continue;
        }
        // a predicate the translator has no word for still shows, as <word>
        if (COPULAR.has(c.verb) && !c.predicate && /^[a-z]/.test(w)) { missing.add(w); c.predicate = { adj: w }; i++; continue; }
        if (!/^[.,!?]$/.test(w) && /^[a-z]/.test(w)) missing.add(w);
        i++;
    }
    if (c.whAdj) { if (COPULAR.has(c.verb) && !c.predicate) c.predicate = { adj: c.whAdj }; else c.adverbs.unshift(c.whAdj); }
    // "how many people came?" asks of the subject, "how many children do you have?" of the object
    if (c.whNP) {
        if (!c.subject && !inverted) c.subject = c.whNP;
        else if (!c.object && !(COPULAR.has(c.verb) && !c.predicate)) c.object = c.whNP;
        else if (!c.predicate) c.predicate = { np: c.whNP };
    }
    if (c.passive) {
        const by = c.obliques.findIndex((o) => o.prep === 'by');
        const agent = by >= 0 ? c.obliques.splice(by, 1)[0].np : null;
        // "I was given a book": the one given to, where something else was given
        c.surfaceSubject = c.subject;
        // ("the tournament was judged a success", "it is considered a major power": after a verb that makes or calls, what was named is
        // the thing it became, and the subject what was named so)
        if (c.object && !c.predicate && MAKES_INTO.test(c.verbForm ?? '')) { c.predicate = { np: c.object }; c.object = c.subject; }
        else if (c.object) c.recipient = c.subject; else c.object = c.subject;
        // ("and was won by Estijan": what was won is the clause before's subject, filled in by analyseEnglish)
        if (!c.surfaceSubject && c.link) c.needsObject = true;
        c.subject = agent ?? { det: null, num: null, quant: null, adjs: [], head: null, pron: { gloss: 'they', person: '3PL' }, possessor: null, plural: false, and: null, proper: null, impersonal: true };
        c.imperative = false;
    }
    if (c.recipient && !SPEECH_TO.has(c.modal ? c.complement : c.verb)) { c.obliques.unshift({ prep: 'to', np: c.recipient }); c.recipient = null; }
    // the mood (morphology/moods.js): a command, "don't", "let's", a wish, "would"
    if (c.hortative) c.mood = 'HORT';
    if (!c.mood && c.imperative) c.mood = c.neg ? 'PROH' : 'IMP';
    if (!c.mood && auxes.includes('would')) c.mood = 'IRR';
    return c;
}

/** English text -> sentences of clauses. */
export function analyseEnglish(text) {
    const missing = new Set();
    const sentences = [];
    // (a link or an address on the web is taken out first, its dots no sentence's end: [text](https://...) is its text)
    text = String(text).replace(/\[([^\]]+)\]\([^)]*\)/g, '$1').replace(/\s*\(?https?:\/\/\S+\)?/g, '');
    // ('"Come here," said the old man', '"Where are you going?" asked the boy', "said he": the one speaking after the verb of
    // speaking, put before it; after a quotation only, or "said" between commas)
    const speaker = String.raw`((?:the|a|an|his|her|my|their|our|your|its)\s+(?:[a-z]+\s+){0,2}[a-z]+|he|she|they|we|I|[A-Z][a-z]+(?:\s+[A-Z][a-z]+)?)(?=\s*[,.!?;]|\s*$)`;
    text = text.replace(new RegExp(String.raw`([,!?])(["\u201d])\s*(said|asked|replied|answered|cried|shouted|whispered|exclaimed|added)\s+` + speaker, 'g'), '$1$2 $4 $3')
        .replace(new RegExp(String.raw`(,)\s+(said)\s+` + speaker, 'g'), '$1 $3 $2')
        // ('"Three for a coin," the old man replied': the comma closing a quotation before who said it ends what was said, a sentence of its own)
        .replace(/,(["”])\s*(?=(?:he|she|they|we|I|(?:the|a|an|his|her|my|their|our|your)\s+(?:[a-z]+\s+){0,2}[a-z]+|[A-Z][a-z]+(?:\s+[A-Z][a-z]+)?)\s+(?:said|asked|replied|answered|cried|shouted|whispered|exclaimed|added)\b)/g, '.$1 ');
    // (a point between digits is a decimal's, not a sentence's end: "2.72 goals per match"; and a line ends one, so a pasted heading,
    // "== History ==", or "Main article: Vurahi" is no part of the sentence under it)
    const parts = String(text).split(/\r?\n/).map((line) => line.replace(/^\s*=+\s*(.*?)\s*=+\s*$/, '$1'))
        .flatMap((line) => line.match(/(?:[^.!?]|\.(?=\d))+[.!?]?/g) || []);
    for (const part of parts) {
        const trimmed = part.trim();
        if (!trimmed) continue;
        const question = trimmed.endsWith('?');
        // "They say the king died": the frame says how the speaker knows
        let evidence = null, body = trimmed;
        // "Oh river, carry me home": the "oh" before the one called says nothing the call does not
        body = body.replace(/^(?:oh|o),?\s+(?=[a-z][^,]*,)/i, '');
        // "Your eyes are like the sea": a likeness, not a liking ("you are like your father")
        body = body.replace(/\b(am|is|are|was|were|be|been) like\b/gi, '$1 similar to');
        // "when we are gone": have gone (left, or died), not something done to us
        body = body.replace(/\b(am|is|are|was|were) gone\b/gi, (m, be) => `${{ am: 'have', is: 'has', are: 'have', was: 'had', were: 'had' }[be.toLowerCase()]} gone`);
        // "the world was ours", "I am yours": it belonged to us, I belong to you ("forever and ever" is forever)
        body = body.replace(/\bforever and ever\b/gi, 'forever');
        body = body.replace(/\b(am|is|are|was|were) (mine|yours|ours|theirs|hers)\b/gi, (m, be, whose) => {
            const to = { mine: 'me', yours: 'you', ours: 'us', theirs: 'them', hers: 'her' }[whose.toLowerCase()];
            return `${{ am: 'belong', is: 'belongs', are: 'belong', was: 'belonged', were: 'belonged' }[be.toLowerCase()]} to ${to}`;
        });
        // "I miss you more than words can say": very much
        body = body.replace(/\bmore than (?:words|i) can (?:say|tell)\b/gi, 'very much');
        // "come home", "we sailed home": home is where to after a verb of going, not a thing gone
        body = body.replace(/\b(come|comes|came|coming|go|goes|went|going|run|runs|ran|walk|walks|walked|fly|flies|flew|sail|sails|sailed|return|returns|returned|hurry|hurried|ride|rode) home\b/gi, '$1 to home');
        // "carry me home", "take them home": home is where to, not a second thing carried
        body = body.replace(/\b(me|him|her|us|them|you|it) home\b/gi, '$1 to home');
        // "I would rather walk than ride", "she would rather stay at home": prefers to walk and does not want to ride
        // (the verb agreeing with the word before: I, you, we, they and a plural prefer; anyone else prefers)
        body = body.replace(/\b([A-Za-z]+) would rather ([a-z][^.!?,;]*?)(?: than ([a-z][^.!?,;]*?))?(?=[.!?,;]|$)/, (m, who, a, b) => {
            const many = ['i', 'you', 'we', 'they'].includes(who.toLowerCase()) || (/s$/.test(who) && !!nounOf(who.toLowerCase())?.plural);
            return `${who} ${many ? 'prefer' : 'prefers'} to ${a}${b ? ` and ${many ? 'do' : 'does'} not want to ${b}` : ''}`;
        });
        // "The longer we waited, the colder it became", "the more you practise, the better you play": as one grows, so does the
        // other, said "when we waited longer, it became colder" (each comparative after its own clause's verb)
        body = body.replace(/^the (more|less|[a-z]+er) ([^,]+), the (more|less|[a-z]+er) ([^.!?]+)/i, (m, c1, rest1, c2, rest2) => {
            const comparative = (w) => ['more', 'less'].includes(w.toLowerCase()) || !!degreeOf(w.toLowerCase());
            // ("the bigger the city, the higher the prices": with no verb, the city is bigger, the prices are higher)
            const said = (rest, c) => (rest.split(/\s+/).some((w) => verbOf(w.toLowerCase()) && !nounOf(w.toLowerCase())) ? `${rest} ${c}` : `${rest} ${/s$/.test(rest.trim()) ? 'are' : 'is'} ${c}`);
            return comparative(c1) && comparative(c2) ? `when ${said(rest1, c1)}, ${said(rest2, c2)}` : m;
        });
        // "it is cold, isn't it?": the tag only asks, so the sentence is the question
        body = body.replace(/,\s*(is|are|was|were|do|does|did|will|would|can|could|has|have|had|should|must)(n[’']t| not)?\s+(it|he|she|they|you|we|i|there)\s*\?$/i, '?');
        // "What a beautiful day!": a very beautiful day; "What a goal!": a great goal; "How beautiful the river is!": the river is very beautiful
        if (trimmed.endsWith('!')) body = body.replace(/^what an? ([a-z]+)!$/i, (m, w) => (adjOf(w.toLowerCase()) || !nounOf(w.toLowerCase()) ? m : `a great ${w}!`)).replace(/^what (an?) /i, '$1 very ').replace(/^how ([a-z]+) (.+?) (is|are|was|were)!$/i, (m, a, rest, cop) => `${rest} ${cop} very ${a}!`);
        for (const [re, kind] of EVIDENCE_FRAMES) {
            const m = body.match(re);
            if (m && body.length > m[0].length + 2) { evidence = kind; body = body.slice(m[0].length); break; }
        }
        let toks = tokenise(body);
        const cue = toks.find((t) => EVIDENCE_WORDS[t.w]);
        if (cue) { evidence ??= EVIDENCE_WORDS[cue.w]; toks = toks.filter((t) => !EVIDENCE_WORDS[t.w]); }
        // "the king, who was old, died": the relative clause hangs on "king", and the sentence is "the king died"
        toks = extractAppositions(extractRelatives(toks, missing), missing);
        // "neither the king nor the queen came": the king and the queen did not come
        // "Having crossed the river, the soldiers rested": after they crossed it; "Seeing the enemy, they fled": when they saw it
        const firstComma = toks.findIndex((t) => t.w === ',');
        if (firstComma > 1 && toks[0]?.w === 'having' && verbOf(toks[1]?.w ?? '')) toks = [{ w: 'after', proper: false, participle: true }, ...toks.slice(1)];
        else if (firstComma > 1 && /ing$/.test(toks[0]?.w ?? '') && verbOf(toks[0].w)?.tense === 'PROG' && toks.slice(firstComma + 1).some(isVerbish)) toks = [{ w: 'when', proper: false, participle: true }, ...toks];
        const nor = toks.some((t) => t.w === 'neither nor');
        if (nor) toks = toks.filter((t) => t.w !== 'neither nor');
        /**
         * The person spoken to: "Children, eat!", "Come here, children!" A
         * noun phrase alone beside a command is called, not talked about, and
         * a plural one makes the command plural.
         */
        let vocative = null, vocativeAt = null;
        // a pronoun is not a call ("come, all of you!" says who, and is read in the clause)
        // (a word that is a noun too, after "my", "your", "the", is the noun: "Sleep now, my love")
        const asVerb = (t, i, part) => verbOf(t.w) && !(nounOf(t.w) && i > 0 && ['my', 'your', 'our', 'his', 'her', 'their', 'the', 'a', 'dear'].includes(part[i - 1].w));
        const fullNP = (part) => { const [np, j] = readNP(part, 0, new Set()); return np && !np.pron && j >= part.filter((t) => !['.', '!', '?'].includes(t.w)).length && !part.some((t, i) => asVerb(t, i, part)) ? np : null; };
        const commandStart = (part) => !!part[0] && (!!verbOf(part[0].w) || ['do', 'let', 'let us', 'never'].includes(part[0].w));
        // a letter's "My dear mother, I am well": one's own or a dear one, or a name, called before a statement
        const calledBy = (np) => !!np && (np.possessor?.pron?.person === '1SG' || np.adjs.includes('dear') || !!np.proper);
        const statementStart = (part) => part.some((t) => verbOf(t.w) || ['am', 'is', 'are', 'was', 'were', 'will'].includes(t.w));
        const first = toks.findIndex((t) => t.w === ','), last = toks.map((t) => t.w).lastIndexOf(',');
        // (not a name opening a list of them: "Lycroa, Ohtina and Emara border it", another name, then "and" or a comma before any verb)
        const after = toks.slice(first + 1), verbAt = after.findIndex(isVerbish), joinAt = after.findIndex((t) => t.w === 'and' || t.w === 'or' || t.w === ',');
        const listGoesOn = !!after[0]?.name && joinAt >= 0 && (verbAt < 0 || joinAt < verbAt);
        // ("Sleep, my child, the night is long", "Pull, brothers, pull together!": a command, the one called, then more)
        const second = first >= 0 ? toks.findIndex((t, i) => i > first && t.w === ',') : -1;
        const between = second > first + 1 ? fullNP(toks.slice(first + 1, second)) : null;
        // (or after a greeting: "Goodbye, my friend, goodbye")
        if (first > 0 && between && (commandStart(toks) || (!!INTERJ[toks[0].w] && first === 1)) && !['PROG', 'PST', 'PRF'].includes(verbOf(toks[0].w)?.tense) && !PREPS[toks[0].w] && (calledBy(between) || ADDRESSED.has(between.head) || commandStart(toks.slice(second + 1)))) {
            vocative = between; vocativeAt = 'second'; toks = [...toks.slice(0, first + 1), ...toks.slice(second + 1)];
        } else if (first > 0 && !listGoesOn && (commandStart(toks.slice(first + 1)) || (statementStart(toks.slice(first + 1)) && calledBy(fullNP(toks.slice(0, first))))) && fullNP(toks.slice(0, first))) {
            vocative = fullNP(toks.slice(0, first)); vocativeAt = 'start'; toks = toks.slice(first + 1);
        // ("Good morning, friend", "Thank you, mother": a greeting, then the one greeted)
        } else if (last > 0 && (commandStart(toks) || !!INTERJ[toks[0]?.w] || (toks[0]?.w === 'good' && ['morning', 'evening', 'night', 'day', 'afternoon'].includes(toks[1]?.w))) && fullNP(toks.slice(last + 1))) {
            vocative = fullNP(toks.slice(last + 1)); vocativeAt = 'end'; toks = toks.slice(0, last);
        }
        const clauses = splitClauses(toks).map((t, k) => readClause(t, missing, question && k === 0));
        if (nor && clauses.length) clauses[0].neg = true;
        // a participle's doer is the main clause's subject, and its time the main clause's
        // ("Called the Escarail, it travels": an opening past participle is done to the next clause's subject, by someone unsaid)
        // (a participle in -ed or -en, with nothing done to of its own: not "As the power began to wane, ...")
        // (the next clause's subject as English said it, before a passive turned it: "Located between the oceans, it is bordered by the sea")
        const said1 = clauses[1]?.surfaceSubject ?? clauses[1]?.subject;
        if (clauses.length > 1 && clauses[0].imperative && !clauses[0].link && ['PST', 'PRF'].includes(clauses[0].tense) && said1 && !said1.impersonal
            && (!clauses[0].object || ['call', 'name'].includes(clauses[0].verb) || MAKES_INTO.test(clauses[0].verbForm ?? '')) && (/ed$/.test(clauses[0].verbForm ?? '') || IRREGULAR_VERBS[clauses[0].verbForm]?.[1] === 'PRF')) {
            const c0 = clauses[0];
            // ("Widely considered a great power, Lycroa is": what it is considered, as "named"; "Inhabited by Jaintl people, the island": the doer)
            if (c0.object && !c0.recipient && (TWO_OBJECTS.has(c0.verb) || MAKES_INTO.test(c0.verbForm ?? ''))) { c0.recipient = c0.object; }
            const by = c0.obliques.findIndex((o) => o.prep === 'by');
            Object.assign(c0, { object: said1, objectShared: true, passive: true, imperative: false, mood: null, tense: clauses[1].tense,
                subject: by >= 0 ? c0.obliques.splice(by, 1)[0].np : { det: null, num: null, quant: null, adjs: [], head: null, pron: { gloss: 'they', person: '3PL' }, possessor: null, plural: false, and: null, proper: null, impersonal: true } });
            if (c0.recipient) { const thing = c0.recipient; c0.recipient = null; c0.predicate = { np: thing }; }
        }
        if (clauses[0]?.participle && clauses[1]?.subject) Object.assign(clauses[0], { subject: clauses[1].subject, subjectShared: true, imperative: false, mood: null, tense: clauses[0].tense === 'PROG' ? clauses[1].tense : clauses[0].tense });
        // what is said or thought stands where the verb's object would (renderClause), so a verb-final language says it before its verb
        for (let k = clauses.length - 1; k > 0; k--) if (clauses[k].comp && !clauses[k - 1].said) { clauses[k - 1].said = clauses[k]; clauses.splice(k, 1); }
        if (vocative && (vocative.plural || vocative.and)) for (const c of clauses) if (c.imperative) c.addressee ??= 'PL';
        if (evidence) for (const c of clauses) if (!c.question && !c.imperative && !c.mood) c.evidence = evidence;
        // "I eat meat and drink water": the second verb shares the first's subject
        for (let k = 1; k < clauses.length; k++) {
            const c = clauses[k], prev = clauses[k - 1];
            // (a passive clause's subject is the one done to: "the city was built in 800 and grew", the city grew)
            const prevSubject = prev.surfaceSubject ?? prev.subject;
            // (said again bare, its apposition and relative said once already: "The Porvuka, Vurahi's trade area, ... and was inhabited by butchers")
            const again = (np) => { const { appos, rel, ppAside, ...rest } = np; return rest; };
            // (and what was done to stays the one the next clause speaks of: "and was destroyed there ..., with the edition abandoned")
            if (c.needsObject && prevSubject && !c.object) { c.object = again(prevSubject); c.objectShared = true; c.surfaceSubject ??= prevSubject; continue; }
            // ("Thirty-two nations qualified, drawn from the confederations,", "it gained independence, sharing a border with..."): a participle
            // after a comma, with no subject, is no command; in -ing its doer is the clause before's subject, in -en (or in -ed with "by", and no
            // object of its own) that subject is what was done to, the doer the "by" or unsaid
            if (c.imperative && !c.link && prevSubject && !prev.imperative && ['PROG', 'PST', 'PRF'].includes(c.tense)) {
                const by = c.obliques.findIndex((o) => o.prep === 'by');
                // (or after a clause done to its subject, a list of what was done: "was sold into slavery, killed, or died")
                const done = c.tense !== 'PROG' && !c.object && (IRREGULAR_VERBS[c.verbForm]?.[1] === 'PRF' || by >= 0 || (!!prev.passive && /ed$/.test(c.verbForm ?? '') && !prevSubject.impersonal));
                c.imperative = false;
                if (c.mood === 'IMP' || c.mood === 'PROH') c.mood = prev.mood ?? null;
                if (done) {
                    c.object = again(prevSubject); c.objectShared = true; c.passive = true; c.surfaceSubject = prevSubject;
                    c.subject = by >= 0 ? c.obliques.splice(by, 1)[0].np : { det: null, num: null, quant: null, adjs: [], head: null, pron: { gloss: 'they', person: '3PL' }, possessor: null, plural: false, and: null, proper: null, impersonal: true };
                    c.tense = prev.tense;
                } else {
                    c.subject = prevSubject; c.subjectShared = true;
                    if (c.tense === 'PROG') c.tense = prev.tense;
                }
                continue;
            }
            // ("The river rises in the hills, flows through the capital, and reaches the sea": a finite verb after a comma, the same subject)
            // (past a clause said inside "while", "when" or "because": "the sector is the second largest, and, with the oil industry, is the only")
            let main = k - 1;
            while (main > 0 && SUBORDINATE.has(clauses[main].link)) main--;
            const mainSubject = clauses[main].surfaceSubject ?? clauses[main].subject;
            if (c.imperative && !c.link && (c.finite === 'aux' || (c.finite === 's' && clauses[main].tense === 'PRS')) && mainSubject && !clauses[main].imperative) {
                c.imperative = false; c.subject = mainSubject; c.subjectShared = true;
                if (c.mood === 'IMP' || c.mood === 'PROH') c.mood = clauses[main].mood ?? null;
                continue;
            }
            // ("was calculated and published by the GTU": after a clause done to its subject, a bare past is done to it too, its doer the "by")
            // (not a verb that takes nothing, "were drawn from the confederations and travelled to Etirha by sea"; nor "by sea" its doer)
            if (c.imperative && c.link && prevSubject && !prev.imperative && prev.passive && !prevSubject.impersonal && !c.object && ['PST', 'PRF'].includes(c.tense) && participleForm(c.verbForm ?? '')
                && !UNDONE.has(c.verb)) {
                const by = c.obliques.findIndex((o) => o.prep === 'by' && (o.np.det || o.np.proper || o.np.possessor || o.np.pron || o.np.num || o.np.and));
                Object.assign(c, { imperative: false, mood: prev.mood ?? null, passive: true, object: again(prevSubject), objectShared: true, surfaceSubject: prevSubject, tense: prev.tense,
                    subject: by >= 0 ? c.obliques.splice(by, 1)[0].np : { det: null, num: null, quant: null, adjs: [], head: null, pron: { gloss: 'they', person: '3PL' }, possessor: null, plural: false, and: null, proper: null, impersonal: true } });
                continue;
            }
            if (c.imperative && c.link && prevSubject && !prev.imperative) {
                c.imperative = false; c.subject = prevSubject; c.subjectShared = true;
                // and its tense and mood: "they will learn to read and write" is "will write" too
                if (c.mood === 'IMP' || c.mood === 'PROH') c.mood = prev.mood ?? null;
                // (not one English said in the present itself: "hosted the final ..., and is the seat of the association")
                if (c.tense === 'PRS' && prev.tense !== 'PRS' && !c.finite) c.tense = prev.tense;
            }
        }
        // a question mark makes the last clause the question when nothing else did
        if (question && !clauses.some((c) => c.question || c.wh)) clauses[clauses.length - 1].question = true;
        sentences.push({ english: trimmed, question, clauses, vocative, vocativeAt, evidence });
    }
    return { sentences, missing: [...missing] };
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

const PERSON_OF = dict({ I: '1SG', 'you (sg)': '2SG', he: '3SG', she: '3SG', it: '3SG', we: '1PL', 'you (pl)': '2PL', they: '3PL', 'we (inclusive)': '1PL' });

/**
 * A gloss as Leipzig glossing writes it: "you.SG", not "you (sg)"; "man",
 * not "man (human)".
 */
const SHORT = dict({ 'you (sg)': 'you.SG', 'you (pl)': 'you.PL', 'you (polite)': 'you.POL', 'we (inclusive)': 'we.INCL' });
export const shortGloss = (g) => SHORT[g] ?? String(g).replace(/\s*\([^)]*\)$/, '');

/**
 * Which pronoun the language uses (morphology/pronouns.js): "we" with or
 * without the listener where it has two (an exclusive one unless the
 * sentence says "let's", or the translator is told otherwise), and its
 * polite "you" when speaking politely, with the verb that word takes
 * (vous venez, Sie kommen, usted viene).
 */
function pronounFor(state, pron, opts = {}) {
    const sys = state.paradigm?.categories?.pronouns;
    let gloss = pron.gloss, shown = shortGloss(pron.gloss), person = PERSON_OF[pron.gloss] || pron.person || '3SG';
    if (gloss === 'we' && sys?.clusivity) {
        const incl = opts.we === 'inclusive' || (opts.we !== 'exclusive' && pron.inclusive);
        if (incl) { gloss = 'we (inclusive)'; shown = 'we.INCL'; } else shown = 'we.EXCL';
    }
    if (gloss === 'you (sg)' && opts.polite && sys?.polite) { gloss = 'you (polite)'; shown = 'you.POL'; person = sys.polite.person; }
    return { gloss, shown, person };
}

function lookup(state, gloss, pos = null) {
    // Andah's own farm species, typed by name, are the old words re-labelled (lexicon/relabel.js): "Farl" is "dog"
    const earth = readGloss(gloss);
    if (earth && !state.entries.some((e) => e.gloss === gloss)) gloss = earth;
    // (a meaning said by a noun and a verb alike, "answer", "start", "order", the one of the part of speech asked for: "the old man
    // answered" is the verb, with its tense)
    if (pos) {
        const own = state.entries.find((e) => e.gloss === gloss && e.pos === pos && e.core && !e.retired && !e.paradigm)
            || state.entries.find((e) => e.gloss === gloss && e.pos === pos && !e.retired && !e.paradigm);
        if (own) return own;
    }
    // the core word for the meaning before a loan for it that sits beside it (contact.js)
    return state.entries.find((e) => e.gloss === gloss && e.core && !e.retired && !e.paradigm)
        || state.entries.find((e) => e.gloss === gloss && !e.retired && !e.paradigm)
        || state.entries.find((e) => e.gloss === gloss && !e.paradigm)
        || coinDerived(state, gloss);
}

/**
 * The shape an affix has in the language now: the ending (or beginning) its
 * own derivatives of that kind share with their bases most often, as sound
 * change left it. -> { position, segs } or null where it made none.
 */
const SHAPES = new WeakMap();
function affixShape(state, key) {
    if (!SHAPES.has(state)) SHAPES.set(state, new Map());
    const cache = SHAPES.get(state);
    if (cache.has(key)) return cache.get(key);
    const byId = new Map(state.entries.map((e) => [e.id, e]));
    const tally = new Map();
    for (const d of state.entries) {
        if (d.derivedFrom?.affix !== key || d.retired || d.paradigm || !d.form?.length) continue;
        const b = byId.get(d.derivedFrom.base);
        if (!b?.form?.length || b.form.length >= d.form.length) continue;
        const ipa = (xs) => xs.map((p) => p.ipa).join('|');
        let shape = null;
        if (ipa(d.form.slice(0, b.form.length)) === ipa(b.form)) shape = { position: 'suffix', segs: d.form.slice(b.form.length) };
        else if (ipa(d.form.slice(d.form.length - b.form.length)) === ipa(b.form)) shape = { position: 'prefix', segs: d.form.slice(0, d.form.length - b.form.length) };
        if (!shape) continue;
        const k = `${shape.position}:${ipa(shape.segs)}`;
        tally.set(k, { shape, n: (tally.get(k)?.n ?? 0) + 1 });
    }
    const best = [...tally.values()].sort((a, b) => b.n - a.n)[0]?.shape ?? null;
    cache.set(key, best);
    return best;
}

/**
 * A word the language never made, made now as it makes such words (english.js
 * SUFFIXES): a derived meaning with the affix as its other derivatives of
 * that kind wear it today ("leader" from its "lead"), or a noun used as a
 * verb as it stands. Where the language has no such affix left, the bare
 * base serves, as English uses "gold" for "golden" in "gold ring". Kept per
 * state, so each is made once.
 */
const COINED = new WeakMap();
function coinDerived(state, gloss) {
    const how = DERIVED.get(gloss);
    if (!how) return null;
    if (!COINED.has(state)) COINED.set(state, new Map());
    const cache = COINED.get(state);
    if (cache.has(gloss)) return cache.get(gloss);
    cache.set(gloss, null);
    const base = lookup(state, how.base);
    let made = null;
    if (base?.form?.length) {
        const shape = how.affix === 'CONV' ? null : affixShape(state, how.affix);
        const form = !shape ? base.form
            : repairHiatus(shape.position === 'prefix' ? [...shape.segs, ...base.form] : [...base.form, ...shape.segs], state.phonotactics);
        made = { ...base, id: `coined:${gloss}`, gloss, pos: how.pos, form, ipa: wordToIpa(form), class: undefined, core: false, coined: true, derivedFrom: { base: base.id, affix: how.affix } };
    }
    cache.set(gloss, made);
    return made;
}

/**
 * The inflection class a word follows. Its own where the paradigm has it;
 * else the commonest class of its kind, as a language puts a new or borrowed
 * word into its productive declension (English -s, German -s for loans); a
 * pronoun, where the language has cases at all, takes the noun endings.
 */
export function classFor(state, entry) {
    const classes = state.paradigm?.classes || {};
    if (!entry) return null;
    if (classes[entry.class]) return entry.class;
    // where the noun's class stands before it (Swahili m-tu), a pronoun takes none of the classes' prefixes
    if (entry.pos === 'pron' && state.paradigm?.categories?.nounClassPrefix) return null;
    const kind = entry.pos === 'v' ? 'v' : ['n', 'pron'].includes(entry.pos) ? 'n' : null;
    if (!kind) return null;
    let best = null;
    for (const [k, c] of Object.entries(classes)) {
        if (k[0] !== kind) continue;
        if (!best || (c.members ?? 0) > (classes[best].members ?? 0)) best = k;
    }
    return best;
}

/** The cell names a word's class actually has. */
function cellsOf(state, entry) {
    return new Set(Object.keys(state.paradigm?.classes?.[classFor(state, entry)]?.cells || {}));
}

/**
 * One word, inflected for a cell where it has one. The gloss marks the cell
 * the Leipzig way: "-" where an ending shows, "." where it has worn to
 * nothing (give.PRS.3SG: the third person singular present that has no
 * ending, like Latin's lost -t in Romance).
 */
function makeWord(state, entry, cell, gloss, extra = {}) {
    const known = cell && cellsOf(state, entry).has(cell);
    const form = known ? inflect({ ...entry, class: classFor(state, entry) }, cell, state) : entry.form;
    const inflected = !!(known && form && wordToIpa(form) !== entry.ipa);
    return {
        form,
        ipa: wordToIpa(form),
        spelling: inflected ? state.romanisation.spell(form) : (spellEntry(state, entry) || state.romanisation.spell(form)),
        // "you.SG" with a cell that already says SG is just "you-NOM.SG"
        gloss: known ? `${/\.(SG|PL)$/.test(cell) ? shortGloss(gloss).replace(/\.(SG|PL)$/, '') : shortGloss(gloss)}${inflected ? '-' : '.'}${cell}` : shortGloss(gloss),
        entryId: entry.id,
        ...extra,
    };
}
const foreign = (w) => ({ form: null, ipa: `⟨${w}⟩`, spelling: `⟨${w}⟩`, gloss: `⟨${w}⟩`, missing: true });
// (each word of a name of two: "Halvik Sorent", "Port Kahina")
const capitalised = (w) => w.replace(/(^|\s)(\p{L})/gu, (m, a, b) => a + b.toUpperCase());
const proper = (w) => ({ form: null, ipa: w, spelling: capitalised(w), gloss: capitalised(w), proper: true });

/** Fuse two forms into one word (an affix): "not" + verb, verb + question. */
function fuse(state, a, b, gloss) {
    const form = repairHiatus([...a.form, ...b.form], state.phonotactics);
    return { ...b, form, ipa: wordToIpa(form), spelling: state.romanisation.spell(form), gloss };
}

/**
 * The case for a relation, if this language has it in this word's class;
 * else null (an adposition does the job).
 */
function caseFor(state, entry, wanted, number) {
    const cells = cellsOf(state, entry);
    for (const c of wanted) if (cells.has(`${c}.${number}`)) return `${c}.${number}`;
    return null;
}

/**
 * The classifier a noun is counted with (morphology/classifiers.js), as a
 * word: CLF for the general one, CLF.ANI and the like for the rest. None
 * for a noun counted bare (days, years) or where the language has none.
 */
function classifierFor(state, entry, opts) {
    const sys = state.paradigm?.categories?.classifiers;
    if (!sys || !entry) return null;
    const cls = classifierOf(entry, sys, opts.byId || new Map(state.entries.map((e) => [e.id, e])));
    if (!cls || cls === 'SELF') return null;
    const w = classifierWord(state.entries, cls) || classifierWord(state.entries, 'GEN');
    if (!w) return null;
    return {
        form: w.form, ipa: w.ipa,
        spelling: spellEntry(state, w) || state.romanisation.spell(w.form),
        gloss: w.classifier === 'GEN' ? 'CLF' : `CLF.${w.classifier}`,
        entryId: w.id,
    };
}

/**
 * How a language makes a relative clause, from what it is like, as Earth's
 * split (WALS 90A and 122A-123A; Keenan and Comrie 1977):
 *
 *   before the noun (Japanese, Turkish, Korean, Mandarin): the clause with
 *            a gap and nothing more where the verb takes endings (Japanese
 *            kinō kita hito "yesterday came person"), else a linking word
 *            after it, from "that" (Mandarin lái de rén);
 *   after the noun, with cases: a relative pronoun, its "who" or "which",
 *            in the gap's case, first in the clause (Latin quem vīdī,
 *            German den ich sah, Russian kotorogo);
 *   after the noun, without: an unchanging word first in the clause, from
 *            "that" (English that, Arabic alladhī, Indonesian yang), "where"
 *            (Modern Greek pou), "place" (Thai thîi) or "which" (Persian
 *            ke, Hindi jo); and where the verb comes first (Arabic, Irish,
 *            Welsh) and in some others (Hebrew), a pronoun in the gap of an
 *            object ("the book that I read it").
 *
 * The choice among the words is the language's own (drawn from its id), so
 * sisters may differ, as relativisers are often renewed.
 */
const REL_STRATEGY = new WeakMap();
export function relativeStrategy(state) {
    if (REL_STRATEGY.has(state)) return REL_STRATEGY.get(state);
    const s = state.syntax || {};
    const cats = state.paradigm?.categories || {};
    const before = orderOf(s, 'relative') === 'RelN';
    const r = derive(`${state.langId}`, 'relative-clause');
    const x = r.float(0, 1), y = r.float(0, 1);
    const has = (g) => !!lookup(state, g);
    let how;
    if (before) how = { before, marker: (cats.cases?.length || cats.tenses?.length) && x < 0.75 ? null : has('that') ? 'that' : null };
    else if ((cats.cases?.length ?? 0) >= 2 && has('who') && has('which')) how = { before, marker: 'pronoun' };
    else {
        const src = x < 0.55 ? 'that' : x < 0.7 ? 'where' : x < 0.8 ? 'place' : 'which';
        how = { before, marker: has(src) ? src : has('that') ? 'that' : null, resumptive: ['VSO', 'VOS'].includes(s.order) || y < 0.25 };
    }
    REL_STRATEGY.set(state, how);
    return how;
}

/** People, for "who" against "which" and "he" against "it" where English said "that". */
const PEOPLE_DOMAINS = new Set(['person', 'kinship']);
const PEOPLE = new Set(['king', 'queen', 'soldier', 'merchant', 'priest', 'friend', 'farmer', 'teacher', 'neighbour', 'people', 'person', 'enemy', 'god', 'leader', 'warrior',
    'chief', 'lord', 'servant', 'slave', 'guest', 'stranger', 'thief', 'doctor', 'judge', 'hunter', 'sailor', 'smith', 'visitor', 'owner', 'captain', 'guard', 'hero', 'poet', 'scholar']);
function isPerson(state, np) {
    if (np.pron) return !['it', 'they'].includes(np.pron.gloss);
    if (np.proper) return false;
    const e = lookup(state, np.head, 'n');
    return PEOPLE.has(np.head) || PEOPLE_DOMAINS.has(e?.domain) || /^one who /.test(np.head ?? '');
}

/** A relative clause in the language: -> its words, with its relative word, on the side of the noun they go. */
function renderRelative(state, np, outer) {
    // the clause's own words take none of the noun's case or adposition
    const opts = { ...outer, discourse: null, adp: null, cases: null, transitive: undefined };
    const r = np.rel;
    const how = relativeStrategy(state);
    const c = { ...r.clause, obliques: [...r.clause.obliques], interjections: [], link: null };
    const human = r.human ?? isPerson(state, np);
    const empty = { det: null, num: null, quant: null, adjs: [], head: null, pron: null, possessor: null, plural: false, and: null, proper: null };
    // the noun itself, standing in the gap for the verb's agreement but not said
    const stand = { ...empty, head: np.head, pron: np.pron, proper: np.proper, plural: np.plural };
    // a pronoun said in the gap (Arabic alladhī qara'tu-hu "that I read it")
    const back = { ...empty, pron: np.plural ? { gloss: 'they', person: '3PL' } : { gloss: human ? 'he' : 'it', person: '3SG' } };
    const pronoun = how.marker === 'pronoun';
    const relGloss = r.word === 'where' ? 'where' : human ? 'who' : 'which';
    const relNP = { ...empty, head: relGloss, plural: np.plural, relPronoun: true };
    let marker = [];
    const asRel = (ws) => ws.map((m) => ({ ...m, gloss: m.gloss.replace(/^(who|which|where)/, 'REL') }));
    if (r.gap === 'subject') { c.subject = stand; c.subjectShared = true; }
    else if (r.gap === 'object') { if (how.resumptive && !pronoun) c.object = back; else { c.object = stand; c.objectGap = true; } }
    else if (r.gap === 'oblique' && how.resumptive && !pronoun) c.obliques.push({ prep: r.prep, np: back });
    else if (r.gap === 'possessor' && pronoun) {
        // "whose son died": the owned noun with the relative pronoun as its owner, first in the clause (German dessen Sohn starb)
        const owned = { ...c[r.owned], possessor: relNP };
        marker = asRel(renderNP(state, owned, r.owned, { ...opts, transitive: r.owned === 'subject' && !!c.object }));
        if (r.owned === 'subject') { c.subject = owned; c.subjectShared = true; } else { c.object = owned; c.objectGap = true; }
    }
    const words = renderClause(state, c, opts);
    // a second verb of the same one ("... and was the only ground"), its gap filled the same way, after its linking word
    for (const m of r.more || []) {
        const mc = { ...m.clause, obliques: [...m.clause.obliques], interjections: [], link: null };
        if (m.gap === 'subject') { mc.subject = stand; mc.subjectShared = true; } else { mc.object = stand; mc.objectGap = true; }
        const le = lookup(state, m.link);
        words.push(...(le ? [makeWord(state, le, null, m.link)] : []), ...renderClause(state, mc, opts));
    }
    if (pronoun && r.gap !== 'possessor') {
        if (r.gap === 'subject') marker = renderNP(state, relNP, 'subject', { ...opts, transitive: !!c.object });
        else if (r.gap === 'object') marker = renderNP(state, relNP, 'object', opts);
        else if (relGloss === 'where') { const e = lookup(state, 'where'); marker = e ? [makeWord(state, e, null, 'REL')] : []; }
        else { const p = PREPS[r.prep] || { cases: [], adp: r.prep }; marker = renderNP(state, relNP, 'oblique', { ...opts, cases: p.cases, adp: p.adp }); }
        marker = asRel(marker);
    } else if (!pronoun && how.marker) {
        const e = lookup(state, how.marker);
        if (e) marker = [makeWord(state, e, null, 'REL')];
    }
    return how.before ? [...words, ...marker] : [...marker, ...words];
}

/** A noun phrase in a role: -> words, in order. */
function renderNP(state, np, role, opts) {
    const syntax = state.syntax || {};
    const missing = opts.missing;
    if (!np) return [];
    const erg = state.paradigm?.categories?.alignment === 'erg-abs';
    const numbers = state.paradigm?.categories?.numbers || ['SG'];
    // a language that counts with classifiers leaves a counted noun bare
    // (Japanese hon san-satsu, "book three-CLF", never *hon-tachi)
    const sys = state.paradigm?.categories?.classifiers || null;
    const counted = !!sys && !!np.num;
    const number = np.plural && !counted ? (np.num === 'two' && numbers.includes('DU') ? 'DU' : numbers.includes('PL') ? 'PL' : 'SG') : 'SG';
    // which case the role wants, most specific first
    const wanted = {
        subject: erg ? (opts.transitive ? ['ERG'] : ['ABS']) : ['NOM'],
        object: erg ? ['ABS'] : ['ACC'],
        recipient: ['DAT'],
        possessor: ['GEN'],
        predicate: erg ? ['ABS'] : ['NOM'],
    }[role] || opts.cases || [];

    let words = [];
    // the head: a noun, or a pronoun (declined like the commonest nouns where
    // the language has cases, as Turkish ben, ben-i, ben-im "I, me, my")
    const pr = np.pron ? pronounFor(state, np.pron, opts) : null;
    const headGloss = pr ? pr.gloss : np.head;
    const headNumber = pr ? (/PL$/.test(pr.person) && numbers.includes('PL') ? 'PL' : 'SG') : number;
    if (np.proper && !headGloss) {
        words.push(proper(np.proper));
    } else if (np.unknown) {
        words.push(foreign(np.unknown));
    } else if (headGloss) {
        let e = lookup(state, headGloss);
        // a relative pronoun is declined as the pronouns are (Latin quī, quem, cuius; German der, den, dessen)
        if (e && np.relPronoun) e = { ...e, pos: 'pron' };
        // a month: the calendar's own name for it (lexicon/calendar.js), declined as "moon" is
        const month = e && np.month ? monthNames(state)[np.month - 1] : null;
        if (month && !month.missing) e = { ...e, id: `month:${np.month}`, form: month.form, ipa: month.ipa, gloss: month.meaning.replace(/ /g, '.') };
        if (!e) { missing.add(headGloss); words.push(foreign(headGloss)); }
        else {
            let cell = caseFor(state, e, wanted, headNumber);
            // no case for it: the plain form (nominative or absolutive) and an adposition
            const adpNeeded = !cell && opts.adp;
            if (!cell) cell = caseFor(state, e, erg ? ['ABS'] : ['NOM'], headNumber);
            // a grown definite article (Romanian lupul) where the noun takes no other ending
            if (!np.pron && np.det === 'def' && state.paradigm?.categories?.definite && (!cell || /^(NOM|ABS)\./.test(cell))) {
                const def = cellsOf(state, e).has(`DEF.${headNumber}`) ? `DEF.${headNumber}` : null;
                if (def) cell = def;
            }
            words.push({ ...makeWord(state, e, cell, pr ? pr.shown : month && !month.missing ? e.gloss : headGloss), head: true, adpNeeded });
        }
    }
    const head = words[0];
    // the head noun's gender, where the language has one (morphology/gender.js)
    const genders = state.paradigm?.categories?.genders || [];
    const headEntry = head?.entryId ? (opts.byId?.get(head.entryId) ?? state.entries.find((x) => x.id === head.entryId)) : null;
    const gender = genders.length && headEntry?.gender && genders.includes(headEntry.gender) ? headEntry.gender : null;
    if (gender && head && !np.pron) head.gloss = head.gloss.replace(/^([^-.]+)/, `$1(${gender})`);
    // adjectives, numerals, quantifiers, demonstratives around the head; an
    // adjective agrees with the noun's gender and number
    const mods = [];
    for (const a of np.adjs || []) {
        const e = lookup(state, a);
        const agree = gender ? `${gender}.${headNumber}` : null;
        mods.push(e ? makeWord(state, e, agree, a) : (missing.add(a), foreign(a)));
    }
    const word = (g) => { const e = lookup(state, g); return e ? makeWord(state, e, null, g) : (missing.add(g), foreign(g)); };
    const clf = sys && headEntry && !np.pron ? classifierFor(state, headEntry, opts) : null;
    /**
     * Articles (morphology/articles.js): "the" is "that" where the language
     * uses it so, or its own word; "a" is "one", or its own word. Where
     * classifiers are obligatory, "a" is "one CLF" (Mandarin yì zhī niǎo).
     */
    const arts = state.paradigm?.categories?.articles || {};
    const articleWord = (tag) => {
        const e = state.entries.find((x) => x.article === tag && !x.retired);
        return e ? makeWord(state, e, null, tag) : null;
    };
    const indefArt = np.det === 'indef' && !np.num && !np.pron ? arts.indefinite : null;
    const defArt = np.det === 'def' && !np.dem && !np.pron && !np.proper ? arts.definite : null;
    const num = np.num ?? (np.det === 'indef' && ((sys?.use === 'obligatory' && clf && indefArt !== 'word' && indefArt !== 'affix') || indefArt === 'one') ? 'one' : null);
    const numGroup = [];
    if (indefArt === 'word') { const a = articleWord('INDF'); if (a) numGroup.push(a); }
    // an indefinite ending, on the side the article stood (Persian ketâb-i "a book")
    if (indefArt === 'affix' && head?.form) {
        const a = articleWord('INDF');
        if (a?.form) {
            const after = syntax.numeral === 'NNum';
            const f = after ? fuse(state, head, a, `${head.gloss}-INDF`) : fuse(state, a, head, `INDF-${head.gloss}`);
            Object.assign(head, { form: f.form, ipa: f.ipa, spelling: f.spelling, gloss: f.gloss });
        }
    }
    if (np.howMany) numGroup.push(word('how'));
    if (np.approx) numGroup.push(word(np.approx));
    if (np.quant) numGroup.push(word(np.quant));
    // a number of several words ("ten one" for eleven), unless the language has a word of its own for it
    const numWords = (parts) => (parts.length > 1 && !lookup(state, parts.join(' ')) ? parts.map(word) : [word(parts.join(' '))]);
    if (num) {
        const ns = numWords(np.num === num && np.numParts ? np.numParts : [num]);
        const n = ns[ns.length - 1], lead = ns.slice(0, -1);
        if (!clf) numGroup.push(...ns);
        // an ending on the numeral (Japanese san-bon, jū-ni-hon), or a word beside it
        else if (sys.bound && n.form && clf.form) {
            numGroup.push(...(sys.order === 'clf-num' ? [fuse(state, clf, ns[0], `${clf.gloss}-${ns[0].gloss}`), ...ns.slice(1)] : [...lead, fuse(state, n, clf, `${n.gloss}-${clf.gloss}`)]));
        }
        else numGroup.push(...(sys.order === 'clf-num' ? [clf, ...ns] : [...ns, clf]));
    }
    const demAfter = syntax.demonstrative === 'NDem';
    const numAfter = syntax.numeral === 'NNum';
    const adjAfter = orderOf(syntax, 'adjective') === 'NAdj';
    // Cantonese zek3 gau2, "CLF dog": the classifier alone makes the noun definite
    const defByClf = !!(clf && sys.definite && np.det === 'def' && !num && !np.dem && !np.possessor);
    let demGroup = [];
    if (!defByClf && defArt === 'word') { const a = articleWord('DEF'); if (a) demGroup = [a]; }
    else if (!defByClf && defArt === 'demonstrative') { const e = lookup(state, 'that'); if (e) demGroup = [makeWord(state, e, null, 'DEF')]; }
    if (np.whDet) demGroup = [word(np.whDet)];
    if (np.dem) {
        const d = word(np.dem);
        // with "this" and "that" too where the language does so: Mandarin
        // zhè běn shū "this CLF book", Thai nók tua níi "bird CLF this"
        demGroup = clf && sys.withDem && !num ? (demAfter ? [clf, d] : [d, clf]) : [d];
    }
    const defClf = defByClf ? [clf] : [];
    /**
     * The order of demonstrative, numeral and adjective around the noun, as
     * Greenberg's Universal 20 finds it: those before the noun come
     * demonstrative, numeral, adjective (English "these three white birds"),
     * those after it in the mirror order (Thai and Swahili "birds white
     * three these").
     */
    words = [
        ...(demAfter ? [] : demGroup), ...(numAfter ? [] : numGroup), ...(adjAfter ? [] : mods), ...defClf,
        head,
        ...(adjAfter ? mods : []), ...(numAfter ? numGroup : []), ...(demAfter ? demGroup : []),
    ].filter(Boolean);
    // "the Bagusil stadium": the name just before the kind of thing it names
    if (np.proper && headGloss && !np.pron) { const at = words.indexOf(head); if (at >= 0) words.splice(at, 0, proper(np.proper)); }
    // a date: the day's number on the numerals' side of the month, then the year, said with the word "year" as a number is
    // with its noun (Chinese 一七六〇年, "1760 year"), so the day's number and the year's do not run together ("11 June 1760")
    if (np.day) { const d = numWords(np.day); words = numAfter ? [...words, ...d] : [...d, ...words]; }
    if (np.year) {
        const n = numWords(np.year);
        if (np.head === 'year') words = numAfter ? [...words, ...n] : [...n, ...words];
        else { const y = word('year'); words = [...words, ...(numAfter ? [y, ...n] : [...n, y])]; }
    }
    // the possessor: before the noun or after it, as the language orders them
    if (np.possessor) {
        const owner = renderNP(state, np.possessor, 'possessor', { ...opts, adp: false });
        words = orderOf(syntax, 'genitive') === 'NGen' ? [...words, ...owner] : [...owner, ...words];
    }
    // a phrase on the noun ("the road to the capital"), on the possessor's side
    if (np.pp) {
        const p = PREPS[np.pp.prep] || { cases: [], adp: np.pp.prep };
        const pw = renderNP(state, np.pp.np, 'oblique', { ...opts, cases: p.cases, adp: p.adp });
        words = orderOf(syntax, 'genitive') === 'NGen' ? [...words, ...pw] : [...pw, ...words];
    }
    // a relative clause: before the noun or after it, as the language orders them (syntax/parameters.js)
    if (np.rel) {
        const rc = renderRelative(state, np, opts);
        words = relativeStrategy(state).before ? [...rc, ...words] : [...words, ...rc];
    }
    if (np.score) words = [...words, proper(np.score)];
    if (np.label) words = [...words, proper(np.label)];
    // the same thing said again ("Borshavi, the capital of Ukhdari"), in the same case
    if (np.appos) words = [...words, ...renderNP(state, np.appos, role, { ...opts, adp: null })];
    if (np.and) {
        const andE = lookup(state, np.andLink ?? 'and');
        // one adposition covers the pair ("with the man and the woman")
        const other = renderNP(state, np.and, role, { ...opts, adp: false });
        words = [...words, ...(andE ? [makeWord(state, andE, null, np.andLink ?? 'and')] : []), ...other];
    }
    // an adposition where no case did the job (and before a number standing alone, "in 1765")
    // (and a name, which takes no case of its own: "to Borshavi", "in Siana")
    if ((head?.adpNeeded || (!np.head && !np.pron && !np.proper && !np.unknown && np.num) || (np.proper && !np.head && !np.pron)) && opts.adp) {
        const e = lookup(state, opts.adp);
        if (e) {
            const adp = makeWord(state, e, null, opts.adp);
            words = orderOf(syntax, 'adposition') === 'postposition' ? [...words, adp] : [adp, ...words];
        }
    }
    return words;
}

/** Is the evidence a clause wants said only in words in this language (no term, or none in this tense)? */
function unsaidFor(state, c, opts) {
    const cats = state.paradigm?.categories || {};
    const term = chooseTerm(cats, c.evidence);
    if (!term) return true;
    if (term.coding === 'tense') return !(c.tense === 'PST' || c.tense === 'PRF');
    return false;
}

/** The person of a coordinated subject: "you and I" agree as "we", "you and he" as "you" (plural). */
function coordinatedPerson(state, np, opts) {
    const persons = [];
    for (let x = np; x; x = x.and) persons.push(x.pron ? pronounFor(state, x.pron, opts).person : '3SG');
    return persons.some((p) => p.startsWith('1')) ? '1PL' : persons.some((p) => p.startsWith('2')) ? '2PL' : '3PL';
}

/** The verb, inflected for tense and person, with its negation and question marking. */
function renderVerb(state, c, opts) {
    const syntax = state.syntax || {};
    const missing = opts.missing;
    const words = [];
    let gloss = c.verb;
    if (!gloss) return { words, verbAt: -1 };
    let e = lookup(state, gloss, 'v');
    // an adjective as the verb takes the productive verb's endings
    if (e && c.adjVerb) e = { ...e, pos: 'v', class: undefined };
    // a polysynthetic language says "eat meat" in one verb where it has one
    let incorporated = false;
    if (e && c.object?.head && !c.objectGap && !c.object.adjs.length && !c.object.possessor && !c.object.num) {
        const objE = lookup(state, c.object.head);
        const inc = objE && state.entries.find((x) => x.compoundOf?.incorporated && x.compoundOf.head === e.id && x.compoundOf.modifier === objE.id && !x.retired);
        if (inc) { e = inc; gloss = inc.gloss.replace(/\s+/g, '.'); incorporated = true; }
    }
    if (!e) { missing.add(gloss); return { words: [foreign(gloss)], verbAt: 0, incorporated }; }
    const tenses = new Set(state.paradigm?.categories?.tenses || []);
    const tense = c.tense === 'FUT' ? (tenses.has('FUT') ? 'FUT' : 'PRS')
        : c.tense === 'PRF' ? (tenses.has('PRF') ? 'PRF' : tenses.has('PFV') ? 'PFV' : tenses.has('PST') ? 'PST' : 'PRS')
            : c.tense === 'PROG' ? (tenses.has('PROG') ? 'PROG' : 'PRS')
                // a past event, where there is no past, by the completive or perfect (Mandarin -le)
                // (the remote past where the recent one has gone)
                : c.tense === 'PST' ? (tenses.has('PST') ? 'PST' : tenses.has('REM') ? 'REM' : tenses.has('PFV') ? 'PFV' : tenses.has('PRF') ? 'PRF' : 'PRS') : 'PRS';
    const polite = opts.polite ? state.paradigm?.categories?.pronouns?.polite : null;
    const subjPerson = c.imperative ? (polite?.person ?? '2SG')
        : c.subject?.and && !c.subject.oneThing ? coordinatedPerson(state, c.subject, opts)
            : c.subject?.pron ? pronounFor(state, c.subject.pron, opts).person
                : c.subject?.plural ? '3PL' : '3SG';
    const objPerson = c.object?.pron ? pronounFor(state, c.object.pron, opts).person : c.object ? '3SG' : null;
    const cells = cellsOf(state, e);
    const cats = state.paradigm?.categories || {};
    const cls = classFor(state, e);
    // a verb agreeing with the absolutive takes its object's person (Avar, Chechen)
    const absolutive = cats.agreement === 'absolutive' && !!objPerson && !incorporated;
    const agree = absolutive ? objPerson : subjPerson;
    let cell = null;
    /**
     * The mood (morphology/moods.js): a command and "don't" take the
     * language's own command and prohibitive forms; "let's", "let him" and
     * wishes its irrealis (Latin eāmus, Turkish gidelim), else its word for
     * "let" with the present, else the present; "would" its subjunctive, else
     * the future or present.
     */
    const mood = c.mood || 'IND';
    const addressee = c.addressee || (opts.addressee === 'several' ? 'PL' : 'SG');
    const pre = [], post = [];
    let proh = null, dropSubject = false;
    const hortWord = () => { const h = state.entries.find((x) => x.mood === 'HORT' && !x.retired); return h ? makeWord(state, h, null, 'HORT') : null; };
    if (mood === 'IMP' || mood === 'PROH') {
        if (mood === 'PROH') { proh = prohibitiveForm(state, cls, { addressee, polite }); cell = proh.cell; }
        else cell = commandCell(state, cls, { addressee, polite });
        // a polite "you" from "he" or "they" is said after the verb: cante usted, singen Sie
        if (polite && /^3/.test(polite.person)) { const pw = lookup(state, 'you (polite)'); if (pw) post.push(makeWord(state, pw, null, 'you.POL')); }
    } else if (mood === 'HORT' || mood === 'JUSS' || mood === 'OPT') {
        const person = mood === 'HORT' ? '1PL' : subjPerson;
        cell = irrealisCell(state, cls, person);
        if (cell && mood === 'HORT') dropSubject = true;
        if (!cell) {
            const h = hortWord();
            if (h) (syntax.auxiliary === 'VAux' ? post : pre).push(h);
            cell = cells.has(`PRS.${person}`) ? `PRS.${person}` : null;
        }
    } else if (mood === 'IRR' && cats.moods?.irrealis?.series === 'SBJV' && irrealisCell(state, cls, subjPerson)) {
        cell = irrealisCell(state, cls, subjPerson);
    } else {
        const t = mood === 'IRR' ? (tenses.has('FUT') ? 'FUT' : 'PRS') : tense;
        // polysynthetic: subject and object on the verb
        const trans = objPerson && !incorporated && !/PL$/.test(subjPerson) && !/PL$/.test(objPerson) ? `${t}.${subjPerson}>${objPerson}` : null;
        if (trans && cells.has(trans)) cell = trans;
        else if (cells.has(`${t}.${agree}`)) cell = `${t}.${agree}`;
        else if (cells.has(`PRS.${agree}`)) cell = `PRS.${agree}`;
        /**
         * A pronoun subject the verb already names is left unsaid while the
         * same subject goes on, and said when it changes: Spanish "yo leo,
         * leo mucho", Turkish okuyorum, Swahili ninasoma "I read" (DJ, 19
         * Oct 2026: "you pick"). Only where the agreement tells the persons
         * apart (WALS 101A's subject affixes); a polite "you" is still said
         * (usted lee).
         */
        if (cell && !absolutive && c.subject?.pron && !c.subject.and && !(opts.polite && /^you/.test(c.subject.pron.gloss))
            && opts.discourse?.last === subjectKey(c) && subjectAgreement(state).rich) dropSubject = true;
    }
    // a second verb ("to buy bread") is said bare, as the citation form
    if (c.infinitive) cell = null;
    let verb = makeWord(state, e, cell, gloss, { verb: true });
    if (cell && cell.includes('>')) verb.objectOnVerb = true;
    if (cell && isMoodCell(cell)) verb.gloss = verb.gloss.replace(cell, cellLabel(cats, cell));
    // A tense cell that fell together with the present (as English "put" is
    // both) is the present's form, but it still says the past: gloss it so.
    if (mood === 'IND' && cell === `PRS.${agree}` && tense !== 'PRS') verb.gloss = verb.gloss.replace(`PRS.${agree}`, `${tense}.${agree}`);
    // negation: "don't" with a word of its own where the language has one
    const specialNeg = proh && proh.neg !== 'normal';
    const notE = c.neg && !specialNeg ? lookup(state, 'not') : null;
    const not = notE ? makeWord(state, notE, null, 'not') : null;
    const neg = c.neg && !specialNeg ? syntax.negation || 'before' : null;
    if (c.neg && !specialNeg && !not) missing.add('not');
    if (specialNeg) {
        const m = state.entries.find((x) => x.mood === 'PROH' && !x.retired);
        const pw = m ? makeWord(state, m, null, 'PROH') : null;
        const where = proh.neg === 'auxiliary' ? 'before' : (proh.strategy || syntax.negation || 'before');
        if (pw && where === 'prefix') verb = fuse(state, pw, verb, `PROH-${verb.gloss}`);
        else if (pw && where === 'suffix') verb = fuse(state, verb, pw, `${verb.gloss}-PROH`);
        else if (pw && where === 'after') post.unshift(pw);
        else if (pw) pre.unshift(pw);
    }
    if (not && neg === 'prefix') verb = fuse(state, not, verb, `NEG-${verb.gloss}`);
    if (not && neg === 'suffix') verb = fuse(state, verb, not, `${verb.gloss}-NEG`);
    /**
     * A negative verb (Finnish en tule "I do not come", et tule, ei tule):
     * "not" takes the endings the verb would have had, the verb's own class's,
     * and the verb stands bare beside it (the connegative); a command takes
     * the negative verb's command form (Finnish älä tule "don't come"). Before
     * the verb where auxiliaries go before it, else after.
     */
    let negVerb = null;
    if (not && neg === 'aux' && cell && cells.has(cell)) {
        negVerb = { ...makeWord(state, { ...notE, pos: 'v', class: cls }, cell, 'NEG'), verb: true };
        if (isMoodCell(cell)) negVerb.gloss = negVerb.gloss.replace(cell, cellLabel(cats, cell));
        if (mood === 'IND' && cell === `PRS.${agree}` && tense !== 'PRS') negVerb.gloss = negVerb.gloss.replace(`PRS.${agree}`, `${tense}.${agree}`);
        verb = { ...makeWord(state, e, null, gloss), gloss: `${shortGloss(gloss)}.CNG` };
    }
    /**
     * How the speaker knows (morphology/evidentials.js), on statements only:
     * as cued in the English or chosen in the options; otherwise a statement
     * is read as first-hand, which shows only where the language marks
     * first-hand obligatorily (a direct ending on the past, Quechua -mi).
     */
    let evidParticle = null, evidUnsaid = null;
    if (mood === 'IND' && !c.question && !c.infinitive) {
        const wanted = c.evidence || (opts.evidence && opts.evidence !== 'auto' ? opts.evidence : null);
        const term = wanted ? chooseTerm(cats, wanted) : null;
        const auto = !wanted ? chooseTerm(cats, 'seen') : null;
        const use = term || (auto && auto.coding === 'affix' && tense === 'PST' ? auto : null);
        if (wanted && !term && wanted !== 'seen') evidUnsaid = wanted;
        if (use) {
            const label = use.term === 'NFH' ? 'NFH' : use.term;
            if (use.coding === 'particle' || use.coding === 'affix') {
                const m = state.entries.find((x) => x.id === use.marker && !x.retired);
                const mw = m ? makeWord(state, m, null, label) : null;
                if (mw && use.coding === 'affix') verb = m.bound === 'prefix' ? fuse(state, mw, verb, `${label}-${verb.gloss}`) : fuse(state, verb, mw, `${verb.gloss}-${label}`);
                else if (mw) evidParticle = { word: mw, position: use.position || 'final' };
            } else if (use.coding === 'tense' && (tense === 'PST' || tense === 'PRF' || tense === 'PFV') && !use.byContrast) {
                const nfh = `${use.slot}.${subjPerson}`;
                if (cells.has(nfh)) { verb = { ...makeWord(state, e, nfh, gloss, { verb: true }) }; verb.gloss = verb.gloss.replace(nfh, `NFH.${subjPerson}`); }
                else evidUnsaid = wanted;
            } else if (use.coding === 'modal') {
                const irr = `IRR.${subjPerson}`;
                if (cells.has(irr)) { verb = { ...makeWord(state, e, irr, gloss, { verb: true }) }; verb.gloss = verb.gloss.replace(irr, `SBJV.${subjPerson}.REP`); }
            }
        }
    }
    // a question ending on the verb (on the negative verb where there is one: Finnish etkö tule? "don't you come?")
    const qE = c.question ? lookup(state, 'question particle') : null;
    if (qE && syntax.polar === 'verb-suffix') {
        if (negVerb) negVerb = { ...fuse(state, negVerb, makeWord(state, qE, null, 'Q'), `${negVerb.gloss}-Q`), verb: true };
        else verb = fuse(state, verb, makeWord(state, qE, null, 'Q'), `${verb.gloss}-Q`);
    }
    words.push(...pre);
    // a negative verb that could take no endings (the verb has none here) is a "not" before it
    if (not && (neg === 'before' || (neg === 'aux' && !negVerb))) words.push(not);
    if (not && neg === 'double') words.push(not);
    if (negVerb && syntax.auxiliary !== 'VAux') words.push(negVerb);
    words.push(verb);
    if (negVerb && syntax.auxiliary === 'VAux') words.push(negVerb);
    if (not && neg === 'after') words.push(not);
    if (not && neg === 'double') {
        const nothing = lookup(state, 'nothing');
        if (nothing) words.push(makeWord(state, nothing, null, 'NEG2'));
    }
    words.push(...post);
    // "I want to go", "I can see": the second verb, bare
    for (const g of [c.complement, c.complement2].filter(Boolean)) {
        const ce = lookup(state, g);
        words.push(ce ? makeWord(state, ce, null, g) : (missing.add(g), foreign(g)));
    }
    return { words, verbAt: words.indexOf(verb), incorporated, objectOnVerb: !!verb.objectOnVerb, dropSubject, evidParticle, evidUnsaid };
}

const SLOTS = dict({
    SVO: ['S', 'V', 'O', 'X'], SOV: ['S', 'O', 'X', 'V'], VSO: ['V', 'S', 'O', 'X'],
    VOS: ['V', 'O', 'X', 'S'], OVS: ['O', 'X', 'V', 'S'], OSV: ['O', 'X', 'S', 'V'],
});

/** Weather verbs and the noun each is made from; and the adjectives the weather is said in. */
const WEATHER = dict({ 'rain (v)': 'rain', 'snow (v)': 'snow', 'thunder (v)': 'thunder', 'hail (v)': 'hail', rain: 'rain', snow: 'snow' });
const WEATHER_ADJS = new Set(['cold', 'hot', 'warm', 'cool', 'windy', 'dark', 'cloudy', 'sunny', 'wet', 'dry']);
const bareNP = (head) => ({ det: 'def', num: null, quant: null, adjs: [], head, pron: null, possessor: null, plural: false, and: null, proper: null });
const hasThing = (np) => !!np && !!(np.head || np.pron || np.proper || np.unknown);

/**
 * A clause of being, having or weather recast as this language says it
 * (syntax/predication.js): a different verb or subject, a possessor or a
 * topic put first, an adjective made the verb, or no verb at all. A language
 * with none of these set (Lastnu, built by its own rules) is left as it is.
 */
function recast(state, c) {
    const syntax = state.syntax || {};
    const itSubject = c.subject?.pron?.gloss === 'it' && !c.subject.and && !c.object;
    const present = c.tense === 'PRS';
    const indicative = (!c.mood || c.mood === 'IND') && !c.imperative && !c.infinitive;
    const third = !c.subject?.pron || /^3/.test(c.subject.pron.person || '3');
    // no verb "is": in the present, and for some only of a third person
    const copulaFor = () => (!present || !indicative ? null
        : syntax.copula === 'zero' || (syntax.copula === 'zero-third' && third) ? 'zero'
            : syntax.copula === 'pronoun' ? 'pronoun' : null);
    const withCopula = (k) => { const copula = copulaFor(); return copula ? { ...k, copula } : k; };

    // "it rains"
    const noun = WEATHER[c.verb];
    if (noun && itSubject && indicative && syntax.weather && syntax.weather !== 'dummy') {
        if (syntax.weather === 'bare') return { ...c, subject: null };
        if (!lookup(state, noun)) return c;
        if (syntax.weather === 'sky') return lookup(state, 'sky') ? { ...c, subject: bareNP('sky') } : c;
        if (syntax.weather === 'cognate') return { ...c, subject: bareNP(noun) };
        // thunder does not fall
        const verb = syntax.weather === 'falls' && noun !== 'thunder' ? 'fall' : 'come';
        return lookup(state, verb) ? { ...c, subject: bareNP(noun), verb } : c;
    }

    // "there is a house"
    if (c.existential) {
        if (syntax.existential === 'have') return { ...c, verb: 'have', subject: null, object: c.subject, existential: false };
        return syntax.locative && syntax.locative !== 'be' && c.obliques.length && lookup(state, syntax.locative) ? { ...c, verb: syntax.locative } : c;
    }

    // "I have a dog"
    if (c.verb === 'have' && indicative && syntax.possession && syntax.possession !== 'have' && hasThing(c.subject) && hasThing(c.object)
        && !c.objectGap && !c.complement && !c.wh && !c.predicate && !c.said) {
        const owned = c.object, owner = c.subject;
        if (syntax.possession === 'comitative') return { ...c, verb: 'be', object: null, obliques: [{ prep: 'with', np: owned }, ...c.obliques] };
        if (syntax.possession === 'genitive') {
            if (owned.possessor || !owned.head) return c;
            return withCopula({ ...c, verb: 'be', object: null, subject: { ...owned, det: null, possessor: owner } });
        }
        const front = syntax.possession === 'topic' ? { np: owner, role: 'subject', cases: ['NOM', 'ABS'], adp: null }
            : { np: owner, role: 'oblique', cases: ['LOC', 'DAT'], adp: 'at' };
        return withCopula({ ...c, verb: 'be', object: null, subject: owned, front });
    }

    if (c.verb !== 'be') return c;
    const adj = c.predicate?.adj;
    // "it is cold"
    if (adj && itSubject && WEATHER_ADJS.has(adj) && indicative && syntax.weather && syntax.weather !== 'dummy') {
        const sky = syntax.weather === 'sky' && lookup(state, 'sky');
        c = { ...c, subject: sky ? bareNP('sky') : null };
    }
    if (adj || c.predicate?.np) {
        if (adj && syntax.adjectivePredicate === 'verbal' && indicative && !c.wh && lookup(state, adj)) return { ...c, verb: adj, adjVerb: true };
        return withCopula(c);
    }
    // being somewhere
    if (c.obliques.length || c.wh === 'where' || c.adverbs.includes('here') || c.adverbs.includes('there')) {
        if (syntax.locative && syntax.locative !== 'be') return lookup(state, syntax.locative) ? { ...c, verb: syntax.locative } : c;
        return withCopula(c);
    }
    return c;
}

/** A clause said with no verb "be": nothing, or a pronoun for it, with "not" and a question ending as words. */
function renderCopula(state, c, opts) {
    const words = [];
    const say = (gloss, shown, extra) => { const e = lookup(state, gloss); if (e) words.push(makeWord(state, e, null, shown, extra)); else opts.missing.add(gloss); };
    if (c.neg) say('not', 'not');
    if (c.copula === 'pronoun') say('that', 'COP', { verb: true });
    if (c.question && state.syntax.polar === 'verb-suffix') say('question particle', 'Q');
    return { words, verbAt: -1, incorporated: false, dropSubject: false, evidParticle: null, evidUnsaid: null };
}

/** One clause in one language: -> words in order. */
/** Who a clause is about, for the pronouns of the next one: a pronoun's person, else a full noun phrase. */
function subjectKey(c) {
    if (!c?.subject || c.imperative) return null;
    return c.subject.pron && !c.subject.and ? `pron:${c.subject.pron.gloss}` : 'np';
}

function renderClause(state, c, opts) {
    // "let's": every "we" in the clause takes in the listener ("let's go to our house")
    if (c.hortative && (!opts.we || opts.we === 'auto')) opts = { ...opts, we: 'inclusive' };
    const syntax = state.syntax || {};
    c = recast(state, c);
    const transitive = !!c.object;
    const v = c.copula ? renderCopula(state, c, opts) : renderVerb(state, c, opts);
    // a subject shared with the clause before is not said again
    let S = c.imperative || c.subjectShared || v.dropSubject ? [] : renderNP(state, c.subject, 'subject', { ...opts, transitive });
    /**
     * A subject pronoun turned clitic (morphology/pronouns.js): worn down, on
     * its host. On the verb or the tense word it stays where the subject
     * stands; on a variable host it goes after the first word of the clause.
     */
    const sub = state.paradigm?.categories?.pronouns?.subject;
    let secondPosition = null;
    if (sub?.stage === 'clitic' && c.subject?.pron && !c.subject.and && S.length === 1 && S[0].form?.length > 1) {
        const form = reduce(S[0].form, state.phonotactics, 'prefix');
        const cl = { ...S[0], form, ipa: wordToIpa(form), spelling: state.romanisation.spell(form), gloss: `${S[0].gloss}=`, clitic: sub.host };
        if (sub.host === 'second') { secondPosition = cl; S = []; } else S = [cl];
    }
    // an object built into the verb is not said again
    const O = v.incorporated || c.objectGap ? [] : renderNP(state, c.object, 'object', opts);
    let P = [];
    if (c.predicate?.adj) {
        const say = (g) => { const e = lookup(state, g); return e ? makeWord(state, e, null, g) : (opts.missing.add(g), foreign(g)); };
        // an adjective that is the verb is said there, its "very" still beside it
        P = [...(c.veryPredicate ? [say('very')] : []), ...(c.adjVerb ? [] : [say(c.predicate.adj)])];
        for (const m of c.predicate.more || []) P.push(say(m.link), say(m.adj));
    } else if (c.predicate?.np) P = renderNP(state, c.predicate.np, 'predicate', opts);
    const X = [];
    if (c.recipient) X.push(...renderNP(state, c.recipient, 'oblique', { ...opts, cases: ['DAT', 'ALL'], adp: 'towards' }));
    for (const { prep, np, join } of c.obliques) {
        const p = PREPS[prep] || { cases: [], adp: prep };
        const je = join && lookup(state, join);
        if (je) X.push(makeWord(state, je, null, join));
        const cases = prep === 'to' && MOTION.has(c.verb) ? p.motionCases : prep === 'with' && np.pron ? ['COM', 'INS'] : p.cases;
        X.push(...renderNP(state, np, 'oblique', { ...opts, cases, adp: p.adp }));
    }
    // what is said or thought, after the rest of what the verb governs (and so, in a verb-final language, before the verb: Japanese ... to itta)
    // but where the word that opens it comes first in a verb-last language, it is put after the verb that says (Persian ke, Hindi ki)
    let after = null;
    if (c.said) {
        const how = complementiserFor(state);
        if (how.word && !how.final && !c.said.wh && /^(SOV|OSV|OVS)$/.test(state.syntax?.order || '')) after = renderClause(state, c.said, opts);
        else X.push(...renderClause(state, c.said, opts));
    }
    for (const sc of c.scores || []) X.push(proper(sc));
    // "to buy bread": the second verb bare, with what it governs; a purpose with the language's "for" on its adpositions' side (Latin ad, Japanese tame ni)
    if (c.purpose) {
        const pw = renderClause(state, c.purpose, opts);
        const fe = c.purposeKind === 'purpose' ? lookup(state, 'for') : null;
        const f = fe ? makeWord(state, fe, null, 'for') : null;
        X.push(...(f ? (orderOf(syntax, 'adposition') === 'postposition' ? [...pw, f] : [f, ...pw]) : pw));
    }
    const adverbs = c.adverbs.map((w) => {
        const e = lookup(state, w);
        return e ? makeWord(state, e, null, w) : (opts.missing.add(w), foreign(w));
    });
    // the order
    const order = SLOTS[syntax.order] || SLOTS.SVO;
    const slot = { S, V: v.words, O: [...O, ...P], X };
    // in a verb-final language the obliques come before the verb (already in
    // the SOV/OSV patterns); in the rest after the object
    let words = [];
    for (const k of order) words.push(...slot[k]);
    // a wh-word: at the front where questions front it (syntax.question
    // 'initial'), else in its place
    // (a fronted wh-word goes before the clause's adverbs too: "why did you leave so early?")
    let whFront = [];
    if (c.wh && c.whNP) {
        // "how many children", "whose house": the whole phrase first where questions put their wh-word first
        const front = c.object === c.whNP ? O : c.predicate?.np === c.whNP ? P : c.subject === c.whNP ? S : [];
        if (syntax.question !== 'final' && front.length) { whFront = front; words = words.filter((w) => !front.includes(w)); }
    } else if (c.wh) {
        const whE = lookup(state, c.wh);
        const wh = whE ? makeWord(state, whE, null, c.wh) : (opts.missing.add(c.wh), foreign(c.wh));
        // "how old": the quality goes with it
        const withAdj = c.whAdj && c.predicate?.adj === c.whAdj ? P : [];
        if (syntax.question === 'final') words = [...words, wh];
        else { whFront = [wh, ...withAdj]; words = words.filter((w) => !withAdj.includes(w)); }
    }
    // "at me", "as for me": the possessor first
    const front = c.front ? renderNP(state, c.front.np, c.front.role, { ...opts, cases: c.front.cases, adp: c.front.adp }) : [];
    words = [...whFront, ...adverbs, ...front, ...words];
    // an evidential particle: at the end, after the first word, or first (Tibetan, Quechua)
    if (v.evidParticle) {
        const { word, position } = v.evidParticle;
        if (position === 'initial') words = [word, ...words];
        else if (position === 'second' && words.length > 1) words = [...words.slice(0, 1), word, ...words.slice(1)];
        else words = [...words, word];
    }
    // a yes-no question
    if (c.question) {
        const qE = lookup(state, 'question particle');
        const q = qE ? makeWord(state, qE, null, 'Q') : null;
        if (syntax.polar === 'particle-final' && q) words = [...words, q];
        else if (syntax.polar === 'particle-initial' && q) words = [q, ...words];
        else if (syntax.polar === 'particle-second' && q) words = [...words.slice(0, 1), q, ...words.slice(1)];
        else if (syntax.polar === 'inversion') {
            const vi = words.findIndex((w) => w.verb);
            if (vi > 0) words = [words[vi], ...words.slice(0, vi), ...words.slice(vi + 1)];
        }
    }
    // the clause's link word, and any greeting
    const pre = [];
    for (const g of c.interjections) {
        const e = lookup(state, g);
        pre.push(e ? makeWord(state, e, null, g) : (opts.missing.add(g), foreign(g)));
    }
    const post = [];
    if (c.comp && !c.wh) {
        // the word that says a clause is what was said (complementiserFor), first in it or last (a question within has its wh-word)
        const how = complementiserFor(state);
        const e = how.word ? lookup(state, how.word) : null;
        if (e) (how.final ? post : pre).push(makeWord(state, e, null, 'COMP'));
    } else if (c.link && !c.comp) {
        const e = lookup(state, LINK_WORDS[c.link] ?? c.link);
        if (e) pre.push(makeWord(state, e, null, c.link));
    }
    // a subject clitic on a variable host: after the clause's first word (Warlpiri, Polish)
    if (secondPosition) words = words.length ? [words[0], secondPosition, ...words.slice(1)] : [secondPosition];
    // the next clause's pronoun is left unsaid if it is about the same one
    if (opts.discourse && !c.imperative) opts.discourse.last = subjectKey(c);
    return [...pre, ...words, ...post, ...(after || [])];
}

/**
 * How a language marks what is said or thought (31 Oct 2026): first in the
 * clause where its complementisers open their clauses (English that,
 * German dass, Arabic anna), last where they close them (Japanese to,
 * Korean -ko; syntax/parameters.js). The word is "that" (English, German,
 * from the demonstrative), or "say" (Ewe bé, Thai wâa, Korean -ko, Japanese
 * to as a quotative: the commonest source in Africa and Asia), or none, the
 * clause set beside the verb (Mandarin, and English "I think he came").
 * Which is the language's own, drawn from its id.
 */
const COMP_STRATEGY = new WeakMap();
export function complementiserFor(state) {
    if (COMP_STRATEGY.has(state)) return COMP_STRATEGY.get(state);
    const final = orderOf(state.syntax || {}, 'complementiser') === 'final';
    const x = derive(`${state.langId}`, 'complementiser').float(0, 1);
    const word = final ? (x < 0.5 ? 'say' : x < 0.8 ? 'that' : null) : (x < 0.55 ? 'that' : x < 0.8 ? 'say' : null);
    const how = { final, word: word && lookup(state, word) ? word : null };
    COMP_STRATEGY.set(state, how);
    return how;
}

/**
 * Translate English into one language as it stands in `state`.
 * -> { sentences: [{ english, spelling, ipa, gloss, words }], missing }.
 */
export function translate(state, englishOrAnalysis, options = {}) {
    const analysis = typeof englishOrAnalysis === 'string' ? analyseEnglish(englishOrAnalysis) : englishOrAnalysis;
    const missing = new Set(analysis.missing);
    const byId = new Map(state.entries.map((e) => [e.id, e]));
    // options.polite: speak politely; options.we: 'inclusive', 'exclusive' or (by the sentence) 'auto'
    // who the text is about so far, sentence to sentence (renderClause)
    const discourse = { last: null };
    const sentences = analysis.sentences.map((s) => {
        const ctx = { missing, byId, discourse, polite: !!options.polite, we: options.we || 'auto', addressee: options.addressee || 'auto', evidence: options.evidence || 'auto' };
        const clauses = s.clauses.map((c) => renderClause(state, c, ctx));
        /**
         * Where the language has no evidential for what the English says (or
         * the options ask), it is said in words: "they say", "it seems".
         */
        const unsaid = s.clauses.some((c) => c.evidence) && clauses.length && s.clauses.every((c) => !c.evidence || unsaidFor(state, c, ctx));
        if (unsaid) {
            const kind = s.clauses.find((c) => c.evidence).evidence;
            const frame = kind === 'reported'
                ? { link: null, subject: { det: null, num: null, quant: null, adjs: [], head: null, pron: { gloss: 'they', person: '3PL' }, possessor: null, plural: false, and: null, proper: null }, object: null, recipient: null, predicate: null, obliques: [], adverbs: [], verb: 'say', tense: 'PRS', neg: false, question: false, wh: null, imperative: false, interjections: [], complement: null }
                : { link: null, subject: { det: null, num: null, quant: null, adjs: [], head: null, pron: { gloss: 'it', person: '3SG' }, possessor: null, plural: false, and: null, proper: null }, object: null, recipient: null, predicate: null, obliques: [], adverbs: [], verb: 'seem', tense: 'PRS', neg: false, question: false, wh: null, imperative: false, interjections: [], complement: null };
            clauses.unshift(renderClause(state, frame, ctx));
        }
        // the person called ("Children, eat!"), in the vocative where there is one
        if (s.vocative) {
            const voc = renderNP(state, s.vocative, 'oblique', { ...ctx, cases: ['VOC', 'NOM', 'ABS'], adp: null });
            if (voc.length) { if (s.vocativeAt === 'end') clauses.push(voc); else if (s.vocativeAt === 'second' && clauses.length) clauses.splice(1, 0, voc); else clauses.unshift(voc); }
        }
        const words = clauses.flat();
        const spelling = clauses.map((ws) => ws.map((w) => w.spelling).join(' ')).filter(Boolean).join(', ');
        return {
            english: s.english,
            spelling: spelling ? `${spelling[0].toUpperCase()}${spelling.slice(1)}${s.question ? '?' : s.english.endsWith('!') ? '!' : '.'}` : '',
            ipa: clauses.map((ws) => ws.map((w) => w.ipa).join(' ')).join(' | '),
            gloss: clauses.map((ws) => ws.map((w) => w.gloss).join(' ')).join(' | '),
            words,
        };
    });
    return { sentences, missing: [...missing].filter((w) => !/^[A-Z]/.test(w)) };
}

/** How this language does the things a translation shows, for the panel. */
export function grammarNotes(state) {
    const s = state.syntax || {};
    const cats = state.paradigm?.categories || {};
    const notes = [];
    notes.push(`word order ${s.dominant === false ? `free (${s.order} commonest)` : s.order}`);
    notes.push(s.adjective === 'mixed' ? 'adjectives before or after the noun' : s.adjective === 'NAdj' ? 'adjectives after the noun' : 'adjectives before the noun');
    notes.push(s.genitive === 'mixed' ? 'possessor before or after the noun' : s.genitive === 'NGen' ? 'possessor after the noun' : 'possessor before the noun');
    notes.push(cats.cases?.length ? `${cats.cases.length === 1 ? 'one case' : `${cats.cases.length} cases`} (${cats.cases.join(', ')})` : 'no cases');
    notes.push(s.adposition === 'mixed' ? 'adpositions before and after' : s.adposition === 'postposition' ? 'postpositions' : 'prepositions');
    if (cats.tenses?.length) notes.push(`verb forms: ${cats.tenses.join(', ')}`);
    else notes.push('no verb endings');
    if (cats.tenses?.includes('REM')) notes.push('a recent past (PST) and a remote one (REM)');
    if (cats.personPosition === 'prefix') notes.push(`person markers before the verb stem${cats.tensePosition === 'prefix' ? ', tense after them' : ', tense after the stem'}`);
    if (cats.agreement === 'absolutive') notes.push('the verb agrees with the absolutive: an intransitive verb with its subject, a transitive one with its object');
    if (subjectAgreement(state).rich && !cats.pronouns?.subject && cats.agreement !== 'absolutive') notes.push('a pronoun subject the verb already names is left unsaid');
    const rel = relativeStrategy(state);
    const relWord = (g) => { const e = lookup(state, g); return e ? `"${spellEntry(state, e)}" (its ${g === 'place' ? 'word for "place"' : `"${g}"`})` : ''; };
    notes.push(`relative clauses ${rel.before ? 'before' : 'after'} the noun, ${rel.marker === 'pronoun' ? 'with a relative pronoun in the case of its gap (its "who" and "which")'
        : rel.marker ? `with ${relWord(rel.marker)}${rel.before ? ' after them' : ' first'}${rel.resumptive ? ' and a pronoun where an object is left' : ''}` : 'with nothing to mark them but the gap'}`);
    const comp = complementiserFor(state);
    notes.push(`what is said or thought ${comp.word ? `${comp.final ? 'closed' : 'opened'} by ${relWord(comp.word)}` : 'set beside the verb with no word to mark it'}`);
    notes.push('no passive: "the king was killed" is said "they killed the king"');
    if (s.numeral === 'NNum') notes.push('numerals after the noun');
    if (s.demonstrative === 'NDem') notes.push('"this" and "that" after the noun');
    notes.push(describeArticles(cats));
    notes.push(...describePredication(s));
    const md = describeMoods(cats);
    if (md) notes.push(md);
    const ev = describeEvidentials(cats);
    if (ev) notes.push(`${ev} (English does not say how the speaker knows: a plain statement is read as first-hand)`);
    const prn = describePronouns(cats.pronouns);
    if (prn) notes.push(prn);
    const clf = cats.classifiers;
    if (clf) notes.push(`${clf.use} numeral classifiers (${clf.classes.length})${clf.bound ? ' as endings on the numeral' : ''}${clf.withDem ? ', with "this" and "that" too' : ''}${clf.definite ? ', alone for "the"' : ''}`);
    return notes;
}
