/**
 * Slang and swearing (DJ, 19 Dec 2026, picks 6 and 7 of the overnight list:
 * "anything goes except slurs about real groups"; "follow Earth, not every
 * culture swears by the sacred"). Every oath, insult, curse, minced form and
 * slang word is made from the language's own words as it stands (nothing is
 * stored, so a reroll changes them), and none is a calque of an English
 * obscenity: the engine picks a CONCEPT (dung, plague, dog, the gods) and
 * says it in the language's words and order.
 *
 * HOW SWEARING WORKS ON EARTH (what this module imitates)
 *
 *  Uses. Pinker (2007, The Stuff of Thought, ch. 7) separates five: swearing
 *  that is descriptive ("let's fuck"), idiomatic ("it's fucking cold"), abusive
 *  ("you bastard"), emphatic ("this is fucking true") and cathartic ("ouch,
 *  damn!"). The module makes the abusive (insults, curses), the cathartic and
 *  emphatic (exclamations, oaths), and the idiomatic (intensifier slang).
 *
 *  Taboo domains. Strong words come from what a society treats as sacred,
 *  dirty, dangerous or shameful: religion and the sacred; sex and the body's
 *  private parts; excrement and other bodily effluvia; disease; death and the
 *  dead; family and ancestors (the insult is aimed at your mother or your
 *  line); animals thought unclean or stupid; and folly or low status (Ljung
 *  2011, Swearing: A Cross-Cultural Linguistic Study, 25 languages; Allan and
 *  Burridge 2006, Forbidden Words; Hughes 1991, Swearing: A Social History;
 *  Andersson and Trudgill 1990, Bad Language; Jay 1992, Cursing in America).
 *
 *  Which domain leads differs by culture, and not every culture swears by
 *  the sacred. Religious oaths dominate in the Catholic south and some
 *  neighbours (Spanish "me cago en Dios", Italian "porco dio", Quebec French
 *  sacres such as "tabarnak" "tabernacle", Finnish "perkele" "devil",
 *  Swedish "fan" "the devil"); the body and excrement lead in the Germanic
 *  north (English, German "Scheisse", Danish); the family leads in Russian
 *  mat, Turkish, Arabic and Mandarin ("your mother"); disease leads in Dutch
 *  and Flemish ("kanker", "tyfus"; Van Oudenhoven et al. 2008, "Terms of abuse
 *  as expression and reinforcement of cultures"); animals lead in Indonesian
 *  and Persian ("dog"); Japanese has few obscenities and abuses by folly and
 *  status ("baka" "fool"). The shares below are rough estimates of how the
 *  world's languages split, mine and not a published count.
 *
 *  Minced oaths (Hughes 1991; Allan and Burridge 2006). A strong word that is
 *  too strong to say is softened by changing its sound: a vowel (gosh, golly
 *  for God), a clip (Jeez for Jesus), or a harmless word that begins alike
 *  (sugar for shit, fudge, darn for damn). The substitute keeps the shape of
 *  the oath, so the hearer still hears it.
 *
 *  Slang (Eble 1996, Slang and Sociability; Mattiello 2008, An Introduction to
 *  English Slang). It forms by clipping (info, uni), metaphor (bread, dough for
 *  money), reversal (bad, sick, wicked for good), borrowing, kin terms
 *  stretched to friends (bro, hermano, akhi), and an old word of death or
 *  hell turned to an intensifier ("deadly good", "awfully", "hellish").
 *
 * WHAT THE ENGINE KNOWS, and uses to place a language
 *  Its family seed (a family's swearing culture is drawn once; a language now
 *  and then goes its own way, one in four); whether it has taken up a faith
 *  (a people with one is likelier to swear by it than a people without);
 *  and which of the taboo-prone meanings (replacement.js TABOO_PRONE) the
 *  language has avoided by a circumlocution, which marks that domain as
 *  touchy there. A new random draw each has its own derive() stream.
 */

import { derive } from '../rng.js';
import { wordToIpa } from '../features.js';
import { repairClusters, repairHiatus, syllabify } from '../phonology/phonotactics.js';
import { dict } from '../own.js';

