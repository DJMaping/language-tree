/**
 * What every script adds to a family's engine project beyond the chart itself:
 * its evidence corpus (data/evidence.json, from DJ's canon city names) and its
 * pin file (data/lang/<family>.lang.json), so the scripts derive exactly what
 * the app derives. js/lang-project.js does the same in the browser.
 *
 *   createProject({ tree, names, config, borrowings, ...familyInputs(familyKey) })
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createProject, stateAtYear } from '../js/engine/project.js';
import { parseWord } from '../js/engine/features.js';
import { buildRomanisation } from '../js/engine/phonology/romanise.js';
import { engineFingerprint, familyFingerprints } from './fingerprint.js';
import { readFamilyCache, mergeFamilyCache } from './cs-cache.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const readJson = (rel, fallback) => {
    try { return JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8')); } catch { return fallback; }
};

const EVIDENCE = readJson('data/evidence.json', { families: {} }).families || {};
const PINNED = new Set(readJson('data/lang/index.json', { pinned: [] }).pinned || []);
const sidecars = new Map();

function sidecarOf(familyKey) {
    if (PINNED.has(familyKey) && !sidecars.has(familyKey)) {
        sidecars.set(familyKey, readJson(`data/lang/${familyKey}.lang.json`, {}));
    }
    return sidecars.get(familyKey) || {};
}

/**
 * The WORLD: any language in any family, as it stood in a given year. Used as
 * `resolveExternal` so contact between families delivers words. Each family's
 * project is built once, on first use.
 *
 * ONE STEP of contact only, exactly as the app has it (js/lang-project.js): a
 * family's own project asks its donors of the world, and a donor from another
 * family is derived with its own family's history but without ITS foreign
 * contact. Following every chain (Seljan's donor Estijan has donors of its
 * own, and theirs) took 36 seconds to open one language in the app. The cost
 * is small and named: a borrowed word arrives without the foreign layer its
 * donor itself had picked up.
 *
 * So two kinds of project are kept: the full one, a family as the app
 * derives it (`stateInWorld`, and every script's own project through
 * `familyInputs`), and the donor one, the same family without its foreign
 * contact. From 29 Oct to 31 Oct 2026 the scripts asked their donors of full
 * projects, so every build (the views, the scripts, the gazetteer) derived
 * languages a little unlike the app's: Ukhdari's woman was illus in the
 * builds and hillus in the app.
 */
let world = null;
const inFlight = new Set();
export function worldOf() {
    if (!world) {
        // ANDAH_CHART: another chart in place of data/languages.json (scripts/check-generated-quiet.js derives a temporary copy)
        const doc = process.env.ANDAH_CHART ? JSON.parse(fs.readFileSync(process.env.ANDAH_CHART, 'utf8')) : readJson('data/languages.json', { languages: [] });
        const configs = readJson('data/lang-config.json', {});
        const byId = new Map(doc.languages.map((l) => [l.id, l]));
        const rootOf = (l) => { let c = l; while (c.parentId && byId.has(c.parentId)) c = byId.get(c.parentId); return c; };
        world = { doc, configs, byId, rootOf, full: new Map(), donors: new Map() };
    }
    return world;
}

/** A language's family: its root and its config key (a renamed root keeps its old id as `uid`). */
function familyOfLang(langId) {
    const w = worldOf();
    const node = w.byId.get(langId);
    if (!node) return null;
    const rootNode = w.rootOf(node);
    const key = w.configs[rootNode.id] ? rootNode.id : w.configs[rootNode.uid] ? rootNode.uid : null;
    return key ? { key, rootNode } : null;
}

/** A family's project: full (its donors asked of the world) or as a donor (no foreign contact). */
/**
 * Each family's generated sound changes, kept between runs in
 * data/cache/changesets/<family>.json (stamped with the engine's fingerprint, so
 * a change to the engine discards them): generating them is half of deriving a
 * language, and a project reuses one only for the very edge and parent it was
 * made for (js/engine/project.js, cachedEdges); with them its contact, while
 * the family's fingerprint holds (scripts/cs-cache.js). What a run makes
 * afresh is added when it ends.
 */
let ENGINE = null, FINGERPRINTS = null;
const madeProjects = [];
// ANDAH_NO_CACHE=1: every edge and contact worked out afresh, and nothing stored
const NO_CACHE = !!process.env.ANDAH_NO_CACHE;
function storedFor(key) {
    if (NO_CACHE) return { edges: {}, events: {} };
    ENGINE ??= engineFingerprint();
    FINGERPRINTS ??= familyFingerprints(worldOf().doc, worldOf().configs);
    return readFamilyCache(key, ENGINE, FINGERPRINTS[key]);
}
process.on('exit', () => {
    if (NO_CACHE) return;
    for (const { key, project, full } of madeProjects) {
        const edges = project.generatedEdges(), events = full ? project.generatedEvents() : {};
        if (!Object.keys(edges).length && !Object.keys(events).length) continue;
        try { mergeFamilyCache(key, ENGINE, FINGERPRINTS[key], { edges, events }); } catch { /* a cache: losing it costs only time */ }
    }
});

