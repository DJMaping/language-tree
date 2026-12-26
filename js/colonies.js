/**
 * The colonies on DJ's yearly maps (data/sim/steered/colonies.json, from
 * sim/src/colonies.rs: a state is a colony of M where M's bracket tag, e.g.
 * (Em), is written on it, overseas from M's home landmass) as the app shows
 * them: each colony that stayed its mother's language (independent after
 * ~1615, or still held in 1765) is a colonial variety of the language its
 * mother speaks in 1765 (js/engine/lexicon/colonial.js). Those that branched
 * off before are daughters on the chart once DJ adds them
 * (scripts/colony-branch-proposals.js); they are not varieties here.
 *
 * Shared by the language panel (js/lang-panel.js, in its worker too) and the
 * Living dialects view (js/views/dialects.js).
 */

import { colonialVariety, colonialForm } from './engine/lexicon/colonial.js';

const IN_WORKER = typeof document === 'undefined';
const URL_ = IN_WORKER ? new URL('../data/sim/steered/colonies.json', import.meta.url).href : 'data/sim/steered/colonies.json';
let DATA = null;
let loading = null;

/** colonies.json, loaded once (null where it is missing). */
export function loadColonies() {
    if (!loading) {
        loading = fetch(URL_, { cache: 'no-store' }).then((r) => (r.ok ? r.json() : null)).then((d) => { DATA = d; return d; }).catch(() => { loading = null; return null; });
    }
    return loading;
}
export const coloniesNow = () => DATA;

/** A piece's name without the map position the sim gives an unnamed one: "Pardans land at 758,353" is "Pardans land". */
const placeOf = (name) => name.replace(/ at \d+,\d+$/, '');

/**
 * The colonial varieties of a language: one per colony (a map group of one
 * mother), largest first. Each { name, mother, tag, from, independence (null:
 * still held in 1765), lastTagged, km2, pieces: [names], wiki }.
 */
export function varietiesOf(model, langId, data = DATA) {
    if (!data?.colonies) return [];
    const lang = model.byId.get(langId);
    if (!lang) return [];
    const byName = new Map(model.languages.map((l) => [l.name.toLowerCase(), l]));
    const stageNext = (id) => model.languages.find((x) => x.parentId === id && x.relation === 'stage');
    const livingEnd = (id) => { let l = model.byId.get(id); while (l && stageNext(l.id)) l = stageNext(l.id); return l; };
    // what each mother speaks in 1765, where any of her colonies says
    const spokenBy = new Map();
    for (const c of data.colonies) if (c.motherLanguage1765 && !spokenBy.has(c.mother)) spokenBy.set(c.mother, c.motherLanguage1765);
    const groups = new Map();
    for (const c of data.colonies) {
        if (c.branches) continue;
        const said = c.motherLanguage1765 ?? spokenBy.get(c.mother);
        const mother = (said && byName.get(said.toLowerCase())) || livingEnd(c.motherLanguage);
        if (mother?.id !== langId) continue;
        const key = `${c.mother}|${c.group}`;
        if (!groups.has(key)) groups.set(key, []);
        groups.get(key).push(c);
    }
    return [...groups.values()].map((cs) => {
        cs.sort((a, b) => b.km2 - a.km2);
        const head = cs[0];
        const held = cs.some((c) => c.independence == null);
        return {
            name: placeOf(head.group),
            mother: head.mother, tag: head.tag,
            from: Math.min(...cs.map((c) => c.from)),
            independence: held ? null : head.independence,
            lastTagged: Math.max(...cs.map((c) => c.lastTagged ?? c.from)),
            km2: Math.round(cs.reduce((a, c) => a + (c.km2 ?? 0), 0)),
            pieces: cs.map((c) => placeOf(c.colony)),
            wiki: cs.find((c) => c.wiki)?.wiki ?? null,
        };
    }).sort((a, b) => b.km2 - a.km2);
}

/** The seed of a colony's variety: the mother (and her roll) and the colony. */
export const varietySeed = (model, langId, colony) => {
    const l = model.byId.get(langId);
    return `${l?.uid ?? langId}|${l?.reroll ?? 0}|colonial|${colony.name}`;
};

/** A colony's variety of the mother's state, and a function giving any word of hers as the colony says it. */
export function varietyFor(model, langId, colony, state) {
    const v = colonialVariety(state, colony, varietySeed(model, langId, colony));
    return { ...v, formOf: (e) => colonialForm(e, state.histories.get(e.id), v, state) };
}

export const yearsOf = (c) => `${c.from}–${c.independence ?? '1765, still held'}`;