/** The domains, with the Earth cases a reader can check. */
export const DOMAINS = dict({
    sacred: { name: 'Religion and the sacred', earth: 'Spanish "me cago en Dios", Quebec sacres, Finnish perkele, Swedish fan' },
    excrement: { name: 'Excrement and bodily effluvia', earth: 'English and German (Scheisse), Danish' },
    sex: { name: 'Sex and the private body (kept mild here)', earth: 'English, Russian mat, Arabic' },
    kin: { name: 'Family and ancestors', earth: 'Russian mat, Turkish, Arabic, Mandarin "your mother"' },
    disease: { name: 'Disease', earth: 'Dutch kanker and tyfus, Yiddish' },
    death: { name: 'Death and the dead', earth: 'Dutch, Italian, many curses ("drop dead")' },
    animal: { name: 'Animals', earth: 'Indonesian anjing "dog", Persian, Korean, Mandarin "turtle egg"' },
    folly: { name: 'Folly and low status', earth: 'Japanese baka "fool", Chinese, Thai' },
});

/**
 * The swearing cultures, at rough Earth shares (my estimates, see above),
 * each with its leading and its second domain.
 */
export const ARCHETYPES = [
    { id: 'oath', share: 0.28, name: 'Oath culture', domains: ['sacred', 'excrement'], earth: 'Spanish, Italian, Quebec French, Finnish, Swedish, Polish, Filipino' },
    { id: 'bodily', share: 0.22, name: 'Body culture', domains: ['excrement', 'sex'], earth: 'English, German, Danish, Norwegian' },
    { id: 'kin', share: 0.18, name: 'Family culture', domains: ['kin', 'sex'], earth: 'Russian, Turkish, Arabic, Mandarin, Hindi' },
    { id: 'disease', share: 0.08, name: 'Disease culture', domains: ['disease', 'death'], earth: 'Dutch, Flemish, Yiddish' },
    { id: 'animal', share: 0.14, name: 'Beast culture', domains: ['animal', 'kin'], earth: 'Indonesian, Persian, Korean' },
    { id: 'status', share: 0.10, name: 'Status culture', domains: ['folly', 'animal'], earth: 'Japanese, Chinese, Thai' },
];

/** The meanings replacement.js treats as taboo-prone, grouped by the domain they touch. */
const TABOO_DOMAIN = dict({ sacred: ['god', 'spirit', 'curse'], death: ['die', 'kill', 'corpse', 'blood'], disease: ['sickness', 'fear'] });

export const SOURCES = [
    'Allan, K. and Burridge, K. 2006. Forbidden Words: Taboo and the Censoring of Language. Cambridge University Press.',
    'Andersson, L.-G. and Trudgill, P. 1990. Bad Language. Blackwell.',
    'Eble, C. 1996. Slang and Sociability: In-group Language among College Students. University of North Carolina Press.',
    'Hughes, G. 1991. Swearing: A Social History of Foul Language, Oaths and Profanity in English. Blackwell.',
    'Jay, T. 1992. Cursing in America. John Benjamins.',
    'Ljung, M. 2011. Swearing: A Cross-Cultural Linguistic Study. Palgrave Macmillan.',
    'Mattiello, E. 2008. An Introduction to English Slang. Polimetrica.',
    'Pinker, S. 2007. The Stuff of Thought, ch. 7 "The Seven Words You Can\'t Say on Television". Viking.',
    'Van Oudenhoven, J. P. et al. 2008. Terms of abuse as expression and reinforcement of cultures. International Journal of Intercultural Relations 32.',
];

/** Pinker's five uses, and which the view shows. */
export const USES = [
    ['descriptive', 'swearing that names the act (left out here)'],
    ['idiomatic', 'swearing as a way to say very or bad: the intensifier slang'],
    ['abusive', 'swearing at someone: the insults and curses'],
    ['emphatic', 'swearing to stress a point: the oaths'],
    ['cathartic', 'swearing at pain or surprise: the exclamations'],
];

