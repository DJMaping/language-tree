/**
 * Number bases (DJ, 19 Dec 2026: "rarely, mostly 10").
 *
 * WALS 131A (Comrie), 196 languages:
 *
 *   decimal                    125   (English, Mandarin, Swahili)
 *   hybrid vigesimal-decimal    22   (French quatre-vingts, Danish, Basque,
 *                                     Georgian: twenty below a hundred, then
 *                                     tens of hundreds)
 *   pure vigesimal              20   (Classical Nahuatl, Yucatec, Ainu:
 *                                     a hundred is "five twenties", 400 a word)
 *   other base                   5   (a base other than 10 or 20: Supyire
 *                                     counts by 80, Ekari by 60)
 *   extended body-part           4   (counting along the body: Oksapmin)
 *   restricted                  20   (no numerals above five or so)
 *
 * Every Andah family counts past a hundred (its lexicon has the words), so
 * the last two have no counterpart here and the shares are of the 172 with
 * a base: decimal 72.7%, hybrid 12.8%, pure vigesimal 11.6%, other 2.9%.
 *
 * Which base a family has is a hash of its seed, as composeTens always drew
 * it (lexicon/compounds.js: 210 in 1000 vigesimal, close to WALS's 42 of
 * 196); this module splits those into hybrid and pure (20 of 42 pure), each
 * on a hash of its own, so no family that counted by tens or twenties
 * before changes its tens.
 *
 * A few decimal families build six to nine on five (quinary-decimal
 * digits: Khmer prăm-muəy "five-one" for six, Wolof juróom-benn). WALS
 * counts these as decimal (the base is the one that builds the numbers from
 * 20 to 400; "numbers less than the base are constructed using smaller
 * bases", chapter 131), so numberBaseOf reads them as decimal and
 * quinaryDigits tells them apart. No survey gives their share; the engine
 * draws them at the rate of WALS's "other base", 5 in 130 decimal families,
 * as a rare thing.
 *
 * ## Inherited, and worn toward ten
 *
 * A base is inherited with the numerals, and a vigesimal system gives way to
 * a decimal one under contact with decimal speakers: Old Irish and Scottish
 * Gaelic counted by twenties and the school standards count by tens
 * (Irish tríocha, Gaelic trithead); Belgian and Swiss French septante and
 * nonante replaced soixante-dix and quatre-vingt-dix; Albanian keeps
 * twenty (njëzet) and forty (dyzet) and counts the rest by tens; Mayan
 * languages and Nahuatl take Spanish numbers above five or ten. On Earth the
 * pressure came from decimal speakers; the engine does not read the donor's
 * base and takes any contact (the edge's `wear`, project.js
 * contactPressureOf), most donors being decimal. No survey gives a rate;
 * the engine's estimate is that under full contact a
 * vigesimal language turns decimal about once in seven thousand years
 * (SHIFT below), and never without contact (the Basque, Danish and Breton
 * twenties have lasted). A shift rebuilds each ten as "N ten" from the
 * language's words as they then stand (a replacement event, so each word's
 * history shows it), and a pure vigesimal hundred, "five twenty", gives way
 * to the hundred's own word where the language keeps one.
 *
 * Sources: Comrie, "Numeral bases", WALS chapter 131 (wals.info/chapter/131);
 * Greenberg, "Generalizations about numeral systems" (1978); Hammarström,
 * "Rarities in numeral systems" (2010).
 */

import { wordToIpa } from '../features.js';
import { repairHiatus, syllabify } from '../phonology/phonotactics.js';
import { classOf } from './roots.js';
import { hashString } from '../rng.js';
import { dict } from '../own.js';

export const EARTH_131A = dict({ decimal: 125, 'hybrid vigesimal-decimal': 22, 'pure vigesimal': 20, 'other base': 5, 'extended body-part': 4, restricted: 20 });
/** Of the vigesimal families, the share pure (WALS 131A: 20 of 42). */
const PURE = 20 / 42;
/** Of the decimal families, the share with another base (5 of 130). */
const OTHER = 5 / 130;
/** A vigesimal language turning decimal, per thousand years of full contact (an estimate: see the header). */
export const SHIFT = 0.15;

/**
 * A family's number base set by hand (lang-config `numberBase`: 'decimal',
 * 'hybrid', 'pure' or 'quinary'; DJ, 21 Dec 2026: Alzuria-Ayuman counts in
 * fives) rides on its key as `<seed>|base:<base>`, so every function here and
 * composeTens keep their one key argument and the Rust port reads it the same way.
 */
const SET = '|base:';
const BASES = new Set(['decimal', 'hybrid', 'pure', 'quinary']);
/** The key the proto's numerals are built with: the seed, and the hand-set base if there is one. */
export function numberBaseKey(cfg) {
    if (cfg.numberBase == null) return cfg.seed;
    if (!BASES.has(cfg.numberBase)) throw new Error(`numberBase must be one of ${[...BASES].join(', ')}: got ${cfg.numberBase}`);
    return `${cfg.seed}${SET}${cfg.numberBase}`;
}

