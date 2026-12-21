/**
 * Reading back (31 Oct 2026): the translator's other way round. Text in a
 * language, as its spelling writes it, read word by word into what each word
 * is: its meaning and the form it stands in (king.NOM.SG, see-PST.3SG), with
 * the other readings where a spelling is shared, and the sentence said back in
 * plain English word by word, in the language's own order.
 *
 * Every form the language has is known by spelling: each word's own, and
 * each cell of its paradigm made as the translator makes it (sentence.js
 * inflect, the class the translator would give it), so a translation reads
 * back to the words it was made of. An affix the translator fuses on (a "not"
 * before the verb, a question ending, an article on the noun) is taken off
 * where the rest is a word. A word it does not know stays as written; one with
 * a capital is taken for a name.
 *
 *   readBack(state, text) -> { sentences: [{ text, words: [{ word, readings, name }], english }] }
 */

import { inflect } from './sentence.js';
import { reduce } from '../morphology/grammaticalisation.js';
import { spellEntry } from '../phonology/romanise.js';
import { classFor, shortGloss, englishPast, englishPlural, relativeStrategy, complementiserFor } from './translate.js';
import { monthNames } from '../lexicon/calendar.js';
import { dict } from '../own.js';

// (one way of writing each accented letter: ë typed as e and a diaeresis is the ë the spelling has)
const lower = (s) => s.normalize('NFC').toLocaleLowerCase();

/**
 * Which of a spelling's readings comes first: the grammar's own words (an
 * article, "not", a question ending, a pronoun, a preposition) before the
 * rest, as a text is mostly made of them; then the core word for a meaning,
 * a form only an ending makes, a common word before a rare one; a derived
 * word or a loan after the plain word it shares a spelling with.
 */
const GRAMMAR_POS = new Set(['pron', 'dem', 'conj', 'adp', 'part', 'interrog', 'quant', 'num', 'art', 'neg', 'clf']);
/** The grammar's markers: articles, classifiers, moods, evidentials, "not" and the question ending. */
const marker = (e) => !!(e.article || e.mood || e.evidential || e.classifier || ['not', 'question particle'].includes(e.gloss));
/** The verbs any text is fullest of, likelier than a rarer one of the same spelling ("'ĩ" is "is" before it is "spits"). */
const COMMONEST = new Set(['be', 'have', 'do', 'say', 'go', 'come', 'make', 'give', 'take', 'see', 'know', 'become', 'can', 'want', 'live', 'find', 'hold', 'win']);
function likelihood(r) {
    const e = r.entry;
    return (marker(e) ? 4 : 0) + (GRAMMAR_POS.has(e.pos) ? 2 : 0) + (e.core ? 1 : 0) + (e.pos === 'v' && COMMONEST.has(e.gloss) ? (e.gloss === 'be' ? 3 : 1.5) : 0)
        // (a shared form read in the third person, as most of a text is about someone else)
        + (r.inflected ? 1 : 0) + (!r.inflected ? (r.cell ? -0.1 : 0) : /3SG$/.test(r.cell ?? '') ? 0.2 : /3PL$/.test(r.cell ?? '') ? 0.15 : 0) + Math.min(0.6, (e.zipf ?? 0) * 100) - (e.derivedFrom || /\+/.test(e.id) ? 1 : 0) - (/^loan:/.test(e.id) ? 0.5 : 0) - (e.wider ? 0.2 : 0);
}
/** The person and number a reading of a noun or pronoun stands in, as a verb agrees with it ("king.NOM.SG": 3SG). */
const PERSONS = dict({ I: '1SG', we: '1PL', 'we (inclusive)': '1PL', 'you (sg)': '2SG', 'you (polite)': '2SG', 'you (pl)': '2PL', he: '3SG', she: '3SG', it: '3SG', they: '3PL' });
const personOf = (r) => (r.entry.pos === 'pron' ? PERSONS[r.entry.gloss] ?? null : r.entry.pos === 'n' ? (/(^|\.)PL$/.test(r.cell ?? '') ? '3PL' : '3SG') : null);
/** A verb in a form that says who and when ("see-PST.3SG"): a clause has one. */
const finite = (r) => r?.entry.pos === 'v' && /\d(SG|PL)|^IMP|^PROH/.test(r.cell ?? '');

