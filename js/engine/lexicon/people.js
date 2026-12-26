/**
 * People's names (DJ, 31 Oct 2026): given names, family names and the names
 * that call a person by a parent, by each family's own customs, in the
 * language as it stood in a given year. Nothing is stored: every name is
 * made from the language's own words when asked for, so a reroll renames
 * everyone.
 *
 * The customs are drawn once per family (a language now and then going its
 * own way, one in five), at rough shares of Earth's naming systems:
 *
 *   given names   of two parts (Germanic Wulf-stan "wolf stone", Slavic
 *                 Vladi-mir "rule peace", Greek, Celtic, Sanskrit), 35%;
 *                 one word with a meaning (Hebrew, Chinese, Arabic, much of
 *                 Africa and the Americas), 45%; with a god in it (Hebrew
 *                 Dani-el, Greek Theo-dore), 20%;
 *   family names  inherited (Europe, China), 55%: from a father's name
 *                 (Johnson), a trade (Smith), a place (Hill) or a nickname
 *                 (Brown); by the parent's name only (Iceland's -son and
 *                 -dóttir, Arabic ibn, Mongolia), 30%; none (Java, old
 *                 Burma), 15%. Inherited names come late: on Earth from about
 *                 1400, so here from 1150 AFA; before, a byname ("the smith")
 *                 or the parent's name;
 *   order         the family name first (China, Japan, Korea, Hungary) where
 *                 the language puts a possessor before its noun, most often;
 *                 "son of" before or after the father as the possessor goes.
 *
 * Since 19 Dec 2026 a language's own customs (lexicon/naming.js customsOf:
 * descent, the second name, order, bynames, marriage, inherited down the
 * tree and spread by contact) can be merged over these: `second` then
 * decides the second name, `parent` whose name a child carries, and
 * `marriage` a married woman's name. Without them makePeople names as it
 * always did (the place-name builds rely on that).
 */

import { wordToIpa } from '../features.js';
import { repairHiatus, repairClusters, syllabify } from '../phonology/phonotactics.js';
import { derive } from '../rng.js';

export const SURNAMES_FROM = 1150;
const QUALITY = ['bright', 'strong', 'brave', 'good', 'beautiful', 'wise', 'kind', 'true', 'holy', 'young', 'rich', 'famous'];
const THING = ['peace', 'joy', 'war', 'battle', 'gold', 'silver', 'iron', 'sun', 'moon', 'star', 'flower', 'light', 'victory', 'people', 'home', 'land', 'dawn', 'fire', 'sea', 'wind', 'snow', 'sky', 'honour', 'faith', 'love', 'hope', 'truth', 'wealth', 'heaven'];
const HEAD = ['wolf', 'bear', 'eagle', 'lion', 'horse', 'hawk', 'deer', 'spear', 'shield', 'sword', 'guard', 'friend', 'king', 'lord', 'stone', 'star', 'light', 'heart'];
const TRADE = ['smith', 'farmer', 'fisherman', 'hunter', 'priest', 'shepherd', 'weaver', 'potter', 'carpenter', 'merchant', 'soldier'];
const PLACE = ['hill', 'river', 'forest', 'field', 'stone', 'lake', 'meadow'];
const NICK = ['red', 'white', 'black', 'young', 'old', 'strong', 'wise'];

/** A family's naming customs, drawn once from its seed; a language sometimes differs in one. */
export function namingCustoms(familySeed, langKey, state) {
    const f = derive(familySeed, 'naming-customs');
    const pick = (rng, shares) => { let r = rng.float(0, 1); for (const [k, p] of shares) { if ((r -= p) < 0) return k; } return shares[shares.length - 1][0]; };
    const given = pick(f, [['two', 0.35], ['one', 0.45], ['god', 0.2]]);
    let family = pick(f, [['inherited', 0.55], ['parent', 0.3], ['none', 0.15]]);
    const possessorFirst = state.syntax?.genitive === 'GenN';
    let familyFirst = f.bool(possessorFirst ? 0.55 : 0.08);
    // a language going its own way in one custom (Icelandic kept patronymics when its Scandinavian sisters took surnames)
    const own = derive(familySeed, langKey, 'naming-own');
    if (own.bool(0.2)) {
        if (own.bool(0.5)) family = family === 'inherited' ? 'parent' : 'inherited';
        else familyFirst = !familyFirst;
    }
    return { given, family, familyFirst, possessorFirst };
}

