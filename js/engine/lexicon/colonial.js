/**
 * Colonial varieties (DJ, 20 Dec 2026: yes to "each one's own accent and a few
 * words of its own, like American 'fall'"): the mother's language as a colony
 * of hers speaks it, worked out from the mother as she now is. A colony that
 * became independent before ~1615 is a daughter on the chart instead
 * (scripts/colony-branch-proposals.js); this is for the later ones and those
 * still held in 1765 (data/sim/steered/colonies.json).
 *
 * What a colonial variety is, from Earth:
 *
 *  - COLONIAL LAG (Marckwardt 1958, "American English", ch. 3): a colony keeps
 *    some things the homeland went on to lose. English lost its r after vowels
 *    and split the vowel of "bath" from "trap" in the south of England after
 *    America was settled, and America kept both; it kept "fall" when England
 *    took "autumn", and "gotten". Görlach (1987, "Colonial lag? The alleged
 *    conservative character of American English and other 'colonial'
 *    varieties", English World-Wide 8) showed the lag is partial: colonies took
 *    many of the homeland's later changes too, chiefly while the two were still
 *    in close touch (Boston and Charleston took London's r-less speech). So
 *    each change the mother made after the colony was founded reaches it or
 *    not, by its own draw: a change made while the colony was still hers
 *    reaches it more often (a 35% chance it does not) than one made after
 *    independence (75%).
 *  - The same for words: a word the mother replaced after the colony was
 *    founded may live on there (US fall, mad "angry", sick "ill", I guess).
 *  - NEW-DIALECT FORMATION (Trudgill 2004, "New-Dialect Formation: The
 *    Inevitability of Colonial Englishes"): settlers from many places mix,
 *    and the result goes on with the drift already latent in the mother
 *    (his "drift" argument for the Southern Hemisphere Englishes, which share
 *    changes England began). So the colony's own changes are the mother's own
 *    next candidates (lexicon/dialects.js dialectChanges), a couple of them,
 *    on a stream of their own. Mufwene's founder principle (2001, "The
 *    Ecology of Language Evolution") is why the mother is the base at all:
 *    the first settlers' speech sets the pattern later arrivals take up.
 *  - NEW WORDS FOR A NEW LAND: old names moved to new animals and plants (the
 *    American and Australian robin and magpie, "corn" for maize; Ramson 1966,
 *    "Australian English: An Historical Study of the Vocabulary 1788-1898")
 *    and compounds of home words for new things (US redbird, backwoods 1709,
 *    snakeroot, bluegrass, blacksnake, snowbird; Australian stonefish,
 *    bloodwood). Loans from the land's own peoples (moose, kangaroo) are not
 *    made: the sim's local languages are not derived words.
 *
 * Deterministic from the mother's state and the colony; every draw on its own
 * derive() stream; nothing here changes the mother or any other language.
 */

import { dialectChanges } from './dialects.js';
import { applyRule } from '../soundchange/rule.js';
import { markStress, syllabify, repairHiatus } from '../phonology/phonotactics.js';
import { wordToIpa, parseWord } from '../features.js';
import { derive } from '../rng.js';

/** The chance a change or a replacement of the mother's does NOT reach the colony: while hers, and after independence. */
export const COLONIAL_LAG = { colony: 0.35, apart: 0.75 };

/**
 * Compounds of home words for a new land's things, each with the Earth word it
 * is modelled on ([modifier, head, Earth example]). Only those whose two parts
 * the language has are made.
 */
export const NEW_LAND_COMPOUNDS = [
    ['red', 'bird', 'American redbird (the cardinal), 1670s'],
    ['stone', 'fish', 'Australian stonefish'],
    ['back', 'forest', 'American backwoods, 1709'],
    ['snake', 'root', 'American snakeroot, 1630s'],
    ['blue', 'grass', 'American bluegrass, 1751'],
    ['black', 'snake', 'American blacksnake, 1630s'],
    ['snow', 'bird', 'American snowbird, 1680s'],
    ['blood', 'tree', 'Australian bloodwood'],
    ['earth', 'nut', 'American groundnut (the peanut)'],
    ['honey', 'flower', 'Australian honeyflower'],
];

/**
 * Home names the settlers gave a new land's animals and trees, as English
 * did ([home word, Earth example]): the name stays, the thing is new.
 */
export const NEW_LAND_TRANSFERS = [
    ['bear', 'Australian "native bear", the koala'],
    ['cat', 'Australian "native cat", the quoll'],
    ['tiger', 'Tasmanian tiger, the thylacine'],
    ['wolf', 'Tasmanian wolf, the thylacine'],
    ['lion', 'American mountain lion, the cougar'],
    ['buffalo', 'American buffalo, the bison'],
    ['sparrow', 'the American sparrows, a family of their own'],
    ['cedar', 'American red cedar, a juniper'],
    ['oak', 'Australian she-oak, a casuarina'],
    ['pine', 'Norfolk Island pine, an araucaria'],
    ['fig', 'Australian Moreton Bay fig'],
];

const live = (e) => !e.retired && !e.paradigm && e.form?.length;
/** A word of its own, not made from another (no "of or like sheep", no "little louse"). */
const simple = (e) => !e.derivedFrom && !e.compoundOf;
/** At most this many kept words: the commonest first, as "fall" and "gotten" are everyday words. */
const KEPT_MAX = 4;