function projectOfFamily({ key, rootNode }, full) {
    const w = worldOf();
    const cache = full ? w.full : w.donors;
    if (!cache.has(key)) {
        const tree = w.doc.languages.filter((l) => w.rootOf(l).id === rootNode.id);
        cache.set(key, createProject({
            tree, names: tree.map((l) => l.name),
            config: { ...w.configs[key], rootId: rootNode.id, presentYear: w.doc.config.presentYear },
            borrowings: w.doc.borrowings || [],
            evidenceNames: EVIDENCE[key]?.cities || [], sidecar: sidecarOf(key),
            // as the app derives a donor (js/lang-project.js): Lastnu and the contact weights too
            lastnu: LASTNU, contact: CONTACT, contactTypology: CONTACT_TYPOLOGY, domestication: DOMESTICATION, environment: ENVIRONMENT, faiths: FAITHS, dialects: DIALECTS,
            resolveExternal: full ? donorsFor(rootNode.id) : null,
            // contact only for a full project: a donor's (shallow) project is derived without its own foreign contact
            ...(() => { const c = storedFor(key); return { cachedEdges: c.edges, cachedEvents: full ? c.events : null }; })(),
        }));
        madeProjects.push({ key, project: cache.get(key), full });
    }
    return cache.get(key);
}

/**
 * How a family asks for a donor: any language of another family, as it
 * stood in the year, derived without its own foreign contact. A language of
 * the family itself is the engine's own business (null), as in the app.
 */
function donorsFor(rootId) {
    return (langId, year) => {
        const fam = familyOfLang(langId);
        if (!fam || fam.rootNode.id === rootId) return null;
        const flight = `${langId}@${year}`;
        if (inFlight.has(flight)) return null;
        inFlight.add(flight);
        try {
            return stateAtYear(projectOfFamily(fam, false), langId, year);
        } finally {
            inFlight.delete(flight);
        }
    };
}

/** Lastnu's words (scripts/build-lastnu.js), lent to every family. */
const LASTNU = readJson('data/lastnu.json', null);
/** How long and how widely each contact lasted, from the maps (scripts/contact-strength.js). */
const CONTACT = readJson('data/history/contact.json', null);
/** What each language's grammar was like at the last build (scripts/build-views.js), for its contacts. */
const CONTACT_TYPOLOGY = readJson('data/history/contact-typology.json', null)?.languages || null;
/** Andah's tamed animals and crops, their hearths and spread (scripts/build-domestication.js). */
const DOMESTICATION = readJson('data/canon/domestication.json', null);
/** Where each language lives: cold, dry, tropical, by the sea (scripts/build-environment.js). */
const ENVIRONMENT = (() => {
    const env = readJson('data/canon/environment.json', null);
    // high ground per language (sim/ export), as js/lang-project.js adds it
    const ground = readJson('data/history/ground.json', null);
    const positions = readJson('data/history/positions.json', null);
    return env ? { ...env, ...(ground ? { ground: ground.languages || {} } : {}), ...(positions ? { positions: positions.languages || {} } : {}) } : env;
})();
/** Each language's faith and when it took it up (scripts/build-script-history.js). */
const FAITHS = readJson('data/history/script-history.json', null)?.faiths || null;
// the old dialects and their standards (scripts/build-dialects.js): the dead ones leave words in the standard (lexicon/relics.js)
const DIALECTS = readJson('data/history/dialects.json', null);

export function familyInputs(familyKey) {
    const w = worldOf();
    const rootNode = w.byId.get(familyKey) || w.doc.languages.find((l) => l.uid === familyKey);
    return {
        evidenceNames: EVIDENCE[familyKey]?.cities || [],
        sidecar: sidecarOf(familyKey),
        resolveExternal: donorsFor(rootNode ? w.rootOf(rootNode).id : familyKey),
        lastnu: LASTNU,
        contact: CONTACT,
        contactTypology: CONTACT_TYPOLOGY,
        domestication: DOMESTICATION,
        environment: ENVIRONMENT,
        faiths: FAITHS,
        dialects: DIALECTS,
    };
}

/**
 * Lastnu as the app reads it (js/lang-project.js lastnuState): built once by
 * scripts/build-lastnu.js and shown as it was built, the same in every year.
 */
let lastnuCache = null;
function lastnuState() {
    const L = LASTNU?.language;
    if (!L) return null;
    if (lastnuCache) return lastnuCache;
    const parse = (ipa) => { try { return parseWord(ipa); } catch { return []; } };
    const inventory = { consonants: L.consonants.flatMap(parse), vowels: L.vowels.flatMap(parse) };
    const romanisation = buildRomanisation(inventory);
    const entries = L.entries.map((e) => ({ ...e, form: parse(e.ipa), retired: false, paradigm: false, wider: false, irregular: false, derivedFrom: null }));
    const byId = new Map(entries.map((e) => [e.id, e]));
    const classes = Object.fromEntries(Object.entries(L.paradigm.classes).map(([k, c]) => [k, {
        ...c, exemplarGloss: byId.get(c.exemplarId)?.gloss ?? '', exemplarForm: byId.get(c.exemplarId)?.ipa ?? '',
        cells: Object.fromEntries(Object.entries(c.cells).map(([cell, ipa]) => [cell, { form: parse(ipa), ipa }])),
    }]));
    lastnuCache = {
        langId: 'lastnu', isProto: false, parentId: null, node: null, inventory, phonotactics: L.phonotactics, romanisation, phonemicRomanisation: romanisation,
        spellings: null, orthographyFrozen: false, entries, histories: new Map(), paradigm: { categories: L.paradigm.categories, classes }, syntax: L.syntax,
        changeSet: null, stats: null, constructed: true,
    };
    return lastnuCache;
}

/** A language's family project (its whole tree, for walking a word down a line: js/engine/lexicon/placenames.js). */
export function projectInWorld(langId) {
    const fam = familyOfLang(langId);
    return fam ? projectOfFamily(fam, true) : null;
}

/** Any language as it stood in a year, from whatever family, as the app derives it (for scripts); Lastnu as it was built. */
export function stateInWorld(langId, year) {
    if (langId === 'lastnu') return lastnuState();
    const fam = familyOfLang(langId);
    return fam ? stateAtYear(projectOfFamily(fam, true), langId, year) : null;
}