/** The base a family's proto counts in: 'decimal', 'hybrid', 'pure' or 'quinary'. */
export function familyBase(baseKey) {
    const at = String(baseKey).indexOf(SET);
    if (at >= 0) return String(baseKey).slice(at + SET.length);
    // the 210 in 1000 composeTens has always used, so its tens are unchanged
    if (hashString(`${baseKey}:number-base`) % 1000 < 210) return hashString(`${baseKey}:number-base-pure`) % 1000 < PURE * 1000 ? 'pure' : 'hybrid';
    return hashString(`${baseKey}:number-base-other`) % 1000 < OTHER * 1000 ? 'quinary' : 'decimal';
}

const stem = (p, pt) => {
    const syl = syllabify(p.form, pt);
    return syl.length > 2 ? syl.slice(0, 2).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]) : p.form;
};
const build = (r, parts, pt, label) => {
    const form = repairHiatus(parts.flatMap((p, i) => (i === parts.length - 1 ? p.form : stem(p, pt))), pt);
    return { ...r, form, ipa: wordToIpa(form), class: classOf(form, r.pos), syllables: syllabify(form, pt).length,
        compoundOf: { head: parts[parts.length - 1].id, headGloss: parts[parts.length - 1].gloss, modifier: parts[0].id, modifierGloss: parts.slice(0, -1).map((p) => p.gloss).join(' '), year: null, numeral: label } };
};

/** Before the tens: a quinary-decimal family's six to nine as "five one" to "five four" (Khmer, Wolof). */
export function composeDigits(roots, pt, baseKey) {
    if (familyBase(baseKey) !== 'quinary') return roots;
    const by = new Map(roots.map((r) => [r.gloss, r]));
    const five = by.get('five');
    const Q = { six: 'one', seven: 'two', eight: 'three', nine: 'four' };
    return roots.map((r) => {
        const u = Q[r.gloss];
        if (!u || !five || !by.get(u) || r.pos !== five.pos) return r;
        return build(r, [five, by.get(u)], pt, `five ${u}`);
    });
}

/** After the tens: a pure vigesimal family's hundred as "five twenty" (Nahuatl macuilpōhualli). */
export function composeHundred(roots, pt, baseKey) {
    if (familyBase(baseKey) !== 'pure') return roots;
    const by = new Map(roots.map((r) => [r.gloss, r]));
    const five = by.get('five'), twenty = by.get('twenty');
    return roots.map((r) => (r.gloss === 'hundred' && five && twenty && r !== twenty ? build(r, [five, twenty], pt, 'five twenty') : r));
}

const live = (entries, g) => entries.find((e) => e.core && !e.retired && !e.paradigm && e.gloss === g)
    || entries.find((e) => !e.retired && !e.paradigm && e.gloss === g);

const said = (entries, g) => { const c = live(entries, g)?.compoundOf; return c ? (c.numeral ?? `${c.modifierGloss} ${c.headGloss}`) : ''; };

/** The base a language now counts in, read off its words as WALS 131A reads it: 'decimal', 'hybrid vigesimal-decimal' or 'pure vigesimal'. */
export function numberBaseOf(entries) {
    const vig = ['forty', 'thirty', 'eighty'].some((g) => /twenty/.test(said(entries, g)));
    if (vig) return /twenty/.test(said(entries, 'hundred')) ? 'pure vigesimal' : 'hybrid vigesimal-decimal';
    return 'decimal';
}

/** Whether six to nine are built on five (quinary-decimal digits, which WALS counts as decimal). */
export const quinaryDigits = (entries) => /^five /.test(said(entries, 'six')) || /^five /.test(said(entries, 'seven'));

const TENS = dict({ thirty: 'three', forty: 'four', fifty: 'five', sixty: 'six', seventy: 'seven', eighty: 'eight', ninety: 'nine' });

/**
 * A lifetime's shift from twenties to tens under contact, as replacement
 * events (compounds of the digit and ten, built by replacement.js). `wear`
 * is the edge's contact (0 to 1, project.js contactPressureOf).
 */
export function planBaseShift(state, rng, { from, to, rate = 1, wear = 0, exclude = new Set() } = {}) {
    const entries = state.entries || [];
    const base = numberBaseOf(entries);
    if (!/vigesimal/.test(base) || !wear) return [];
    const years = Math.max(0, (to ?? from) - from);
    const p = 1 - Math.exp(-SHIFT * Math.min(1, wear) * rate * (years / 1000));
    if (!rng.bool(p)) return [];
    const year = Math.round(from + years * rng.float(0.2, 0.9));
    const ten = live(entries, 'ten');
    if (!ten) return [];
    const events = [];
    for (const [g, d] of Object.entries(TENS)) {
        const e = live(entries, g), digit = live(entries, d);
        if (!e || !digit || exclude.has(e.id) || !/twenty/.test(e.compoundOf?.numeral ?? `${e.compoundOf?.modifierGloss ?? ''}`)) continue;
        events.push({
            year, meaning: g, from: e.id, to: null, strategy: 'compound', numberBase: 'decimal',
            compound: { head: ten.id, modifier: digit.id },
            note: `"${g}" counted by tens, "${d} ten", in place of twenties, under contact (as Irish and Scottish Gaelic and Belgian French did)`,
        });
    }
    return events;
}
