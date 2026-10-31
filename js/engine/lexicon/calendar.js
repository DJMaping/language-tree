/**
 * Calendars and numbers (DJ, 31 Oct 2026): any number said in a language,
 * its months and days of the week, and a date written out, all from the
 * language's own words as it now stands (nothing stored, so a reroll changes
 * them at once).
 *
 *   numbers   from its words for one to ten, the tens (which the lexicon
 *             builds as "three ten", or "two twenty ten" where the family
 *             counts by twenties: compounds.js composeTens), hundred and
 *             thousand, the largest part first, as most of Earth's numerals
 *             run (seventeen hundred and sixty-five: thousand, seven
 *             hundred, sixty, five);
 *   months    named for what the year does, as Finnish and Czech name theirs
 *             (Czech květen "flowering", listopad "leaf-fall", Finnish
 *             heinäkuu "hay month"): the thing and the language's word for
 *             the moon, in its own order;
 *   weekdays  by the family's custom: named for the heavens and the
 *             elements, as China and Japan name theirs (sun, moon, fire,
 *             water, tree, gold, earth: 日月火水木金土), or numbered, as
 *             Hebrew, Portuguese and modern Chinese count them;
 *   dates     day, month, year, or year first (China, Japan, Hungary), or
 *             month first (the United States), by the family's custom.
 *
 * The months follow a northern year, as Andah's calendar does (the wiki's
 * June is summer); the meanings are Earth's, the words the language's.
 */

import { derive } from '../rng.js';
import { repairHiatus, syllabify } from '../phonology/phonotactics.js';
import { wordToIpa } from '../features.js';

export const MONTH_MEANINGS = ['snow', 'frost', 'wind', 'rain', 'flower', 'grass', 'hot', 'harvest', 'fruit', 'leaf', 'fog', 'dark'];
export const ENGLISH_MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
const ELEMENT_DAYS = ['sun', 'moon', 'fire', 'water', 'tree', 'gold', 'earth'];
const UNITS = ['', 'one', 'two', 'three', 'four', 'five', 'six', 'seven', 'eight', 'nine'];
const TENS = ['', 'ten', 'twenty', 'thirty', 'forty', 'fifty', 'sixty', 'seventy', 'eighty', 'ninety'];

/** The family's calendar customs, drawn once from its seed. */
export function calendarCustoms(familySeed) {
    const r = derive(familySeed, 'calendar-customs');
    const x = r.float(0, 1);
    return { weekdays: r.bool(0.55) ? 'elements' : 'numbered', dateOrder: x < 0.6 ? 'dmy' : x < 0.85 ? 'ymd' : 'mdy' };
}

/** A tool for one language's words: a gloss's word, words said one after another, and a compound of two. */
function wordsOf(state) {
    const live = state.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
    const by = new Map();
    for (const e of live) if (!by.has(e.gloss) || (e.core && !by.get(e.gloss).core)) by.set(e.gloss, e);
    const pt = state.phonotactics;
    const say = (forms) => ({ forms, ipa: forms.map((f) => wordToIpa(f)).join(' '), spelling: forms.map((f) => state.romanisation.spell(f)).join(' ') });
    const compound = (a, b) => {
        const syl = syllabify(a.form, pt);
        const first = syl.length > 2 ? syl.slice(0, 2).flatMap((s) => [...s.onset, ...s.nucleus, ...s.coda]) : a.form;
        return repairHiatus([...first, ...b.form], pt);
    };
    return { by, say, compound };
}

/** A number as the language says it: { spelling, ipa, glosses } or null where a word is missing. */
export function numberWords(state, n) {
    const { by, say } = wordsOf(state);
    const glosses = [];
    let rest = Math.floor(Math.abs(n));
    if (rest === 0) return null;
    const th = Math.floor(rest / 1000); rest %= 1000;
    const hu = Math.floor(rest / 100); rest %= 100;
    if (th) glosses.push(...(th === 1 ? ['thousand'] : [...partOf(th), 'thousand']));
    if (hu) glosses.push(...(hu === 1 ? ['hundred'] : [UNITS[hu], 'hundred']));
    glosses.push(...partOf(rest));
    function partOf(m) {
        const out = [];
        if (m >= 100) { out.push(UNITS[Math.floor(m / 100)], 'hundred'); m %= 100; }
        if (m >= 10) { out.push(TENS[Math.floor(m / 10)]); m %= 10; }
        if (m) out.push(UNITS[m]);
        return out;
    }
    const entries = glosses.filter(Boolean).map((g) => by.get(g));
    if (entries.some((e) => !e)) return null;
    // each word's meaning beside it, for a script of word-signs (the sign for "seven", for "hundred")
    return { ...say(entries.map((e) => e.form)), glosses: glosses.filter(Boolean), signs: entries.map((e) => ({ form: e.form, concept: e.gloss })) };
}

/** The twelve months: the thing the month is known for and the word for the moon, in the language's own order. */
export function monthNames(state) {
    const { by, say, compound } = wordsOf(state);
    const moon = by.get('moon') || by.get('month');
    const modFirst = state.syntax?.adjective !== 'NAdj';
    return MONTH_MEANINGS.map((g, i) => {
        const e = by.get(g);
        if (!e || !moon) return { english: ENGLISH_MONTHS[i], meaning: g, missing: true };
        const form = modFirst ? compound(e, moon) : compound(moon, e);
        const pair = modFirst ? [e, moon] : [moon, e];
        return { english: ENGLISH_MONTHS[i], meaning: `${g} moon`, form, ...say([form]), signs: pair.map((x) => ({ form: x.form, concept: x.gloss })) };
    });
}

/** The seven days: for the elements, or numbered. */
export function weekdayNames(state, customs) {
    const { by, say, compound } = wordsOf(state);
    const day = by.get('day');
    const modFirst = state.syntax?.adjective !== 'NAdj';
    return ELEMENT_DAYS.map((g, i) => {
        const e = customs.weekdays === 'elements' ? by.get(g) : by.get(UNITS[i + 1]);
        if (!e || !day) return { meaning: g, missing: true };
        const form = modFirst ? compound(e, day) : compound(day, e);
        const pair = modFirst ? [e, day] : [day, e];
        return { meaning: customs.weekdays === 'elements' ? `${g} day` : `day ${UNITS[i + 1]}`, form, ...say([form]), signs: pair.map((x) => ({ form: x.form, concept: x.gloss })) };
    });
}

/** A date written out: the day's number, the month's name and the year's number, in the family's order. */
export function dateWords(state, customs, { day, month, year }) {
    const d = numberWords(state, day), y = numberWords(state, year);
    const m = monthNames(state)[month - 1];
    if (!d || !y || !m || m.missing) return null;
    const parts = { d, m, y };
    const order = customs.dateOrder.split('').map((k) => parts[k]);
    return { spelling: order.map((p) => p.spelling).join(' '), ipa: order.map((p) => p.ipa).join(' '), order: customs.dateOrder, parts, signs: order.flatMap((p) => p.signs || []) };
}
