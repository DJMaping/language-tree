/**
 * Proverbs and sayings (DJ, 20 Dec 2026, pick 6): a few sayings per language,
 * made from its own words and its own world, said by the translator
 * (text/translate, Rust) in its words, endings and order.
 *
 * HOW PROVERBS ARE BUILT ON EARTH (what the bank below imitates)
 *
 *  Proverbs are short, fixed, traditional sentences of wisdom that speak of
 *  one thing to mean another (Mieder 2004, Proverbs: A Handbook, ch. 1;
 *  Norrick 1985, How Proverbs Mean). They are built on a few recurring
 *  frames, the same across unrelated languages, and a culture fills the frame
 *  with its own things: the English bird in the hand is a Spanish bird and a
 *  hundred flying, an Italian egg today and a hen tomorrow.
 *
 *  Dundes (1975, "On the structure of the proverb", Proverbium 25) shows
 *  every proverb has a topic and a comment, and splits them into the
 *  identificational ("Time is money": A is B) and the oppositional, where the
 *  two halves are set against each other by a negation ("A crow does not peck
 *  out a crow's eye"), a comparison ("Better X than Y") or a lack ("No smoke
 *  without fire"). Kuusi's international type system (Lauhakangas 2001, The
 *  Matti Kuusi International Type System of Proverbs, FF Communications 275)
 *  groups the world's proverbs by such frames and finds the same frame filled
 *  with local animals, crops and weather. Mieder (2004: 7) lists the commonest
 *  frames: "Better X than Y", "Like X, like Y", "No X without Y", "One X does
 *  not make a Y", "Where there is X there is Y", "If X, then Y". Arora (1984,
 *  "The perception of proverbiality", Proverbium 1) names what makes a saying
 *  sound like a proverb: parallel halves, antithesis, ellipsis, metaphor,
 *  rhyme and alliteration.
 *
 * WHAT THE ENGINE DOES
 *
 *  Each frame below is a real one, with its Earth instances. Its slots are
 *  filled from the language's own words (a slot is filled only with a meaning
 *  the language has a word for), weighted toward the language's world: the
 *  animals and crops its own people tamed or took up (species.js), the fine
 *  words of the land it lives in (environment.js: cold, dry, tropical, coast),
 *  and its faith (faith.js). A frame tied to a land (the calm sea, the dry
 *  well) is offered only to a people that lives in one. The English is then
 *  said by the translator, so the proverb is the language as it stands (a
 *  reroll changes it), with its word-for-word gloss, and the idiomatic
 *  meaning beside it. Each draw comes from its own derive() stream.
 */

import { derive } from '../rng.js';
import { dict } from '../own.js';

/** Dundes's and Mieder's frames, as the view names them. */
export const TYPES = dict({
    equational: { name: 'A is B', note: 'identificational: the topic is said to be the comment (Dundes 1975), as "Time is money"' },
    negative: { name: 'X does not Y', note: 'oppositional by negation (Dundes 1975), as "A crow does not peck out a crow\'s eye"' },
    comparative: { name: 'Better X than Y', note: 'oppositional by comparison, one of the commonest frames (Mieder 2004)' },
    conditional: { name: 'If X, then Y', note: 'a condition and its result (Mieder 2004), as "When the cat\'s away, the mice will play"' },
    existential: { name: 'No X without Y', note: 'oppositional by lack (Mieder 2004), as "No smoke without fire"' },
    causal: { name: 'X makes Y', note: 'a cause and its effect said as a truth for all time, as "Practice makes perfect"' },
    imperative: { name: 'Do (not) X', note: 'advice said as a command, as "Do not count your chickens before they hatch"' },
    parallel: { name: 'X, but Y', note: 'two halves set side by side, a mark of proverbs (Arora 1984), as "Trust in God, but tie your camel"' },
});