/** Every spelled form of the language -> its readings. Kept per state. */
const INDEX = new WeakMap();
export function formIndex(state) {
    if (INDEX.has(state)) return INDEX.get(state);
    const classes = state.paradigm?.classes || {};
    // inflect finds the class's exemplar among the entries: give it only those, so each call is quick
    const exemplars = Object.values(classes).map((c) => state.entries.find((e) => e.id === c.exemplarId)).filter(Boolean);
    const lite = { ...state, entries: exemplars };
    const forms = new Map();
    // (a subject pronoun worn down to a clitic, as the translator wears it: "ùx", they)
    const clitic = state.paradigm?.categories?.pronouns?.subject?.stage === 'clitic';
    const add = (spelling, reading) => {
        if (!spelling) return;
        const k = lower(spelling);
        if (!forms.has(k)) forms.set(k, []);
        const list = forms.get(k);
        if (!list.some((r) => r.entry.id === reading.entry.id && r.cell === reading.cell)) list.push(reading);
    };
    for (const e of state.entries) {
        // (an article or another marker is kept with its paradigm; any other such entry is a paradigm's own form, not a word)
        if (e.retired || (e.paradigm && !marker(e)) || !e.form?.length) continue;
        const base = spellEntry(state, e);
        add(base, { entry: e, cell: null, inflected: false });
        const cls = classFor(state, ['who', 'which'].includes(e.gloss) ? { ...e, pos: 'pron' } : e);
        for (const cell of Object.keys(classes[cls]?.cells || {})) {
            const f = inflect({ ...e, class: cls }, cell, lite);
            if (!f?.length) continue;
            const sp = state.romanisation.spell(f);
            add(sp, { entry: e, cell, inflected: lower(sp) !== lower(base) });
            if (clitic && e.pos === 'pron' && /^(NOM|ABS)\./.test(cell) && f.length > 1) add(state.romanisation.spell(reduce(f, state.phonotactics, 'prefix')), { entry: e, cell, inflected: true });
        }
        if (clitic && e.pos === 'pron' && e.form.length > 1) add(state.romanisation.spell(reduce(e.form, state.phonotactics, 'prefix')), { entry: e, cell: null, inflected: true });
    }
    // the months, as the calendar names them and the translator declines them (as "moon" is)
    const moon = state.entries.find((e) => e.gloss === 'moon' && !e.retired && !e.paradigm);
    monthNames(state).forEach((m, i) => {
        if (m.missing || !moon) return;
        const e = { ...moon, id: `month:${i + 1}`, gloss: `${m.english} (${m.meaning})`, form: m.form, month: m.english, core: true };
        add(m.spelling, { entry: e, cell: null, inflected: false });
        const cls = classFor(state, moon);
        for (const cell of Object.keys(classes[cls]?.cells || {})) {
            const f = inflect({ ...e, class: cls }, cell, lite);
            if (f?.length) add(state.romanisation.spell(f), { entry: e, cell, inflected: lower(state.romanisation.spell(f)) !== lower(m.spelling) });
        }
    });
    for (const list of forms.values()) list.sort((a, b) => likelihood(b) - likelihood(a));
    // the bound words the translator fuses on: "not", the question ending, the articles, the moods, the evidentials
    // (each by its own spelling and as the sounds spell it: a language whose spelling stood still writes the word alone the
    // old way, Arten's evidential "reqe", but a word fused on is spelled as it is said, "nanorone-rexe")
    const bound = state.entries.filter((e) => !e.retired && e.form?.length && marker(e))
        .flatMap((e) => [...new Set([lower(spellEntry(state, e)), lower(state.romanisation.spell(e.form))])].map((spelling) => ({ entry: e, spelling })))
        .filter((b) => b.spelling.length >= 1);
    const out = { forms, bound };
    INDEX.set(state, out);
    return out;
}

