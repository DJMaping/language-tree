/**
 * Basic colour terms by Berlin and Kay's stages (DJ, 19 Dec 2026).
 *
 * Every Andah language used to have a word of its own for brown, grey,
 * purple, pink and orange, so nearly all of them had nine to eleven basic
 * colour terms, where on Earth most have five or six. Languages name colours
 * in a fixed order (Berlin and Kay 1969, revised by Kay and McDaniel 1978 and
 * Kay, Berlin, Maffi and Merrifield 1997, from the World Color Survey):
 *
 *   I    light (white) and dark (black)
 *   II   red
 *   III  green or yellow
 *   IV   green and yellow
 *   V    blue (green and blue part)
 *   VI   brown
 *   VII  purple, pink, orange, grey
 *
 * Stages I to V are the primary terms, and colexify.js already carves them
 * at Earth's rates (one word for green and blue, WALS 134A; for red and
 * yellow, 135A; a dark-cool term for black, green and blue). This module
 * adds the derived terms of stages VI and VII and keeps them in order: a
 * language has a word of its own for brown, then for the stage-VII colours,
 * only as far as its stage reaches. A colour beyond its stage is said with
 * the broad term that covers it (brown inside "dark" or "red", grey inside
 * "light" or "dark", pink inside "red", as Kay and Maffi's composite terms
 * run) or described ("ash-white" for grey, "earth-dark" for brown, as
 * English said "ash-coloured" and "orange" was "the colour of the fruit").
 * A description is not a basic term (Berlin and Kay's criteria: not
 * monolexemic in its meaning, not a hyponym of another colour) and is marked
 * `colourDescribed`.
 *
 * Then a language moves up the stages: a colour beyond its stage gets a word
 * of its own (a compound of the thing and the colour, which then erodes as
 * one word, as orange and violet came to English), at a rate set so that
 * the living languages of 1765 stand where WALS 133A's do:
 *
 *   WALS 133A (Kay and Maffi), 119 languages, number of basic categories:
 *   3-4: 20   4.5-5.5: 26   6-6.5: 34   7-7.5: 14   8-8.5: 6   9-10: 8   11: 11
 *
 * The proto's stage is drawn below Earth's present (a proto is two or three
 * thousand years older, and the WCS finds the stages climb with time and
 * with a people's crafts and trade: Kay and Maffi 1999; Lindsey and Brown
 * 2002 on the light-dark and grue terms near the equator).
 *
 * Sources: Berlin and Kay, Basic Color Terms (1969); Kay and McDaniel,
 * "The linguistic significance of the meanings of basic color terms"
 * (Language 54, 1978); Kay and Maffi, "Color appearance and the emergence
 * and evolution of basic color lexicons" (American Anthropologist 101,
 * 1999); Kay and Maffi, WALS chapters 133-135 (wals.info/chapter/133).
 *
 * Every draw comes from a stream of its own (`derive(seed, 'proto',
 * 'colour-stage', ...)` at the proto, `derive(edge, 'colour-stage', ...)`
 * on an edge), so no older word moves.
 */

import { wordToIpa } from '../features.js';
import { repairHiatus, syllabify } from '../phonology/phonotactics.js';
import { classOf } from './roots.js';
import { dict } from '../own.js';

export const PRIMARY = ['white', 'black', 'red', 'green', 'yellow', 'blue'];
/** The derived colours, in the order they gain words (brown first: stage VI; the rest stage VII). */
export const SECONDARY = ['brown', 'grey', 'purple', 'pink', 'orange (colour)'];
export const BASIC_COLOURS = [...PRIMARY, ...SECONDARY];

/**
 * Each derived colour: the broad terms that cover it where it has no word
 * (Kay and Maffi's composites: brown in dark or red-yellow, grey in light
 * or dark, purple in red or dark-cool, pink in red, orange in red or
 * yellow), and the things it is described or named by.
 */