/**
 * The fillers of each slot class: [gloss, tag, English plural?]. A tag ties a
 * filler to a people's world: 'cold', 'polar', 'dry', 'tropical', 'coast'
 * (environment.js flags), 'farm' (it grows crops), 'herd' (it keeps beasts),
 * 'faith' (it holds a faith).
 */
export const SLOTS = dict({
    beast: [['wolf', null], ['dog', null], ['bear', 'cold'], ['fox', null], ['crow', null], ['hawk', null], ['snake', 'tropical'], ['lion', 'dry'],
        ['tiger', 'tropical'], ['crocodile', 'tropical'], ['shark', 'coast'], ['eagle', null], ['cat', null], ['leopard', 'tropical']],
    herd: [['sheep', 'herd'], ['goat', 'herd'], ['cow', 'herd'], ['horse', 'herd'], ['camel', 'dry'], ['donkey', 'herd'], ['pig', 'farm'], ['ox', 'farm'],
        ['reindeer', 'polar'], ['buffalo', 'tropical']],
    crop: [['grain', 'farm'], ['wheat', 'farm'], ['barley', 'farm'], ['rice', 'tropical'], ['millet', 'dry'], ['fruit', null], ['bean', 'farm'], ['date', 'dry']],
    fruit: [['fruit', null], ['apple', 'cold'], ['nut', null], ['plum', null], ['date', 'dry'], ['fig', 'dry'], ['coconut', 'tropical'], ['berry', 'cold']],
    water: [['river', null], ['lake', null], ['sea', 'coast'], ['well', 'dry'], ['pool', null]],
    sacred: [['god', 'faith', 'gods'], ['spirit', null, 'spirits'], ['ancestor', null, 'ancestors']],
    sailor: [['sailor', 'coast'], ['fisherman', 'coast']],
});

/**
 * The bank. `en` is the English with {x}/{y} slots ({x.pl} the plural);
 * a frame has `slots` (each slot from a class) or `fills` (whole fills, with
 * a tag and, where the fill changes it, its own meaning). `needs` is a tag a
 * people must have for the frame to be offered at all.
 */