function pickShare(rng, items) {
    const total = items.reduce((a, x) => a + x.w, 0);
    let r = rng.float(0, total);
    for (const x of items) { if ((r -= x.w) < 0) return x.item; }
    return items[items.length - 1].item;
}

/**
 * A language's swearing culture. `faith` is { name, year } or null; `tabooed` a
 * Set of the domains whose meanings the language avoids by circumlocution.
 * -> { archetype, domains: [primary, secondary], own, why }
 */
export function swearingCulture(familySeed, langKey, { faith = null, tabooed = new Set() } = {}) {
    const base = ARCHETYPES.map((a) => ({ item: a, w: a.share }));
    const family = pickShare(derive(familySeed, 'swearing-culture'), base);
    let arch = family, own = false;
    const why = [];
    // a language going its own way, one in four; its faith and avoided words weigh in
    const rng = derive(familySeed, langKey, 'swearing-own');
    if (rng.bool(0.25)) {
        const weighted = ARCHETYPES.map((a) => {
            let w = a.share;
            if (a.id === 'oath') w *= faith ? 1.4 : 0.55;
            if (a.id === 'disease' && tabooed.has('disease')) w *= 1.5;
            if (a.id === 'disease' && tabooed.has('death')) w *= 1.3;
            return { item: a, w };
        });
        arch = pickShare(rng, weighted);
        own = arch.id !== family.id;
    }
    // a family's oath culture swears by its faith only if the language has one: without a faith the oaths are by spirits and ancestors
    let domains = [...arch.domains];
    if (faith && arch.id !== 'oath' && tabooed.has('god') && derive(familySeed, langKey, 'swearing-faith').bool(0.35)) {
        domains = [domains[0], 'sacred'];
        why.push('it avoids the plain word for a god, and so its second-strongest oaths are by the sacred');
    }
    if (arch.id === 'oath' && !faith) why.push('no faith has reached it, so its oaths are by spirits and ancestors');
    if (arch.id === 'oath' && faith) why.push(`its oaths are by the holy things of the ${faith.name} faith`);
    if (!why.length) why.push(`like ${arch.earth}`);
    const text = why.join('; ');
    return { archetype: arch, domains, own, why: text.charAt(0).toUpperCase() + text.slice(1) };
}

/** Which domains' taboo-prone meanings the language has avoided by naming them some other way. */
export function taboosAvoided(state) {
    const live = state.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
    const out = new Set();
    for (const [dom, glosses] of Object.entries(TABOO_DOMAIN)) {
        for (const g of glosses) {
            const e = live.find((x) => x.gloss === g && x.core) || live.find((x) => x.gloss === g);
            if (e?.derivedFrom || (e && String(e.id).includes('~'))) { out.add(dom); out.add(g); }
        }
    }
    return out;
}

// ── tools over one language's words ──────────────────────────────────────────

function toolsOf(state) {
    const live = state.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
    const by = new Map();
    for (const e of live) if (!by.has(e.gloss) || (e.core && !by.get(e.gloss).core)) by.set(e.gloss, e);
    const pt = state.phonotactics;
    const say = (form) => ({ form, ipa: wordToIpa(form), spelling: state.romanisation.spell(form) });
    const headFinal = state.syntax?.genitive === 'GenN' || state.syntax?.adjective !== 'NAdj';
    const compound = (a, b) => {
        const clipTo = (e, n) => { const s = syllabify(e.form, pt); return s.length > n ? s.slice(0, n).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]) : e.form; };
        const [x, y] = headFinal ? [a, b] : [b, a];
        return repairClusters(repairHiatus([...clipTo(x, 2), ...y.form], pt), pt);
    };
    return { live, by, pt, say, compound };
}

const sameSeg = (a, b) => a.ipa === b.ipa;

/**
 * A minced oath for `word` (an entry): its sound softened the way Earth's are.
 * -> { method, form, ipa, spelling, note } or null.
 */