/** One line on a people's customs. */
export function describeCustoms(c) {
    const given = { two: 'a given name of two parts, as Wulfstan "wolf stone"', one: 'a given name of one word with a meaning, as Hebrew Tamar "palm"', god: 'a given name with a god in it, as Daniel "god judges"' }[c.given];
    const family = { inherited: `an inherited family name from ${SURNAMES_FROM} AFA (from a trade, a place, a father or a nickname), a byname before`, parent: 'no family name: the father\'s or mother\'s name instead, as Icelandic -son and -dóttir', none: 'one name only, with a byname where two must be told apart' }[c.family];
    return `${given}; ${family}; ${c.familyFirst ? 'the family name first' : 'the given name first'}`;
}

/**
 * People's names. `state` is the language as it stood in `year`; `customs`
 * from namingCustoms. Returns [{ given, family?, full, ipa, meaning, sex }].
 */
export function makePeople(state, customs, { count = 20, sex = 'mixed', year = 1765, seed = 'people' } = {}) {
    const pt = state.phonotactics;
    const live = state.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
    const byGloss = new Map();
    for (const e of live) if (!byGloss.has(e.gloss) || (e.core && !byGloss.get(e.gloss).core)) byGloss.set(e.gloss, e);
    const pool = (gs) => gs.map((g) => byGloss.get(g)).filter(Boolean);
    const firsts = pool([...QUALITY, ...THING]), heads = pool(HEAD), trades = pool(TRADE), places = pool(PLACE), nicks = pool(NICK);
    const god = byGloss.get('god'), son = byGloss.get('son'), daughter = byGloss.get('daughter') || byGloss.get('child');
    const clip = (form, n) => { const syl = syllabify(form, pt); return syl.length <= n ? form : syl.slice(0, n).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]); };
    const join = (a, b) => repairClusters(repairHiatus([...a, ...b], pt), pt);
    // the first letter capitalised, past a glottal stop's apostrophe ('Yi, not 'yi)
    const cap = (s) => s.replace(/\p{L}/u, (c) => c.toUpperCase());
    const name = (form, meaning) => ({ form, ipa: wordToIpa(form), spelling: cap(state.romanisation.spell(form)), meaning });
    // modifier then head where the language puts its adjectives first (Wulf-stan), else head then modifier
    const modFirst = state.syntax?.adjective !== 'NAdj';
    const givenName = (rng, female) => {
        if (customs.given === 'two' && firsts.length && heads.length) {
            const a = rng.pick(firsts), b = rng.pick(female ? [...heads, ...firsts] : heads);
            const [x, y] = modFirst ? [a, b] : [b, a];
            return name(join(clip(x.form, 2), clip(y.form, 1)), `${x.gloss} ${y.gloss}`);
        }
        if (customs.given === 'god' && god && firsts.length && rng.bool(0.7)) {
            const a = rng.pick(firsts);
            const [x, y] = rng.bool(0.5) ? [god, a] : [a, god];
            return name(join(clip(x.form, 2), clip(y.form, 1)), `${x.gloss} ${y.gloss}`);
        }
        const e = rng.pick(firsts.length ? [...firsts, ...heads] : live);
        return name(clip(e.form, 3), e.gloss);
    };
    // "son of" and "daughter of": the parent's name with the word, as the possessor goes (Johnson; ibn Rashid)
    const parentName = (rng, female) => {
        const parent = givenName(rng, false);
        const w = female ? daughter : son;
        if (!w) return { ...parent, meaning: `child of ${parent.spelling}` };
        const kin = clip(w.form, 1);
        const form = customs.possessorFirst ? join(parent.form, kin) : join(kin, parent.form);
        return name(form, `${female ? 'daughter' : 'son'} of ${parent.spelling} (“${parent.meaning}”)`);
    };
    const familyName = (rng) => {
        const kind = rng.pick(['parent', 'trade', 'trade', 'place', 'nick']);
        if (kind === 'parent') return parentName(rng, false);
        const e = rng.pick(kind === 'trade' ? trades : kind === 'place' ? places : nicks);
        return e ? name(clip(e.form, 3), `${kind === 'trade' ? 'the' : kind === 'place' ? 'of the' : 'the'} ${e.gloss}`) : parentName(rng, false);
    };
    // a mother's name ("daughter of Tamar"), or both parents' (Spanish two surnames)
    const kinOf = (female) => (female ? daughter : son);
    const lineName = (rng, female, whose) => {
        if (whose === 'father') return parentName(rng, female);
        const mother = givenName(rng, true);
        const w = kinOf(female);
        const kin = w ? clip(w.form, 1) : null;
        const m = kin ? name(customs.possessorFirst ? join(mother.form, kin) : join(kin, mother.form), `${female ? 'daughter' : 'son'} of ${mother.spelling} (“${mother.meaning}”, the mother)`) : { ...mother, meaning: `child of ${mother.spelling}, the mother` };
        if (whose === 'mother') return m;
        const f = parentName(rng, female);
        return name(join(f.form, m.form), `${f.meaning} and ${m.meaning}`);
    };
    // a clan's name: an animal, a place or a forebear, as Earth's clans are named (the Wolf clan, Clan Donald)
    const clanName = (rng) => {
        const kind = rng.pick(['animal', 'animal', 'place', 'forebear']);
        if (kind === 'forebear') { const p = givenName(rng, false); return name(p.form, `the clan of ${p.spelling} (“${p.meaning}”)`); }
        const e = rng.pick(kind === 'animal' ? heads : places);
        return e ? name(clip(e.form, 3), `the ${e.gloss} clan`) : parentName(rng, false);
    };
    // a family or clan name, by the line the custom follows; both lines joined where descent runs both ways
    const lineFamily = (rng, clan) => {
        const one = () => (clan ? clanName(rng) : familyName(rng));
        if (customs.parent !== 'both') return one();
        const a = one(), b = one();
        return name(join(a.form, b.form), `${a.meaning}, and ${b.meaning} (the mother's)`);
    };
    const modern = (rng, female) => {
        let second = null;
        if (customs.second === 'inherited') second = lineFamily(rng, false);
        else if (customs.second === 'clan') second = lineFamily(rng, true);
        else if (customs.second === 'parent') second = lineName(rng, female, customs.parent);
        else if (customs.byname && rng.bool(0.3) && trades.length) { const e = rng.pick(trades); second = name(clip(e.form, 3), `the ${e.gloss} (a byname)`); }
        // marriage: a married woman's (or, where the husband takes it, a married man's) family name
        const named = ['inherited', 'clan'].includes(customs.second);
        let married = null;
        const r2 = derive(seed, 'married', rng.next());
        if (named && second && r2.bool(0.4) && ((female && ['husband', 'both'].includes(customs.marriage)) || (!female && customs.marriage === 'wife'))) {
            const spouse = lineFamily(r2, customs.second === 'clan');
            married = customs.marriage === 'both' ? name(join(second.form, spouse.form), `${second.meaning}, joined to her husband's ${spouse.meaning}`)
                : { ...spouse, meaning: `${spouse.meaning}, ${female ? "her husband's" : "his wife's"} (born ${second.spelling})` };
        }
        return married || second;
    };
    const out = [];
    const seen = new Set();
    for (let i = 0; out.length < count && i < count * 8; i++) {
        const rng = derive(seed, 'person', i);
        const female = sex === 'women' || (sex === 'mixed' && rng.bool(0.5));
        const given = givenName(rng, female);
        let second = null;
        if (customs.second) second = modern(rng, female);
        else if (customs.family === 'inherited' && year >= SURNAMES_FROM) second = familyName(rng);
        else if (customs.family === 'parent' || customs.family === 'inherited') second = parentName(rng, female);
        else if (rng.bool(0.3) && trades.length) { const e = rng.pick(trades); second = name(clip(e.form, 3), `the ${e.gloss} (a byname)`); }
        const parts = second ? (customs.familyFirst && (customs.second ? ['inherited', 'clan'].includes(customs.second) : customs.family === 'inherited') ? [second, given] : [given, second]) : [given];
        const full = parts.map((p) => p.spelling).join(' ');
        // no two people with one name, nor (in the first tries) one given name twice
        if (seen.has(full) || (i < count * 4 && seen.has(`given:${given.spelling}`))) continue;
        seen.add(full);
        seen.add(`given:${given.spelling}`);
        out.push({ given, family: second, full, ipa: parts.map((p) => p.ipa).join(' '), sex: female ? 'f' : 'm', parts });
    }
    return out;
}