export const PROVERBS = [
    {
        id: 'same-kind', type: 'negative', en: 'A {x} does not eat a {x}.', slots: { x: 'beast' },
        meaning: 'Those of one kind do not turn on each other.',
        earth: ['Latin "canis caninam non est", a dog does not eat dog (Varro, De lingua Latina)', 'German "Eine Krähe hackt der anderen kein Auge aus", a crow does not peck out another crow\'s eye', 'Russian "Ворон ворону глаз не выклюет", the same of ravens'],
    },
    {
        id: 'one-many', type: 'negative', en: 'One {x} does not make a {y}.',
        fills: [[{ x: 'tree', y: 'forest' }, null], [{ x: 'bird', y: 'summer' }, null], [{ x: 'stone', y: 'wall' }, null]],
        meaning: 'One alone cannot do the work of many; one sign does not prove a thing.',
        earth: ['Chinese 独木不成林, a single tree does not make a forest', 'Greek "μία χελιδὼν ἔαρ οὐ ποιεῖ", one swallow does not make a spring (Aristotle, Nicomachean Ethics 1.7)', 'English "one swallow does not make a summer"'],
    },
    {
        id: 'bird-hand', type: 'comparative', en: 'Better one {x} in the hand than two in the {y}.',
        fills: [[{ x: 'bird', y: 'bush' }, null], [{ x: 'bird', y: 'tree' }, null], [{ x: 'fish', y: 'sea' }, 'coast'], [{ x: 'fish', y: 'river' }, null]],
        meaning: 'A small thing you have is worth more than a big thing you hope for.',
        earth: ['English "a bird in the hand is worth two in the bush" (Heywood 1546)', 'Spanish "más vale pájaro en mano que cien volando", better a bird in the hand than a hundred flying', 'Italian "meglio un uovo oggi che una gallina domani", better an egg today than a hen tomorrow'],
    },
    {
        id: 'when-away', type: 'conditional', en: 'When the {x} is away, the {y.pl} dance.',
        fills: [[{ x: 'cat', y: ['mouse', 'mice'] }, null], [{ x: 'hawk', y: ['bird', 'little birds'] }, null], [{ x: 'wolf', y: ['goat', 'goats'] }, 'herd'],
            [{ x: 'snake', y: ['frog', 'frogs'] }, 'tropical']],
        meaning: 'Without the one in charge, the rest do as they please.',
        earth: ['French "quand le chat n\'est pas là, les souris dansent", when the cat is not there the mice dance', 'German "ist die Katze aus dem Haus, tanzen die Mäuse"', 'English "when the cat\'s away, the mice will play"'],
    },
    {
        id: 'still-water', type: 'conditional', en: 'If the {x} is quiet, the water is deep.', slots: { x: 'water' },
        meaning: 'Quiet people often have the deepest thoughts.',
        earth: ['English "still waters run deep"', 'Latin "altissima quaeque flumina minimo sono labuntur", the deepest rivers flow with least sound (Quintus Curtius Rufus)', 'Russian "в тихом омуте черти водятся", devils live in a quiet pool'],
    },
    {
        id: 'no-without', type: 'existential', en: 'There is no {x} without {y}.',
        fills: [[{ x: 'smoke', y: 'fire' }, null, 'Every rumour has some truth behind it.'], [{ x: 'flower', y: 'a thorn' }, null, 'There is no good thing without some bad.'],
            [{ x: 'honey', y: 'bees' }, null, 'Nothing sweet is had without some pain.'], [{ x: 'harvest', y: 'rain' }, 'farm', 'Nothing grows without its season\'s gift.']],
        meaning: 'Every rumour has some truth behind it.',
        earth: ['German "kein Rauch ohne Feuer", no smoke without fire', 'German "keine Rose ohne Dornen", no rose without thorns', 'Latin "nulla rosa sine spinis"'],
    },
    {
        id: 'count-before', type: 'imperative', en: 'Do not count the {x} before the harvest.', slots: { x: 'crop' },
        meaning: 'Do not rely on gains you do not yet have.',
        earth: ['English "don\'t count your chickens before they are hatched" (after Aesop\'s milkmaid)', 'Russian "цыплят по осени считают", chickens are counted in autumn', 'German "man soll den Tag nicht vor dem Abend loben", do not praise the day before evening'],
    },
    {
        id: 'fruit-tree', type: 'negative', en: 'The {x} does not fall far from the tree.', slots: { x: 'fruit' },
        meaning: 'Children are like their parents.',
        earth: ['German "der Apfel fällt nicht weit vom Stamm"', 'Russian "яблоко от яблони недалеко падает", the apple falls not far from the apple tree', 'English "the apple never falls far from the tree"'],
    },
    {
        id: 'soft-hard', type: 'parallel', en: 'Soft {x} breaks hard stone.',
        fills: [[{ x: 'water' }, null], [{ x: 'rain' }, null], [{ x: 'wind' }, 'dry'], [{ x: 'snow' }, 'cold']],
        meaning: 'Patience does what force cannot.',
        earth: ['Latin "gutta cavat lapidem", the drop hollows the stone (Ovid, Epistulae ex Ponto 4.10.5)', 'Swahili "haba na haba hujaza kibaba", little by little fills the measure', 'Chinese 水滴石穿, dripping water pierces stone'],
    },
    {
        id: 'trust-tie', type: 'parallel', en: 'Trust the {x.pl}, but tie your {y}.', slots: { x: 'sacred', y: 'herd' },
        meaning: 'Have faith, but do your own part.',
        earth: ['Arabic, from the hadith "tie it and trust" told of a man\'s camel (al-Tirmidhi 2517)', 'Russian "на Бога надейся, а сам не плошай", hope in God but do not fail yourself', 'Greek "σὺν Ἀθηνᾷ καὶ χεῖρα κίνει", with Athena, move your hand too'],
    },
    {
        id: 'pray-plough', type: 'parallel', en: 'Pray, but plough your field.', fills: [[{}, 'faith']], needs: 'faith',
        meaning: 'Prayer is no substitute for work.',
        earth: ['Russian "Богу молись, а к берегу гребись", pray to God but row to the shore', 'Latin "ora et labora", pray and work (the Benedictine rule)'],
    },
    {
        id: 'eye-master', type: 'causal', en: 'The eye of the master feeds the {x}.', slots: { x: 'herd' },
        meaning: 'Things go well only when the owner watches over them.',
        earth: ['Greek, "the eye of the master fattens the horse" (Aristotle, Oeconomica 1.6)', 'Latin "oculus domini saginat equum"', 'French "l\'œil du maître engraisse le cheval"'],
    },
    {
        id: 'silver-gold', type: 'equational', en: 'Speech is silver, silence is gold.', fills: [[{}, null]],
        meaning: 'It is often wiser to say nothing.',
        earth: ['German "Reden ist Silber, Schweigen ist Gold"', 'Arabic "if speech is of silver, silence is of gold" (إذا كان الكلام من فضة فالسكوت من ذهب)', 'English "speech is silver, silence is golden" (Carlyle, Sartor Resartus, 1836, from the German)'],
    },
    {
        id: 'hunger-bread', type: 'causal', en: 'Hunger makes bread sweet.', fills: [[{}, null]],
        meaning: 'To the hungry, any food tastes good.',
        earth: ['Latin "cibi condimentum esse famem", hunger is the sauce of food (Cicero, De finibus 2.28, after Socrates)', 'German "Hunger ist der beste Koch"', 'Spanish "a buen hambre no hay pan duro", to good hunger no bread is hard'],
    },
    {
        id: 'calm-sea', type: 'negative', en: 'A calm sea does not make a good {x}.', slots: { x: 'sailor' }, needs: 'coast',
        meaning: 'Hard times make people able.',
        earth: ['English "a smooth sea never made a skilful sailor" (often called African; its source is unknown)'],
    },
    {
        id: 'dry-well', type: 'conditional', en: 'When the well is dry, we know the value of water.', fills: [[{}, 'dry']], needs: 'dry',
        meaning: 'We learn what a thing is worth only when we lose it.',
        earth: ['English "we never know the worth of water till the well is dry" (Thomas Fuller, Gnomologia, 1732)', 'Spanish "nadie sabe lo que tiene hasta que lo pierde", no one knows what they have until they lose it'],
    },
    {
        id: 'summer-winter', type: 'imperative', en: 'In summer, think of winter.', fills: [[{}, 'cold']], needs: 'cold',
        meaning: 'Store up in good times for the bad.',
        earth: ['Aesop, "The Ant and the Grasshopper" (Perry 373)', 'English "make hay while the sun shines" (Heywood 1546)', 'Russian "готовь сани летом, а телегу зимой", ready the sledge in summer and the cart in winter'],
    },
];