export function mince(state, word, seed, tools = toolsOf(state)) {
    const { live, pt, say } = tools;
    const rng = derive(seed, 'mince', word.id);
    const w = word.form;
    const innocent = new Set(['food', 'plant', 'colour', 'tool', 'craft', 'dwelling', 'weather', 'quantity', 'time', 'nature', 'agriculture']);
    const options = [];
    // (1) a harmless word that begins alike and is as long (sugar for shit)
    const sylls = syllabify(w, pt).length;
    const subs = live.filter((e) => e.id !== word.id && !e.derivedFrom && innocent.has(e.domain) && e.pos !== 'num' && syllabify(e.form, pt).length === sylls && sameSeg(e.form[0], w[0]) && e.ipa !== word.ipa)
        .map((e) => ({ e, score: e.form.reduce((n, s, i) => n + (w[i] && sameSeg(s, w[i]) ? 1 : 0), 0) / Math.max(e.form.length, w.length) }))
        .sort((a, b) => b.score - a.score);
    if (subs.length && subs[0].score >= 0.34) {
        const top = subs.filter((x) => x.score >= subs[0].score - 0.1).slice(0, 4);
        const pick = top[rng.int(0, top.length - 1)].e;
        options.push({ method: 'a harmless word that begins alike', weight: 0.45, form: pick.form, note: `which really means "${pick.gloss}"` });
    }
    // (2) a different vowel in the stressed syllable (gosh, golly for God)
    const vowels = (state.inventory?.vowels || []).filter((v) => v.ipa);
    const vi = w.findIndex((s) => s.type === 'V');
    if (vi >= 0 && vowels.length > 2) {
        const alt = vowels.filter((v) => v.ipa !== w[vi].ipa);
        const pick = alt[Math.floor(rng.float(0, alt.length))];
        const form = repairHiatus([...w.slice(0, vi), pick, ...w.slice(vi + 1)], pt);
        options.push({ method: 'one vowel changed', weight: 0.3, form, note: `${w[vi].ipa} became ${pick.ipa}, as God became gosh` });
    }
    // (3) the first syllable only (Jeez for Jesus)
    const syl = syllabify(w, pt);
    if (syl.length > 1) {
        const form = [...syl[0].onset, ...syl[0].nucleus, ...syl[0].coda];
        if (form.length >= 2) options.push({ method: 'clipped to its first syllable', weight: 0.25, form, note: 'the rest left unsaid, as Jeez for Jesus' });
    } else if (w.length >= 3 && w[w.length - 1].type === 'C') {
        options.push({ method: 'the last sound dropped', weight: 0.25, form: w.slice(0, -1), note: 'the last sound left unsaid, as "Gad" and "Go" for God' });
    }
    if (!options.length) return null;
    const o = pickShare(rng, options.map((x) => ({ item: x, w: x.weight })));
    const form = o.form;
    if (wordToIpa(form) === word.ipa) return null;
    return { method: o.method, note: o.note, ...say(form) };
}

// ── what a language says ─────────────────────────────────────────────────────

const TEMPLATES = dict({
    sacred: { exclamation: ['The gods see it!', 'God help me!', 'Holy god!', 'Heaven help us!'], curse: ['God curse you!', 'The spirits take you!', 'Go to hell!'], insult: ['You are hated by god.'] },
    excrement: { exclamation: ['Dung!', 'Rotten dung!'], curse: ['Eat dung!'], insult: ['You are full of dung.', 'You are dung.'] },
    sex: { exclamation: ['Bottom!'], curse: ['Kiss the bottom!'], insult: ['You are a big bottom.'] },
    kin: { exclamation: ['Mother!'], curse: ['Curse your ancestors!'], insult: ['Your mother is a dog.', 'You are the son of a dog.', 'Your father was a thief.'] },
    disease: { exclamation: ['Plague!', 'Fever!'], curse: ['The plague take you!', 'May fever take you!', 'May sickness eat you!'], insult: ['You are a sickness.'] },
    death: { exclamation: ['Corpse!', 'The dead!'], curse: ['Die!', 'Go and die!', 'May the dead take you!'], insult: ['You are a dead man.'] },
    animal: { exclamation: ['Pig!'], curse: ['Go to the dogs!'], insult: ['You are a pig.', 'You are a dog.', 'You are a donkey.', 'You are a louse.', 'You are a toad.'] },
    folly: { exclamation: ['Fool!'], curse: ['Be quiet, fool!'], insult: ['You are a fool.', 'You have an empty head.', 'You are lazy and fat.', 'You are blind.'] },
});

