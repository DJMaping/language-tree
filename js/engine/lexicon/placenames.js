/**
 * Place names in bulk (4 Nov 2026, DJ: "start creating algorithm or whatever
 * you need to work out how to make huge amounts of city names").
 *
 * `names.js` coins one name from a settlement word and a describing word, and
 * `toponyms.js` coins a few at older stages and carries them forward. Enough
 * for a dozen; for a thousand towns a country it runs out (some 14 heads, and
 * every name of one shape). This draws on everything a real toponymy is made
 * of, by how often each kind turns up on Earth's maps:
 *
 *   a settlement word and a quality    Newcastle, Blackpool, Neuchâtel
 *   a landscape word and a quality     Redhill, Blackwater, Montblanc
 *   a tree, beast or stuff and a place Oakham, Wolfsburg, Salzburg
 *   a landscape word and a settlement  Hilltown, Lakeport, Bridgwater
 *   a founder's name and a settlement  Edinburgh, Petersburg, Rasulabad
 *   a title or the holy and a place    Kingston, Königsberg, San Sebastián
 *   a river's name and its mouth       Plymouth, Exmouth, Yarmouth
 *   a bigger town's name, again        Newcastle-under-Lyme, Nizhny Novgorod
 *   one word alone                     Bath, Wells, Mainz (< Mogontiacum)
 *
 * and coins each at a DEPTH: a big old city's name was coined by an ancestor
 * of the language and has been worn by every sound change since (London,
 * York, Paris), a village founded last century means what it says. The
 * bigger the place (the earlier in the list), the older its name tends to be.
 *
 * Everything comes from the language's own words; no name is borrowed from
 * Earth, and every name says what it meant and when it was coined.
 */

import { wordToIpa } from '../features.js';
import { repairHiatus, repairClusters, syllabify } from '../phonology/phonotactics.js';
import { coiningState } from './names.js';
import { carryForward, lineageOf } from './toponyms.js';

const SETTLE = ['village', 'town', 'city', 'house', 'home', 'market', 'temple', 'church', 'shrine', 'castle', 'fortress', 'tower', 'wall',
    'gate', 'bridge', 'mill', 'well', 'port', 'harbour', 'camp', 'palace', 'field', 'meadow', 'road'];
const LAND = ['hill', 'mountain', 'valley', 'lake', 'island', 'shore', 'coast', 'bay', 'spring (water)', 'grove', 'forest', 'marsh', 'swamp',
    'plain', 'cliff', 'cave', 'rock', 'stone', 'river', 'stream', 'sea', 'sand'];
const QUALITY = ['new', 'old', 'big', 'small', 'high', 'low', 'white', 'black', 'red', 'green', 'holy', 'north', 'south', 'east', 'west',
    'upper', 'lower', 'long', 'deep', 'dry', 'cold', 'warm', 'bright', 'good', 'yellow', 'blue', 'grey', 'wide', 'far', 'middle'];
const NATURE = ['oak', 'pine', 'willow', 'birch', 'ash (tree)', 'apple', 'wolf', 'bear', 'eagle', 'horse', 'fish', 'salt', 'gold', 'iron',
    'deer', 'fox', 'crow', 'swan', 'goose', 'sheep', 'goat', 'cow', 'bull', 'wheat', 'barley', 'wine', 'honey', 'reed', 'flower', 'rose',
    'bee', 'hawk', 'boar', 'olive', 'cedar', 'copper', 'silver', 'amber', 'grape', 'rice', 'tea', 'cotton', 'flax', 'clay'];
const TITLE = ['king', 'queen', 'lord', 'saint', 'god', 'prince', 'priest'];
const RIVER_END = ['mouth', 'bridge', 'head', 'end', 'well', 'port'];
const RENEW = ['new', 'old', 'upper', 'lower', 'north', 'south', 'east', 'west', 'small', 'big'];

/** The kinds, by how often each turns up on a map. */
export const PLACE_PATTERNS = [
    { id: 'quality+settlement', weight: 24 },
    { id: 'quality+landscape', weight: 18 },
    { id: 'nature+place', weight: 13 },
    { id: 'landscape+settlement', weight: 12 },
    { id: 'founder+settlement', weight: 10 },
    { id: 'title+place', weight: 5 },
    { id: 'river+end', weight: 5 },
    { id: 'again', weight: 5 },
    { id: 'alone', weight: 8 },
];