export const SOURCES = [
    'Arora, S. L. 1984. The perception of proverbiality. Proverbium 1: 1-38.',
    'Dundes, A. 1975. On the structure of the proverb. Proverbium 25: 961-973.',
    'Lauhakangas, O. 2001. The Matti Kuusi International Type System of Proverbs. FF Communications 275. Academia Scientiarum Fennica.',
    'Mieder, W. 2004. Proverbs: A Handbook. Greenwood.',
    'Norrick, N. R. 1985. How Proverbs Mean: Semantic Studies in English Proverbs. Mouton.',
    'Taylor, A. 1931. The Proverb. Harvard University Press.',
];

const ENV = ['cold', 'polar', 'dry', 'tropical', 'coast'];
const CROPS = ['grain', 'food', 'yam', 'crop'];

const live = (st) => st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);

/** The language's word for each meaning (its core word first). */
function wordsBy(st) {
    const by = new Map();
    for (const e of live(st)) if (!by.has(e.gloss) || (e.core && !by.get(e.gloss).core)) by.set(e.gloss, e);
    return by;
}

/**
 * The world a language's words show: the lands it lives in (`lands`, its
 * flags in data/canon/environment.json, else its environment words, which an
 * old homeland's words may still be among), the animals and crops its people
 * tamed or took up (its species words), and its faith (its faith words, or
 * `faith` given).
 * -> { env: [flag], animals: [gloss], crops: [gloss], faith: name|null, tags: [tag] }
 */