/** Insult-words made as compounds: [a, b] glosses, said in the language's order. */
const COMPOUNDS = dict({
    excrement: [['dung', 'head'], ['dung', 'mouth']],
    sex: [['bottom', 'head']],
    kin: [['dog', 'son'], ['goat', 'son']],
    disease: [['plague', 'face'], ['sickness', 'bone']],
    death: [['corpse', 'face'], ['dead', 'man']],
    animal: [['pig', 'head'], ['dog', 'face'], ['donkey', 'ear']],
    folly: [['empty', 'head'], ['thick', 'head']],
    sacred: [['god', 'enemy'], ['spirit', 'eater']],
});
/** The strong word of each domain that gets a minced twin. */
const HEADWORDS = dict({ sacred: ['god', 'hell', 'spirit'], excrement: ['dung'], sex: ['bottom'], kin: ['mother'], disease: ['plague', 'fever'], death: ['corpse', 'die'], animal: ['pig', 'dog'], folly: ['fool'] });

/**
 * What a language swears with, in each of its dominant domains.
 * `say(english)` is the translator bound to the language (views/texts.js
 * setterFor or translate): -> { sentences:[{spelling,ipa,gloss}], missing }.
 * -> { culture, domains: [{ id, name, exclamations, curses, insults, words, minced }] }
 */
export function swearing(state, culture, say, seed) {
    const tools = toolsOf(state);
    const out = [];
    culture.domains.forEach((dom, rank) => {
        const t = TEMPLATES[dom];
        const grab = (kind, n) => {
            const got = [];
            for (const en of t[kind]) {
                if (got.length >= n) break;
                let r;
                try { r = say(en); } catch { continue; }
                if (!r || r.missing?.size || r.missing?.length) continue;
                const s = r.sentences.map((x) => x.spelling).join(' ');
                if (!s) continue;
                got.push({ english: en, spelling: s, ipa: r.sentences.map((x) => x.ipa).join(' '), gloss: r.sentences.map((x) => x.gloss).filter(Boolean).join(' '), kind });
            }
            return got;
        };
        const n = rank === 0 ? 3 : 2;
        const words = [];
        for (const [a, b] of COMPOUNDS[dom] || []) {
            const x = tools.by.get(a), y = tools.by.get(b);
            if (!x || !y || words.length >= n) continue;
            const form = tools.compound(x, y);
            words.push({ ...tools.say(form), literal: `${a}-${b}`, how: 'a compound of two ordinary words' });
        }
        const minced = [];
        for (const g of HEADWORDS[dom] || []) {
            const e = tools.by.get(g);
            if (!e || minced.length >= 2) continue;
            const m = mince(state, e, seed, tools);
            if (m) minced.push({ gloss: g, original: { spelling: state.romanisation.spell(e.form), ipa: e.ipa }, ...m });
        }
        out.push({ id: dom, name: DOMAINS[dom].name, rank, earth: DOMAINS[dom].earth, exclamations: grab('exclamation', n), curses: grab('curse', n), insults: grab('insult', n), words, minced });
    });
    return { culture, domains: out };
}

// ── slang ────────────────────────────────────────────────────────────────────

/** The meaning that slang makes of an everyday word: [slang sense, source glosses, how, Earth example]. */
const METAPHORS = [
    ['money', ['bread', 'salt', 'stone', 'shell', 'grain', 'cattle', 'sheep'], 'metaphor, a staple for wealth', 'English bread and dough, Spanish lana "wool", Italian pasta'],
    ['head', ['skull', 'pot', 'stone'], 'metaphor, a part or a vessel for the head', 'English noggin, French "la tête" from Latin testa "pot"'],
    ['to steal', ['take', 'carry'], 'a plain verb narrowed to the crime', 'English lift, nick'],
    ['police', ['soldier', 'guard', 'dog'], 'a guard or a beast for the watch', 'English pigs, French flics'],
    ['drunk', ['full', 'wet'], 'a vessel word for the drunk', 'English loaded, tanked'],
    ['great', ['big', 'strong'], 'size for excellence', 'English great, massive'],
];

