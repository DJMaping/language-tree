/**
 * One family's share of the gazetteer (scripts/build-gazetteer.js): each living language's reader, letter and sound
 * models and its words for the English parts of names, as data/cache/builds/gazetteer/<family>.json keeps them.
 * Shared by build-gazetteer.js and build-families.js (which works the families out in parallel and writes that
 * cache, so the gazetteer reads it instead of deriving again). Moved here unchanged.
 */
import { spellEntry } from '../js/engine/phonology/romanise.js';
import { readerJson, trigramModel, soundModel, modelToJson, ENGLISH } from '../js/engine/text/places.js';

export const NAME_GLOSSES = [...new Set(Object.values(ENGLISH).flat())];

/** The languages the gazetteer reads names in: living, not a stage's parent, not generated. */
export function livingFor(doc) {
    const isStageParent = new Set(doc.languages.filter((l) => l.relation === 'stage').map((l) => l.parentId));
    return (l) => l.died == null && !l.diverged && !isStageParent.has(l.id) && !l.generated;
}

/** One living language's gazetteer entry, from its state. */
export function gazetteerOfLanguage({ fam, l, st, familyName }) {
    const live = st.entries.filter((e) => !e.retired && !e.paradigm);
    // only plain copies are kept: an entry holds its derivation, and keeping one keeps the whole family's
    const words = {};
    for (const g of NAME_GLOSSES) {
        const e = live.find((x) => x.gloss === g && x.core) || live.find((x) => x.gloss === g);
        if (e) words[g] = e.form.map((ph) => ph.ipa).join('');
    }
    const json = JSON.parse(JSON.stringify(readerJson(st)));
    return { id: l.id, name: l.name, family: familyName ?? fam, json, words,
        model: modelToJson(trigramModel(live.map((e) => spellEntry(st, e)))), sounds: modelToJson(soundModel(live.map((e) => e.form || []))) };
}

/** A family's gazetteer entries (the cache file's `languages`), from its project. */
export function gazetteerOfFamily({ fam, tree, project, doc }) {
    const familyName = (doc.families || []).findLast((f) => f.rootId === fam)?.name;
    const forCache = [];
    for (const l of tree.filter(livingFor(doc))) {
        let st;
        try { st = project.stateOf(l.id); } catch { continue; }
        if (st) forCache.push(gazetteerOfLanguage({ fam, l, st, familyName }));
    }
    return forCache;
}