export function cultureOf(st, faith = null, lands = null) {
    const env = [], animals = [], crops = [];
    let held = faith?.name ?? null;
    for (const e of live(st)) {
        if (e.environment && !env.includes(e.environment)) env.push(e.environment);
        if (e.species?.kind === 'animal' && !animals.includes(e.gloss)) animals.push(e.gloss);
        if (CROPS.includes(e.species?.kind) && !crops.includes(e.gloss)) crops.push(e.gloss);
        if (held == null && e.faith?.name) held = e.faith.name;
    }
    const where = lands ? ENV.filter((f) => lands[f]) : ENV.filter((f) => env.includes(f));
    const tags = [...where];
    if (crops.length) tags.push('farm');
    if (animals.length) tags.push('herd');
    if (held != null) tags.push('faith');
    return { env: where, animals, crops, faith: held, tags };
}

/** A weighted pick: [{item, w}] -> item (one draw). */
function pickShare(rng, items) {
    let total = 0;
    for (const x of items) total += x.w;
    let r = rng.float(0, total);
    for (const x of items) { if ((r -= x.w) < 0) return x.item; }
    return items[items.length - 1].item;
}

/** How much a people's world favours a tag: its own 3, untied 1, another way of life 0.6, another land 0.2. */
function weightOf(tag, culture) {
    if (tag == null) return 1;
    if (culture.tags.includes(tag)) return 3;
    return ENV.includes(tag) ? 0.2 : 0.6;
}

/**
 * The fillers of a slot class the language has a word for: [{gloss, plural, tag}].
 * (Andah's own tamed species are named by their Andah names, which the
 * translator reads as names, so they weigh in through the 'farm' and 'herd'
 * tags, not as words.)
 */
function fillersOf(cls, by) {
    return (SLOTS[cls] || []).filter(([g]) => by.has(g)).map(([g, tag, pl]) => ({ gloss: g, plural: pl ?? null, tag }));
}

/** The frame's English with its slots filled: fill is { x: gloss | [gloss, plural] }. */
function fillEnglish(en, fill) {
    return en.replace(/\{(\w)(\.pl)?\}/g, (m, k, pl) => {
        const v = fill[k];
        if (Array.isArray(v)) return pl ? v[1] : v[0];
        return v ?? m;
    });
}

/** The glosses a fill needs the language to have (a fill's "a thorn" needs "thorn"). */
function glossesOf(fill) {
    return Object.values(fill).map((v) => (Array.isArray(v) ? v[0] : v).replace(/^(a|an|the) /, ''));
}

/**
 * The candidate fills of one frame for a language, each with its weight and
 * the note of why it suits the people: [{ fill, w, tag, meaning? }].
 */