/** A language's words for the name elements, one entry a meaning, the commoner where a meaning has two. */
function elementsOf(state) {
    const by = new Map();
    for (const e of state.entries) {
        if (e.retired || e.paradigm || e.restricted || !e.form?.length) continue;
        if (!['n', 'adj', 'num'].includes(e.pos)) continue;
        const had = by.get(e.gloss);
        if (!had || (e.rank ?? 999) < (had.rank ?? 999)) by.set(e.gloss, e);
    }
    const pool = (gs) => gs.map((g) => by.get(g)).filter(Boolean);
    return { settle: pool(SETTLE), land: pool(LAND), quality: pool(QUALITY), nature: pool(NATURE), title: pool(TITLE),
        riverEnd: pool(RIVER_END), renew: pool(RENEW), river: by.get('river') || by.get('stream') || by.get('water') };
}

const capital = (s) => s.replace(/\p{L}/u, (c) => c.toUpperCase());
// a meaning as a map's reader would say it: "spring (water)" is a spring
const plain = (gloss) => String(gloss).replace(/\s*\([^)]*\)/g, '');

/**
 * One name's elements at a stage: a form and what it meant. Long words are
 * clipped to two syllables, as names clip them (Wolverhampton is Wulfrun's
 * heah tun); a name keeps to the language's own order of quality and noun.
 */
function coinOne(state, els, rng, pattern, { founder = null, bigger = null } = {}) {
    const pt = state.phonotactics;
    const clip = (form, n = 2) => { const syl = syllabify(form, pt); return syl.length <= n ? form : syl.slice(0, n).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]); };
    const join = (...forms) => repairClusters(repairHiatus(forms.flat(), pt), pt);
    const qualityFirst = state.syntax?.adjective !== 'NAdj';
    const ownerFirst = state.syntax?.genitive !== 'NGen';
    const pick = (list) => (list.length ? rng.pick(list) : null);
    const pair = (mod, head, modIsQuality = true) => {
        if (!mod || !head || mod.id === head.id) return null;
        const first = modIsQuality ? qualityFirst : ownerFirst;
        return { form: first ? join(clip(mod.form), clip(head.form)) : join(clip(head.form), clip(mod.form)), meaning: `${plain(mod.gloss)} ${plain(head.gloss)}`, parts: [mod.gloss, head.gloss] };
    };
    switch (pattern) {
        case 'quality+settlement': return pair(pick(els.quality), pick(els.settle));
        case 'quality+landscape': return pair(pick(els.quality), pick(els.land));
        case 'nature+place': return pair(pick(els.nature), pick(rng.bool(0.5) ? els.land : els.settle), false);
        case 'landscape+settlement': return pair(pick(els.land), pick(els.settle), false);
        case 'title+place': return pair(pick(els.title), pick(rng.bool(0.6) ? els.settle : els.land), false);
        case 'founder+settlement': {
            const head = pick(els.settle);
            if (!founder || !head) return null;
            const f = clip(founder.form, 2);
            return { form: ownerFirst ? join(f, clip(head.form, 1)) : join(clip(head.form, 1), f), meaning: `${founder.spelling}'s ${plain(head.gloss)}`, parts: [founder.spelling, head.gloss], founder: founder.spelling };
        }
        case 'river+end': {
            const q = pick(els.quality), end = pick(els.riverEnd);
            if (!els.river || !q || !end) return null;
            const riverForm = qualityFirst ? join(clip(q.form, 1), clip(els.river.form, 1)) : join(clip(els.river.form, 1), clip(q.form, 1));
            return { form: ownerFirst ? join(riverForm, clip(end.form, 1)) : join(clip(end.form, 1), riverForm), meaning: `${plain(end.gloss)} of the ${plain(q.gloss)} river`, parts: [q.gloss, 'river', end.gloss] };
        }
        case 'again': {
            const q = pick(els.renew);
            if (!bigger || !q) return null;
            // two words, as such names are written: the bigger town's name kept whole
            return { form: null, again: { quality: q, of: bigger }, meaning: `${plain(q.gloss)} ${bigger.name}`, parts: [q.gloss, bigger.name] };
        }
        case 'alone': {
            const e = pick(rng.bool(0.5) ? els.settle : els.land);
            return e ? { form: clip(e.form, 3), meaning: `the ${plain(e.gloss)}`, parts: [e.gloss] } : null;
        }
        default: return null;
    }
}