export const DERIVED = dict({
    brown: { inside: [['black', 0.5], ['red', 0.3], ['yellow', 0.2]], things: ['earth', 'soil', 'bark', 'wood'], attested: 'English brown is the colour of the bear and of bark; many languages say "earth-coloured"' },
    grey: { inside: [['white', 0.5], ['black', 0.5]], things: ['ash', 'smoke', 'stone'], attested: 'Latin cinereus and English ashen, "ash-coloured"; many languages have no grey apart from light or dark' },
    purple: { inside: [['red', 0.5], ['blue', 0.3], ['black', 0.2]], things: ['blood', 'flower', 'fruit'], attested: 'English purple from the murex dye, violet from the flower' },
    pink: { inside: [['red', 0.8], ['white', 0.2]], things: ['flower', 'flesh', 'meat'], attested: 'English pink from the flower; French rose; most languages without a word call it light red' },
    'orange (colour)': { inside: [['red', 0.5], ['yellow', 0.5]], things: ['fruit', 'fire', 'sun', 'gold'], attested: 'English orange from the fruit, which before about 1500 was yellow-red (geoluread)' },
});

/** How many derived colours a proto has words for (stages VI and VII), before its languages climb. */
const PROTO_SECONDARY = [[0, 0.55], [1, 0.2], [2, 0.12], [3, 0.07], [4, 0.04], [5, 0.02]];
/** A derived colour gaining a word of its own, per thousand years of a language's life (tuned to WALS 133A). */
export const GROWTH = 0.3;

const live = (entries, g) => entries.find((e) => e.core && !e.retired && !e.paradigm && e.gloss === g)
    || entries.find((e) => !e.retired && !e.paradigm && e.gloss === g);
const idOf = (e) => e.sameWordAs ?? e.id;
const sameWord = (x, y) => !!x && !!y && (x.ipa === y.ipa || idOf(x) === idOf(y));

/**
 * A language's basic colour terms: the colours with a word of their own
 * (one word for several counting once), leaving out descriptions.
 * Returns { count, terms: [[colour, ...]], described: [colour], stage }.
 */
export function colourTerms(entries) {
    const groups = [];
    const described = [];
    for (const g of BASIC_COLOURS) {
        const e = live(entries, g);
        if (!e) continue;
        if (e.colourDescribed) { described.push(g); continue; }
        const grp = groups.find((x) => sameWord(x.e, e));
        if (grp) grp.colours.push(g);
        else groups.push({ e, colours: [g] });
    }
    // a word for a derived colour that is the same as a thing's (ash for grey) still counts once, as its own term
    const terms = groups.map((x) => x.colours);
    const has = (g) => terms.some((t) => t.length === 1 && t[0] === g) || terms.some((t) => t.includes(g) && t.every((c) => c === g || SECONDARY.includes(c)));
    const primaryOwn = terms.filter((t) => t.some((c) => PRIMARY.includes(c))).length;
    const secondaryOwn = terms.filter((t) => t.every((c) => SECONDARY.includes(c))).length;
    const stage = primaryOwn <= 2 ? 'I' : primaryOwn === 3 ? 'II' : primaryOwn === 4 ? 'III' : primaryOwn === 5 ? 'IV' : secondaryOwn === 0 ? 'V' : has('brown') && secondaryOwn === 1 ? 'VI' : 'VII';
    return { count: terms.length, terms, described, stage, primary: primaryOwn, secondary: secondaryOwn };
}

/**
 * At the proto: its derived colours as far as its stage reaches, the rest
 * covered by a broad term or described. `rngFor(purpose)` gives a stream.
 */
export function colourStageProto(entries, pt, rngFor) {
    const { primary } = colourTerms(entries);
    const r = rngFor('stage');
    let roll = r.float(0, 1), own = 0;
    for (const [n, p] of PROTO_SECONDARY) { if ((roll -= p) < 0) { own = n; break; } }
    // stages I to III (four primary terms or fewer) have no derived terms (Kay and McDaniel 1978)
    if (primary <= 4) own = 0;
    let out = entries;
    SECONDARY.forEach((g, i) => {
        if (i < own) return;
        const B = live(out, g);
        if (!B) return;
        const d = DERIVED[g];
        const s = rngFor(g);
        const insideOf = s.pickWeighted(d.inside, (x) => x[1])[0];
        const A = live(out, insideOf);
        if (!A) return;
        // half the time the broad term covers it, else it is described by a thing and the broad term
        const thing = d.things.map((t) => live(out, t)).filter(Boolean);
        if (s.bool(0.5) || !thing.length) {
            out = out.map((e) => (e === B ? { ...e, form: A.form, ipa: A.ipa, syllables: A.syllables, class: A.class, sameWordAs: idOf(A), colexified: { with: insideOf, key: `colour-${g}` } } : e));
            return;
        }
        const T = s.pick(thing);
        const syl = syllabify(T.form, pt);
        const first = syl.length > 2 ? syl.slice(0, 2).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]) : T.form;
        const form = repairHiatus([...first, ...A.form], pt);
        out = out.map((e) => (e === B ? {
            ...e, form, ipa: wordToIpa(form), class: classOf(form, e.pos), syllables: syllabify(form, pt).length, colourDescribed: true,
            compoundOf: { head: A.id, headGloss: A.gloss, modifier: T.id, modifierGloss: T.gloss, year: null },
        } : e));
    });
    return out;
}