/** What a reading is called, the Leipzig way: "king.NOM.SG", "see-PST.3SG". */
export function readingGloss(r) {
    const e = r.entry;
    const g = e.article ? e.article : e.mood ? e.mood : e.evidential ? e.evidential : e.classifier ? (e.classifier === 'GEN' ? 'CLF' : `CLF.${e.classifier}`)
        : e.gloss === 'question particle' ? 'Q' : e.gloss === 'not' ? 'NEG' : shortGloss(e.gloss);
    return r.cell ? `${g}${r.inflected ? '-' : '.'}${r.cell}` : g;
}

/** A reading in plain English: "went", "kings", "will see". */
function plainEnglish(r) {
    if (r.entry.month) return r.entry.month;
    const g = shortGloss(r.entry.gloss).replace(/\s*\(.*\)$/, '');
    if (r.entry.article) return r.entry.article === 'DEF' ? 'the' : 'a';
    if (r.entry.gloss === 'question particle') return '?';
    // a classifier says nothing in English; an evidential and a mood say what their gloss says ("they say", "let")
    if (r.entry.classifier) return '';
    if (r.entry.evidential || r.entry.mood) return /\("([^"]+)"\)/.exec(r.entry.gloss)?.[1] ?? '';
    const cell = r.cell || '';
    if (r.entry.pos === 'v') {
        // "be" and "have" as English says them ("is", "were", "has"), and a third person's "-s"
        if (g === 'be' && /^(PRS|PST|REM|PFV)\./.test(cell)) return /^PRS/.test(cell) ? (/1SG$/.test(cell) ? 'am' : /3SG$/.test(cell) ? 'is' : 'are') : (/(1|3)SG$/.test(cell) ? 'was' : 'were');
        if (/^PRS\.3SG$/.test(cell)) return g === 'have' ? 'has' : /(s|x|z|ch|sh|o)$/.test(g) ? `${g}es` : /[^aeiou]y$/.test(g) ? `${g.slice(0, -1)}ies` : `${g}s`;
        if (/^PST|^REM|^PFV/.test(cell)) return englishPast(g);
        if (/^FUT/.test(cell)) return `will ${g}`;
        if (/^PRF/.test(cell)) return `has ${englishPast(g)}`;
        if (/^PROG/.test(cell)) return `${g.replace(/e$/, '')}ing`;
        if (/^IMP|^PROH/.test(cell)) return `${/^PROH/.test(cell) ? "don't " : ''}${g}!`;
        return g;
    }
    if (['n', 'pron'].includes(r.entry.pos) && /(^|\.)PL$/.test(cell) && r.entry.pos === 'n') return englishPlural(g);
    return g;
}

/** One word: its readings, whole or with a bound word taken off. */
function readWord(word, index) {
    const k = lower(word);
    const whole = index.forms.get(k);
    if (whole) return whole.map((r) => ({ ...r, gloss: readingGloss(r), english: plainEnglish(r) }));
    // a "not", an article, a question ending fused on (fuse() in translate.js)
    // (and one whose vowel the join wore away, as fuse() repairs two vowels meeting: "xrrò" + "ashahei'ew" is "xrrashahei'ew")
    const lastVowel = (s) => s.normalize('NFD').replace(/[aeiouy]\p{M}*$/iu, '').normalize('NFC');
    const firstVowel = (s) => s.normalize('NFD').replace(/^[aeiouy]\p{M}*/iu, '').normalize('NFC');
    for (const b of index.bound) {
        if (k.length <= b.spelling.length + 1) continue;
        const pres = [...new Set([b.spelling, lastVowel(b.spelling)])].filter((p) => p.length);
        const posts = [...new Set([b.spelling, firstVowel(b.spelling)])].filter((p) => p.length);
        const pre = pres.map((p) => (k.startsWith(p) ? index.forms.get(k.slice(p.length)) : null)).find(Boolean);
        const post = posts.map((p) => (k.endsWith(p) ? index.forms.get(k.slice(0, -p.length)) : null)).find(Boolean);
        const bg = readingGloss({ entry: b.entry, cell: null });
        // (a mood or an evidential worn on the word is said in brackets, as how it is said: "(I saw) stole")
        const be = b.entry.evidential || b.entry.mood ? `(${plainEnglish({ entry: b.entry, cell: null })})` : plainEnglish({ entry: b.entry, cell: null });
        if (pre) return pre.map((r) => ({ ...r, gloss: `${bg}-${readingGloss(r)}`, english: `${be} ${plainEnglish(r)}`, affix: b.entry }));
        if (post) return post.map((r) => ({ ...r, gloss: `${readingGloss(r)}-${bg}`, english: `${plainEnglish(r)} ${be}`, affix: b.entry }));
    }
    return [];
}