/**
 * `count` place names for a language, biggest place first.
 *
 *   project     the language's family project (scripts/world.js projectInWorld)
 *   langId      the language the places speak now
 *   rng         a seeded stream
 *   taken       spellings already used (lower case): canon names and other countries' made ones; added to
 *   foundersAt  (state) -> people's names of that stage to found towns with: [{ form, spelling }]
 *               (lexicon/people.js makePeople), so a town founded long ago bears a name of its own time
 *
 * Returns [{ rank, name, ipa, meaning, pattern, coinedIn, coinedDepth, coinedSpelling, worn }].
 */
export function makePlaceNames(project, langId, rng, { count = 500, taken = new Set(), foundersAt = null } = {}) {
    const chain = lineageOf(project, langId);
    const target = project.stateOf(langId);
    if (!chain.length || !target) return [];
    const last = chain.length - 1;
    const stages = new Map();
    const stageAt = (idx) => {
        if (!stages.has(idx)) {
            const st = idx === last ? target : coiningState(project, chain[idx].id, langId);
            stages.set(idx, st ? { state: st, els: elementsOf(st), founders: foundersAt ? foundersAt(st) : [] } : null);
        }
        return stages.get(idx);
    };
    const totalWeight = PLACE_PATTERNS.reduce((s, p) => s + p.weight, 0);
    const drawPattern = () => { let r = rng.float(0, totalWeight); for (const p of PLACE_PATTERNS) { if ((r -= p.weight) < 0) return p.id; } return 'alone'; };
    const spell = (form) => capital(target.romanisation.spell(form));
    const out = [];
    for (let tries = 0; out.length < count && tries < count * 20; tries++) {
        const rank = out.length + 1;
        // how old the name: the biggest places mostly ancient, the smallest mostly new (1 = the family's oldest stage)
        const f = rank / count;
        const age = Math.max(0, Math.min(1, 0.72 - 0.62 * f + rng.gaussian(0, 0.22)));
        const idx = chain.length > 1 ? Math.round((1 - age) * last) : last;
        const stage = stageAt(idx);
        if (!stage) continue;
        let pattern = drawPattern();
        if (pattern === 'again' && out.length < 5) pattern = 'quality+settlement';
        const founder = stage.founders.length ? rng.pick(stage.founders) : null;
        // a "new" or "upper" town is named after one of the bigger places already named
        const bigger = pattern === 'again' ? out[Math.floor(rng.float(0, Math.min(out.length, 40)))] : null;
        const coined = coinOne(stage.state, stage.els, rng, pattern, { founder, bigger });
        if (!coined) continue;
        let row;
        if (coined.again) {
            // the quality said now, beside the older town's name as it stands
            const q = spell(clipNow(target, coined.again.quality));
            const nameNow = qualityFirstNow(target) ? `${q} ${coined.again.of.name}` : `${coined.again.of.name} ${q}`;
            row = { name: nameNow, ipa: `${wordToIpa(coined.again.quality.form)} ${coined.again.of.ipa}`, coinedIn: target.node?.name ?? langId, coinedDepth: 0, coinedSpelling: nameNow, worn: false };
        } else {
            const ancestor = chain[idx];
            const carried = idx === last ? { form: coined.form, steps: [] } : carryForward(project, coined.form, ancestor.id, langId, {
                rootId: `place:${wordToIpa(coined.form)}`, phonotactics: stage.state.phonotactics, wear: true,
            });
            const form = carried.form;
            if (!form?.length || form.length < 2 || form.length > 12) continue;
            row = { name: spell(form), ipa: wordToIpa(form), coinedIn: ancestor.name ?? ancestor.id, coinedDepth: +(1 - idx / Math.max(1, last)).toFixed(2),
                coinedSpelling: capital(stage.state.romanisation.spell(coined.form)), worn: carried.steps.length >= 2 };
        }
        const key = row.name.toLowerCase();
        // (nor a letter written three times running, as "rr" beside an "r" spells it: Sarrrerra)
        if (taken.has(key) || row.name.length < 3 || row.name.length > 18 || /(\p{L})\1\1/u.test(row.name.toLowerCase())) continue;
        taken.add(key);
        out.push({ rank, ...row, meaning: coined.meaning, pattern, ...(coined.founder ? { founder: coined.founder } : {}) });
    }
    return out;
}

function qualityFirstNow(state) { return state.syntax?.adjective !== 'NAdj'; }
function clipNow(state, entry) {
    const syl = syllabify(entry.form, state.phonotactics);
    return syl.length <= 2 ? entry.form : syl.slice(0, 2).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]);
}