function candidatesOf(p, by, culture, rng) {
    if (p.fills) {
        return p.fills.filter(([fill]) => glossesOf(fill).every((g) => by.has(g)))
            .map(([fill, tag, meaning]) => ({ fill, w: weightOf(tag, culture), tag, meaning: meaning ?? null }));
    }
    // a slot each, drawn in order; a name used once is not used again in the same saying
    const out = [];
    for (let attempt = 0; attempt < 4; attempt++) {
        const fill = {};
        let w = 1, tag = null, best = -1, ok = true;
        for (const [k, cls] of Object.entries(p.slots)) {
            const used = Object.values(fill).map((v) => (Array.isArray(v) ? v[0] : v));
            const opts = fillersOf(cls, by).filter((x) => !used.includes(x.gloss));
            if (!opts.length) { ok = false; break; }
            const x = pickShare(rng, opts.map((o) => ({ item: o, w: weightOf(o.tag, culture) })));
            fill[k] = x.plural ? [x.gloss, x.plural] : x.gloss;
            // the saying is tied to the world of its best-suited filler
            const xw = weightOf(x.tag, culture);
            if (xw > best) { best = xw; tag = x.tag; }
            w *= xw;
        }
        if (!ok) break;
        if (!out.some((c) => fillEnglish(p.en, c.fill) === fillEnglish(p.en, fill))) out.push({ fill, w, tag, meaning: null });
    }
    return out;
}

/** Why a filler suits the people, for the view. */
function whyOf(tag, culture) {
    if (tag === 'faith') return culture.faith ? `a people of the ${culture.faith} faith` : 'a people with a faith';
    if (tag === 'farm') return 'a people that farms';
    if (tag === 'herd') return 'a people that keeps herds';
    if (tag === 'coast') return 'a people of the coast';
    if (tag === 'dry') return 'a people of a dry land';
    if (tag === 'cold') return 'a people of a cold land';
    if (tag === 'polar') return 'a people of the far north';
    if (tag === 'tropical') return 'a people of a hot, wet land';
    return null;
}

/**
 * A language's proverbs. `say(english)` is the translator bound to the
 * language (-> { sentences: [{spelling, ipa, gloss, words}], missing });
 * `seed` the family's seed and the language (`${seed}|${langId}`); `faith`
 * { name, year } or null; `lands` its environment flags or null; `count`
 * how many.
 * -> { culture, proverbs: [{ id, type, typeName, english, meaning, earth, why, sentences, spelling, ipa, gloss }] }
 */
export function proverbs(st, say, seed, { faith = null, lands = null, count = 6 } = {}) {
    const by = wordsBy(st);
    const culture = cultureOf(st, faith, lands);
    // the frames on offer, in an order drawn with the people's world weighed in
    const offered = PROVERBS.filter((p) => !p.needs || culture.tags.includes(p.needs));
    const order = [];
    const left = offered.map((p) => ({ item: p, w: p.needs ? 3 : 1 }));
    const orng = derive(seed, 'proverbs', 'order');
    while (left.length) {
        const p = pickShare(orng, left);
        order.push(p);
        left.splice(left.findIndex((x) => x.item === p), 1);
    }
    const out = [];
    const perType = new Map();
    for (const p of order) {
        if (out.length >= count) break;
        if ((perType.get(p.type) ?? 0) >= 2) continue;
        const rng = derive(seed, 'proverbs', p.id);
        const cands = candidatesOf(p, by, culture, rng);
        // the best-suited fills first, as drawn
        const tried = [];
        while (cands.length && tried.length < 3) {
            const c = pickShare(rng, cands.map((x) => ({ item: x, w: x.w })));
            cands.splice(cands.indexOf(c), 1);
            const english = fillEnglish(p.en, c.fill);
            tried.push(english);
            let r;
            try { r = say(english); } catch { continue; }
            if (!r?.sentences?.length || r.missing?.size || r.missing?.length) continue;
            const spelling = r.sentences.map((x) => x.spelling).join(' ');
            if (!spelling) continue;
            out.push({
                id: p.id, type: p.type, typeName: TYPES[p.type].name, english, meaning: c.meaning ?? p.meaning, earth: p.earth,
                why: whyOf(c.tag, culture), sentences: r.sentences, spelling,
                ipa: r.sentences.map((x) => x.ipa).join(' ‖ '), gloss: r.sentences.map((x) => x.gloss).filter(Boolean).join(' | '),
            });
            perType.set(p.type, (perType.get(p.type) ?? 0) + 1);
            break;
        }
    }
    return { culture, proverbs: out };
}