/**
 * The words that open a clause within a sentence's clause, or close one said
 * before what it is of: the relative clause's marker (after its noun, or before
 * it where the language puts the clause first) and the complementiser (after
 * the verb that says, or at the end of what was said), as the translator chose
 * them for the language.
 */
function joiners(state) {
    const rel = relativeStrategy(state), comp = complementiserFor(state);
    const out = new Map();
    for (const g of rel.marker === 'pronoun' ? ['who', 'which'] : rel.marker ? [rel.marker] : []) out.set(g, { side: rel.before ? 'ends' : 'starts', after: 'n', english: g === 'who' ? 'who' : g === 'where' || g === 'place' ? 'where' : 'which' });
    if (comp.word) out.set(comp.word, { side: comp.final ? 'ends' : 'starts', after: 'v', english: 'that', comp: true });
    return out;
}
const nominal = (r) => !!r && ['n', 'pron'].includes(r.entry.pos);

/** Text in the language -> its sentences read word by word. */
export function readBack(state, text) {
    const index = formIndex(state);
    const sentences = [];
    // (a point between digits is a decimal's: "2.72")
    for (const part of String(text).match(/(?:[^.!?]|\.(?=\d))+[.!?]?/g) || []) {
        const trimmed = part.trim();
        if (!trimmed) continue;
        // (a figure, a score or a year as written, "2.72", "3–2", is read as it stands)
        const tokens = trimmed.normalize('NFC').match(/[\p{L}\p{M}'’ʼ]+(?:-[\p{L}\p{M}'’ʼ]+)*|\d[\d.,–-]*\d|\d|,/gu) || [];
        const words = [];
        let clause = 0;
        for (const word of tokens) {
            if (word === ',') { clause++; continue; }
            const readings = readWord(word.replace(/’/g, '\''), index);
            // a capital that reads as nothing is a name
            words.push({ word, readings, name: !readings.length && /^[\p{Lu}\d]/u.test(word), clause });
        }
        // a number's word beside another: "thousand 'il hundred" is "thousand seven hundred", not "thousand I have hundred" (twice over, for runs of them)
        for (let pass = 0; pass < 2; pass++) {
            words.forEach((w, i) => {
                if (w.readings[0]?.entry.pos === 'num' || !w.readings.some((r) => r.entry.pos === 'num' && !r.affix)) return;
                const near = [words[i - 1], words[i + 1]].some((x) => x && x.clause === w.clause && (x.readings[0]?.entry.pos === 'num' || /^\d/.test(x.word)));
                if (!near) return;
                const r = w.readings.find((x) => x.entry.pos === 'num' && !x.affix);
                w.readings = [r, ...w.readings.filter((x) => x !== r)];
            });
        }
        // a question's word only in a question, or opening the sentence ("in", not "what", mid-statement); a classifier only beside a number
        const asking = /\?$/.test(trimmed);
        const numberNear = (i) => [words[i - 1], words[i + 1]].some((x) => x?.readings[0]?.entry.pos === 'num' || /^\d/.test(x?.word ?? ''));
        // (the language's relative or complementiser word stays itself: "which" opens Arten's relative clauses)
        const marks = joiners(state);
        const unlikely = (r, i) => (r.entry.pos === 'interrog' && !asking && i > 0 && !marks.has(r.entry.gloss)) || (!!r.entry.classifier && !numberNear(i));
        words.forEach((w, i) => {
            if (w.readings.length < 2 || !unlikely(w.readings[0], i)) return;
            const r = w.readings.find((x) => !unlikely(x, i));
            if (r) w.readings = [r, ...w.readings.filter((x) => x !== r)];
        });
        // the word on the noun's side of an article is of its noun phrase, not a verb ("eryii khi": the people, not "the rests")
        const artAfter = state.syntax?.demonstrative === 'NDem';
        words.forEach((w, i) => {
            if (!w.readings[0]?.entry.article) return;
            const n = words[artAfter ? i - 1 : i + 1];
            if (!n || n.clause !== w.clause || !finite(n.readings[0])) return;
            const r = n.readings.find((x) => x.entry.pos !== 'v');
            if (r) { n.readings = [r, ...n.readings.filter((x) => x !== r)]; n.nominal = true; }
        });
        // the relative clause's marker and the complementiser, where the words beside them show they are ones (after a noun, after a verb that says)
        const joins = joiners(state);
        words.forEach((w, i) => {
            const j = w.readings.map((r) => joins.get(r.entry.gloss)).find(Boolean);
            if (!j) return;
            const beside = words[j.side === 'starts' ? i - 1 : i + 1];
            if (!beside || beside.clause !== w.clause) return;
            const top = beside.readings[0];
            if (j.after === 'n' ? !nominal(top) : !(finite(top) || (top?.entry.pos === 'v'))) return;
            const r = w.readings.find((x) => joins.get(x.entry.gloss) === j);
            w.join = j.side;
            w.readings = [{ ...r, cell: j.comp ? null : r.cell, gloss: j.comp ? 'COMP' : readingGloss(r), english: j.english }, ...w.readings.filter((x) => x !== r)];
        });
        // each clause has a verb: where the likeliest readings gave it none, the word with the likeliest verb reading is read as one ("fù": went, not "and")
        // (and each clause within it, a relative clause or what is said, opened or closed by its word)
        const order = state.syntax?.order ?? 'SVO';
        const parts = [];
        for (let k = 0; k <= clause; k++) {
            let cur = [];
            for (const w of words.filter((x) => x.clause === k)) {
                if (w.join === 'starts' && cur.length) { parts.push(cur); cur = []; }
                cur.push(w);
                if (w.join === 'ends') { parts.push(cur); cur = []; }
            }
            if (cur.length) parts.push(cur);
        }
        for (const mine of parts) {
            // (a verb counts as found where its form is one only an ending makes; one the same as the bare word may be the bare word, "to buy")
            if (mine.some((w) => finite(w.readings[0]) && w.readings[0].inflected)) continue;
            // the likeliest verb reading, a verb already read as one a little likelier ("grow" that is "grew", or a bare verb as it stands), but never a marker read as one ("the"),
            // nor, unless nothing else can be, the word that joins the clause on ("fù" opening a clause is "and")
            // (and where the language puts its verb: first, last, or after the subject)
            const at = (w) => (mine.length > 1 ? mine.indexOf(w) / (mine.length - 1) : 0);
            const place = (w) => 0.6 * (/^(SOV|OSV|OVS)$/.test(order) ? at(w) : 1 - at(w));
            const opening = (w) => w === mine[0] && w.readings[0]?.entry.pos === 'conj';
            // (a word read first as something likelier than a verb, "seven" before "I have", gives it up only so far)
            const giving = (w, r) => (r === w.readings[0] ? 0 : 0.5 * Math.max(0, likelihood(w.readings[0]) - likelihood(r)));
            // (nor, but at a cost, a word read first as one of the grammar's, "and", "in", "from": "and" is no "seeks")
            const grammar = (w, r) => (r !== w.readings[0] && GRAMMAR_POS.has(w.readings[0]?.entry.pos) ? 1.5 : 0);
            const weigh = (w, r) => likelihood(r) + (r.entry.id === w.readings[0].entry.id ? 0.5 : 0) + place(w) - (opening(w) ? 10 : 0) - giving(w, r) - grammar(w, r);
            const best = mine.filter((w) => !w.join && !w.nominal && !(w.readings[0] && marker(w.readings[0].entry))).map((w) => ({ w, r: w.readings.filter((r) => finite(r) || (r === w.readings[0] && r.entry.pos === 'v')).sort((a, b) => weigh(w, b) - weigh(w, a))[0] }))
                .filter((x) => x.r).sort((a, b) => weigh(b.w, b.r) - weigh(a.w, a.r))[0];
            if (best) best.w.readings = [best.r, ...best.w.readings.filter((r) => r !== best.r)];
        }
        // a word that is also a conjunction, opening a clause between two verbs with no other joining word, joins them: "and",
        // not "with" (the comitative grows into "and" in about half of Earth's languages, Stassen 2000, WALS 63A; then one
        // word is both, and only its place tells them apart: inside a clause, "came with the people who wept", it is "with")
        words.forEach((w, i) => {
            const top = w.readings[0];
            if (!top || w.join || top.entry.pos === 'conj' || top.entry.pos === 'v' || !(i > 0 && words[i - 1].clause !== w.clause)) return;
            const r = w.readings.find((x) => x.entry.pos === 'conj' && !x.cell);
            if (!r) return;
            const vb = words.slice(0, i).findLastIndex((x) => finite(x.readings[0]));
            const va = words.findIndex((x, j) => j > i && finite(x.readings[0]));
            if (vb < 0 || va < 0) return;
            if (words.some((x, j) => j > vb && j < va && j !== i && (x.join || x.readings[0]?.entry.pos === 'conj'))) return;
            w.readings = [r, ...w.readings.filter((x) => x !== r)];
        });
        // a verb agrees with its subject: where the verb's reading is in another person or number, the reading that agrees, of the same verb first
        // ("'yẽ" after "the king" is "was", not "had" of many); the subject the first noun or pronoun not in an oblique case, after the verb where it comes first
        const verbFirst = /^V/.test(order);
        for (const mine of parts) {
            const v = mine.find((w) => finite(w.readings[0]));
            if (!v) continue;
            const side = verbFirst ? mine.slice(mine.indexOf(v) + 1) : mine.slice(0, mine.indexOf(v));
            // (only one plainly the subject: a pronoun, a noun in the subject's own case, or the noun right beside the verb; not one far off in a phrase)
            const beside = verbFirst ? side[0] : side[side.length - 1];
            const subj = side.find((w) => nominal(w.readings[0]) && !w.join && (w.readings[0].entry.pos === 'pron' || /^(NOM|ABS|ERG)\./.test(w.readings[0].cell ?? '')
                || (w === beside && (!w.readings[0].cell || /^(SG|PL)$|^DEF\./.test(w.readings[0].cell)))));
            const person = subj && personOf(subj.readings[0]);
            const top = v.readings[0];
            if (!person || top.cell.endsWith(person)) continue;
            const agree = v.readings.filter((r) => finite(r) && r.cell.endsWith(person));
            const pick = agree.find((r) => r.entry.id === top.entry.id) ?? agree.find((r) => likelihood(top) - likelihood(r) < 3);
            if (pick) v.readings = [pick, ...v.readings.filter((r) => r !== pick)];
        }
        const english = words.map((w) => (w.readings.length ? w.readings[0].english : w.name ? w.word : `⟨${w.word}⟩`)).filter(Boolean).join(' ').replace(/ \?$/, '?');
        sentences.push({ text: trimmed, words, english: `${english.replace(/\s+/g, ' ').trim()}${/[!?]$/.test(trimmed) && !/[!?]$/.test(english) ? trimmed.slice(-1) : ''}` });
    }
    return { sentences };
}