/** A word as the colony says it: the mother's path with the changes that never reached it left out, then its own. */
export function colonialForm(entry, history, variety, state) {
    const pt = state.phonotactics;
    const ctx = { rootId: entry.id, rank: entry.rank, domain: entry.domain, pos: entry.pos, phonotactics: pt };
    const missed = new Set(variety.lag.filter((l) => l.missed).map((l) => l.id));
    const rules = new Map((state.changeSet?.rules ?? []).map((r) => [r.id, r]));
    // null while the word has gone the mother's way; from the first change it missed, its own form
    let f = null;
    for (const s of history?.steps ?? []) {
        if (!s.applied) continue;
        if (f === null) {
            if (missed.has(s.ruleId)) { try { f = markStress(parseWord(s.from), pt); } catch { break; } }
            continue;
        }
        if (missed.has(s.ruleId)) continue;
        // where the colony's word is still what the mother's was, it goes the same way (repairs and all)
        if (wordToIpa(f) === s.from) {
            try { f = markStress(parseWord(s.to), pt); } catch { /* an IPA the parser does not read: keep the word */ }
            continue;
        }
        const rule = rules.get(s.ruleId);
        if (!rule) continue;
        const res = applyRule(f, rule, ctx);
        if (res.applied && res.segments.length) f = res.segments;
    }
    let form = markStress(f ?? entry.form, pt);
    for (const c of variety.innovations) {
        const res = applyRule(form, c.rule, ctx);
        if (res.applied && res.segments.length) form = res.segments;
    }
    return { form, ipa: wordToIpa(form) };
}

/**
 * A colony's variety of its mother's language. `state` is the mother as she
 * now is (entries, histories, phonotactics, her last changeset), `colony` is
 * { name, from, independence } (independence null for one still held), `seed`
 * names the colony. Returns { lag, innovations, words, core, changed }:
 *   lag          the mother's changes since the colony was founded, each { id, label, year, missed }
 *   innovations  the colony's own changes { rule, label, share }
 *   words        its own words: { kind: 'kept' | 'transferred' | 'coined', gloss, ..., form, ipa }
 *   core, changed  how many core words, and how many the colony says otherwise
 */
export function colonialVariety(state, colony, seed) {
    const end = colony.independence ?? Infinity;
    const lag = [];
    for (const r of state.changeSet?.rules ?? []) {
        if (!(r.year > colony.from)) continue;
        const p = r.year < end ? COLONIAL_LAG.colony : COLONIAL_LAG.apart;
        lag.push({ id: r.id, label: r.label ?? r.template ?? r.id, year: r.year, missed: derive(seed, 'colonial-lag', r.id).bool(p) });
    }
    const innovations = dialectChanges(state, `${seed}|colonial`, 2);
    const variety = { lag, innovations, words: [], core: 0, changed: 0 };
    const formOf = (e) => colonialForm(e, state.histories.get(e.id), variety, state);

    const byId = new Map(state.entries.map((e) => [e.id, e]));
    const core = state.entries.filter((e) => e.core && live(e));
    for (const e of core) {
        variety.core += 1;
        if (formOf(e).ipa !== wordToIpa(markStress(e.form, state.phonotactics))) variety.changed += 1;
    }
    // the mother's word replaced since the colony was founded, kept there (fall for autumn)
    const kept = new Set();
    const replaced = core.filter((e) => simple(e) && e.replaced?.year > colony.from).sort((a, b) => a.rank - b.rank);
    for (const e of replaced) {
        if (kept.size >= KEPT_MAX || kept.has(e.gloss)) continue;
        let old = byId.get(e.replaced.of);
        while (old?.replaced && old.replaced.year > colony.from) old = byId.get(old.replaced.of);
        if (!old?.form?.length) continue;
        const p = e.replaced.year < end ? COLONIAL_LAG.colony : COLONIAL_LAG.apart;
        if (!derive(seed, 'colonial-keep', e.id).bool(p)) continue;
        kept.add(e.gloss);
        const w = formOf(old);
        variety.words.push({ kind: 'kept', gloss: e.gloss, id: old.id, motherId: e.id, year: e.replaced.year, form: w.form, ipa: w.ipa, motherIpa: wordToIpa(e.form) });
    }
    // the words by meaning: a core word first, else the first of its own the language has
    const byGloss = new Map();
    for (const e of core) if (!byGloss.has(e.gloss)) byGloss.set(e.gloss, e);
    for (const e of state.entries) if (live(e) && simple(e) && !byGloss.has(e.gloss)) byGloss.set(e.gloss, e);
    // a home word for a new land's animal or tree (the koala as "native bear")
    const movable = NEW_LAND_TRANSFERS.filter(([g]) => byGloss.has(g));
    for (const [g, earth] of derive(seed, 'colonial-transfer').sample(movable, 2)) {
        const e = byGloss.get(g);
        const w = formOf(e);
        variety.words.push({ kind: 'transferred', gloss: g, id: e.id, earth, form: w.form, ipa: w.ipa, motherIpa: wordToIpa(e.form) });
    }
    // compounds of home words for new things (redbird, backwoods)
    const can = NEW_LAND_COMPOUNDS.filter(([m, h]) => byGloss.has(m) && byGloss.has(h));
    for (const [m, h, earth] of derive(seed, 'colonial-coin').sample(can, 2)) {
        const a = formOf(byGloss.get(m)).form, b = formOf(byGloss.get(h)).form;
        // the first part keeps at most two syllables, as a compound is built of stems (lexicon/compounds.js)
        const syl = syllabify(a, state.phonotactics);
        const first = syl.length > 2 ? syl.slice(0, 2).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]) : a;
        const form = markStress(repairHiatus([...first, ...b], state.phonotactics), state.phonotactics);
        variety.words.push({ kind: 'coined', gloss: `${m} ${h}`, parts: [byGloss.get(m).id, byGloss.get(h).id], earth, form, ipa: wordToIpa(form) });
    }
    return variety;
}