/** The words of fashion and the street for a language: { word, sense, how, source, literal, example }. */
export function slang(state, seed) {
    const tools = toolsOf(state);
    const { by, say, live, pt } = tools;
    const out = [];
    const rng = (purpose) => derive(seed, 'slang', purpose);
    // metaphor: a staple or a vessel stands for a thing
    for (const [sense, srcs, how, example] of METAPHORS) {
        if (!by.get(sense) && sense !== 'great') { /* the sense need not have its own word: slang is a second name */ }
        const have = srcs.filter((g) => by.get(g) && !out.some((x) => x.literal === g));
        if (!have.length) continue;
        const g = have[Math.floor(rng('metaphor-' + sense).float(0, have.length))];
        out.push({ ...say(by.get(g).form), sense, how, literal: g, example, kind: 'metaphor' });
        if (out.length >= 3) break;
    }
    // reversal: the word for bad turned to praise (bad, wicked, sick)
    const bad = by.get('bad'), cold = by.get('cold'), hot = by.get('hot');
    if (bad) out.push({ ...say(bad.form), sense: 'excellent', how: 'reversal: the word for "bad" turned to praise among the young', literal: 'bad', example: 'English bad, wicked, sick, Polish ale jazda', kind: 'reversal' });
    const cool = rng('cool').bool(0.5) ? cold : hot;
    if (cool) out.push({ ...say(cool.form), sense: 'fashionable, admired', how: `metaphor: "${cool.gloss}" as a mark of style`, literal: cool.gloss, example: cool.gloss === 'cold' ? 'English cool' : 'English hot, Japanese atsui', kind: 'metaphor' });
    // kin term stretched to a friend (bro, hermano, akhi)
    const bro = by.get('brother');
    if (bro) out.push({ ...say(bro.form), sense: 'friend, mate', how: 'a kin term stretched to anyone close', literal: 'brother', example: 'English bro, Spanish hermano, Arabic akhi', kind: 'kin' });
    // intensifier from death or hell (deadly good, awfully)
    const dead = by.get('dead') || by.get('death') || by.get('hell');
    if (dead) out.push({ ...say(dead.form), sense: 'very, extremely (before an adjective)', how: `an old word of ${dead.gloss === 'hell' ? 'hell' : 'death'} worn down to an intensifier`, literal: dead.gloss, example: 'English deadly, awfully, hellish; French "mortellement"', kind: 'intensifier' });
    // clipping: a long word cut to its first two syllables (info, uni)
    const candidates = live.filter((e) => ['n', 'adj'].includes(e.pos) && !e.paradigm && e.rank != null && e.rank < 1500 && syllabify(e.form, pt).length >= 3)
        .sort((a, b) => a.rank - b.rank);
    for (const e of candidates.slice(0, 40)) {
        if (out.filter((x) => x.kind === 'clipping').length >= 2) break;
        const syl = syllabify(e.form, pt);
        const form = syl.slice(0, 2).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]);
        if (form.length < 3) continue;
        out.push({ ...say(form), sense: e.gloss, how: `clipping: "${state.romanisation.spell(e.form)}" cut to its first two syllables`, literal: e.gloss, example: 'English info, uni, pro', kind: 'clipping' });
    }
    // borrowing: a loanword used for style (a word from a neighbour's speech)
    const loans = live.filter((e) => e.loan && !e.loan.learned && !e.faith && !e.derivedFrom && e.core === false && ['n', 'adj'].includes(e.pos) && e.loan.from);
    if (loans.length) {
        const l = loans[Math.floor(rng('borrow').float(0, loans.length))];
        out.push({ ...say(l.form), sense: `fashionable "${l.gloss}", the neighbours' word`, how: `borrowing: taken from ${l.loan.from}, and kept for the young to be seen using`, literal: l.gloss, example: 'English ciao, kudos, bling', kind: 'borrowing' });
    }
    return out;
}