/**
 * A lifetime's climb up the stages, as replacement events: the next derived
 * colour without a word of its own gets one, a compound of a thing and its
 * broad term (replacement.js builds it from the forms as they then stand).
 * `rngFor(purpose)` gives a stream; `exclude` the entries already planned.
 */
export function planColourGrowth(state, rngFor, { from, to, rate = 1, exclude = new Set() } = {}) {
    const entries = state.entries || [];
    const years = Math.max(0, (to ?? from) - from);
    if (!years) return [];
    const { primary } = colourTerms(entries);
    if (primary <= 4) return [];
    const events = [];
    let at = from;
    for (const g of SECONDARY) {
        const B = live(entries, g);
        if (!B || exclude.has(B.id)) continue;
        const own = !B.colourDescribed && !BASIC_COLOURS.some((c) => c !== g && sameWord(live(entries, c), B));
        if (own) continue;
        // in order: brown before the rest, and each in turn
        const r = rngFor(g);
        const left = Math.max(0, (to ?? from) - at);
        const p = 1 - Math.exp(-GROWTH * rate * (left / 1000));
        if (!r.bool(p)) break;
        const year = Math.round(at + left * r.float(0.1, 0.9));
        const d = DERIVED[g];
        const head = live(entries, r.pickWeighted(d.inside, (x) => x[1])[0]);
        const thing = d.things.map((t) => live(entries, t)).filter(Boolean);
        if (!head || !thing.length) break;
        const T = r.pick(thing);
        events.push({
            year, meaning: g, from: B.id, to: null, strategy: 'compound', colour: g,
            compound: { head: head.id, modifier: T.id },
            note: `"${g}" got a word of its own, "${T.gloss}-${head.gloss}" (Berlin and Kay: ${g === 'brown' ? 'stage VI' : 'stage VII'})`,
            shift: { type: 'colour-term', attested: d.attested },
        });
        at = year;
    }
    return events;
}

/**
 * Keep the derived colours on their stage while other words change. Two
 * things used to give a language a basic term its stage had not reached
 * (measured over the living languages, 19 Dec 2026: 59 of 122 counted
 * derived terms): an ordinary replacement of a described or covered colour
 * (a fresh "brown" coined beside "earth-dark"), and a broad term replaced
 * while the colour it covered kept the old word (red replaced, pink left on
 * the old red). So a covered or described colour is not replaced on its
 * own (it gains a word only by growth, above), and when its broad term is
 * replaced it follows, taking the new word as well (as English "light red"
 * would follow "red").
 */
export function keepColoursOnStage(events, entries) {
    const byId = new Map(entries.map((e) => [e.id, e]));
    const covered = (e) => !!e && SECONDARY.includes(e.gloss) && !e.retired && !e.paradigm && (e.colourDescribed || !!e.sameWordAs);
    const kept = events.filter((ev) => !(covered(byId.get(ev.from)) && !ev.colour));
    const out = [];
    for (const ev of kept) {
        out.push(ev);
        const P = byId.get(ev.from);
        if (!P || !PRIMARY.includes(P.gloss) || ev.colour) continue;
        const newId = ev.to ?? (ev.strategy === 'compound' && ev.compound ? `cmp:${ev.compound.modifier}+${ev.compound.head}` : ev.strategy === 'fresh' && ev.fresh ? `${ev.from}+${ev.fresh.affix}@${ev.year}` : null);
        if (!newId) continue;
        for (const S of entries) {
            if (!SECONDARY.includes(S.gloss) || S.retired || S.paradigm || S.colourDescribed || !S.sameWordAs || S.sameWordAs !== idOf(P)) continue;
            if (kept.some((x) => x.from === S.id)) continue;
            out.push({ year: ev.year, meaning: S.gloss, from: S.id, to: newId, strategy: 'neighbour', colourFollows: P.gloss,
                note: `"${S.gloss}" followed "${P.gloss}" to its new word, still without a word of its own (Berlin and Kay)` });
        }
    }
    return out;
}
