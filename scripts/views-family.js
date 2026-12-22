/**
 * One family's share of data/views.json (scripts/build-views.js): every language's features and 207 basic words with
 * cognate ids, the family's measured distances and UPGMA tree, and the kinds of sound each language has (for
 * contact-typology). Shared by build-views.js and build-families.js (which works the families out in parallel and
 * keeps this per family, so the views build reads it instead of deriving again). Moved here unchanged.
 */
import { SWADESH_207 } from '../js/engine/lexicon/swadesh.js';
import { inventoryCounts, seriesOf, vowelCount, soundTypology } from './measures.js';
import { hasSuppletion } from '../js/engine/morphology/irregular.js';
import { articleValues } from '../js/engine/morphology/articles.js';
import { colexValues } from '../js/engine/lexicon/colexify.js';
import { moodValues } from '../js/engine/morphology/moods.js';
import { evidentialValues } from '../js/engine/morphology/evidentials.js';
import { morphologyValue, verbSynthesis, morphologyChapters } from '../js/engine/morphology/type-measure.js';

export const GLOSSES = SWADESH_207.map(([g]) => g);

/** Normalised edit distance between two IPA strings, by phoneme. */
function lev(a, b) {
    const A = [...a], B = [...b];
    const d = Array.from({ length: A.length + 1 }, (_, i) => [i, ...Array(B.length).fill(0)]);
    for (let j = 1; j <= B.length; j++) d[0][j] = j;
    for (let i = 1; i <= A.length; i++) for (let j = 1; j <= B.length; j++) {
        d[i][j] = Math.min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + (A[i - 1] === B[j - 1] ? 0 : 1));
    }
    return d[A.length][B.length] / Math.max(1, A.length, B.length);
}

/** UPGMA: the simplest tree a distance matrix implies, which is the point of drawing it. */
function upgma(ids, dist) {
    let clusters = ids.map((id, i) => ({ id, members: [i], height: 0 }));
    const D = (a, b) => {
        let s = 0;
        for (const i of a.members) for (const j of b.members) s += dist[i][j];
        return s / (a.members.length * b.members.length);
    };
    while (clusters.length > 1) {
        let best = null;
        for (let i = 0; i < clusters.length; i++) for (let j = i + 1; j < clusters.length; j++) {
            const v = D(clusters[i], clusters[j]);
            if (!best || v < best.v) best = { i, j, v };
        }
        const a = clusters[best.i], b = clusters[best.j];
        const merged = { children: [a, b], members: [...a.members, ...b.members], height: +(best.v / 2).toFixed(4) };
        clusters = clusters.filter((_, k) => k !== best.i && k !== best.j);
        clusters.push(merged);
    }
    const strip = (c) => (c.children ? { height: c.height, children: c.children.map(strip) } : { id: c.id });
    return strip(clusters[0]);
}

function soundFlags(inv) {
    const C = inv.consonants, V = inv.vowels;
    const has = (test, n = 1) => C.filter(test).length >= n;
    const out = [];
    if (has((c) => c.f.place === 'retroflex')) out.push('retroflex');
    if (has((c) => c.f.place === 'uvular')) out.push('uvular');
    if (has((c) => c.f.place === 'pharyngeal')) out.push('pharyngeal');
    if (has((c) => c.f.glottalised && !c.f.voice)) out.push('ejective');
    if (has((c) => c.f.glottalised && c.f.voice)) out.push('implosive');
    if (has((c) => c.f.place === 'labiovelar' && c.f.manner === 'stop')) out.push('labialVelar');
    if (has((c) => c.f.lateral && c.f.manner !== 'approximant')) out.push('lateralFricative');
    if (has((c) => c.f.aspirated, 2)) out.push('aspirated');
    if (has((c) => c.f.palatalised, 3)) out.push('palatalised');
    if (V.some((v) => v.f.nasal)) out.push('nasalVowels');
    if (V.some((v) => v.f.round && v.f.back === 1)) out.push('frontRounded');
    return out;
}

/** One language's views, from its state: `{ view, sounds }`. */
export function viewsOfLanguage(fam, st) {
    const live = st.entries.filter((e) => !e.retired && !e.paradigm);
    const byGloss = new Map();
    // a meaning's core word before a loan for it that sits beside it (contact.js)
    for (const e of live) if (!byGloss.has(e.gloss) || (e.core && !byGloss.get(e.gloss).core)) byGloss.set(e.gloss, e);
    const words = GLOSSES.map((g) => byGloss.get(g)?.ipa ?? null);
    const ids = GLOSSES.map((g) => {
        const e = byGloss.get(g);
        if (!e) return null;
        return e.loan ? `loan:${e.loan.from}` : e.compoundOf ? 'compound' : e.id;
    });
    const core = live.filter((e) => e.core);
    const inv = inventoryCounts(st.inventory, st.entries);
    const series = seriesOf(st.inventory);
    const sounds = soundFlags(st.inventory);
    const view = {
        family: fam,
        features: {
            consonants: inv.consonants,
            vowels: inv.qualities,
            toneLevels: inv.toneLevels,
            aspirates: series.aspirates,
            frontRounded: series.frontRounded,
            order: st.syntax?.order ?? null,
            freedom: st.syntax?.freedom ?? null,
            dominant: st.syntax?.dominant !== false,
            cases: st.paradigm?.categories?.cases?.length ?? 0,
            genders: st.paradigm?.categories?.genders?.length ?? 0,
            classifiers: st.paradigm?.categories?.classifiers?.use ?? 'none',
            clusivity: !!st.paradigm?.categories?.pronouns?.clusivity,
            polite: !!st.paradigm?.categories?.pronouns?.polite,
            suppletion: hasSuppletion(st.entries, 'tense'),
            definiteArticle: articleValues(st.paradigm?.categories).definite,
            indefiniteArticle: articleValues(st.paradigm?.categories).indefinite,
            ...moodValues(st),
            ...evidentialValues(st),
            // the type the language now is, read as WALS reads it (morphology/type-measure.js)
            morphologyMeasured: morphologyValue(st),
            // WALS 26A, 66A, 67A, 69A, 101A, 102A off the paradigms
            ...morphologyChapters(st),
            verbSynthesis: verbSynthesis(st),
            numeral: st.syntax?.numeral ?? null,
            demonstrative: st.syntax?.demonstrative ?? null,
            // one word for two meanings (WALS 129A, 130A, 134A, 135A)
            ...colexValues(st.entries),
            // the order chapters (WALS 85A-92A, 112A, 116A)
            adposition: st.syntax?.adposition ?? null,
            genitive: st.syntax?.genitive ?? null,
            adjectiveOrder: st.syntax?.adjective ?? null,
            relativeClause: st.syntax?.relative ?? null,
            negation: st.syntax?.negation ?? null,
            polar: st.syntax?.polar ?? null,
            syllables: +(core.reduce((n, e) => n + vowelCount(e), 0) / Math.max(1, core.length)).toFixed(2),
            // WALS's other sound chapters (4A-19A), measured as WALS defines them (measures.js)
            ...soundTypology(st.inventory, st.entries, st.phonotactics),
            lexicon: live.length,
        },
        // the sounds themselves, for sound maps (consonants, then vowels)
        phonemes: [...st.inventory.consonants, ...st.inventory.vowels].map((ph) => ph.ipa),
        words,
        ids,
    };
    return { view, sounds };
}

/**
 * A family's views: `{ languages, family, soundsOf }`, from its project (`project.stateOf` for each box of `tree`).
 */
export function viewsOfFamily({ fam, cfg, tree, project }) {
    const languages = {};
    const soundsOf = {};
    const character = project.foundingOf(fam)?.character;
    for (const l of tree) {
        let st;
        try { st = project.stateOf(l.id); } catch { continue; }
        if (!st) continue;
        const { view, sounds } = viewsOfLanguage(fam, st);
        soundsOf[l.id] = sounds;
        languages[l.id] = view;
    }
    return { languages, family: familyOf({ cfg, tree, languages, character }), soundsOf };
}

/** What the views show of the family as a whole, from its languages' views and its proto's character. */
export function familyOf({ cfg, tree, languages, character }) {
    // Measured relatedness among the living leaves.
    const leaves = tree.filter((l) => l.died == null && !l.diverged && !tree.some((x) => x.parentId === l.id) && languages[l.id]);
    let distances = null, computed = null;
    if (leaves.length >= 3) {
        const lexical = leaves.map(() => Array(leaves.length).fill(0));
        const sound = leaves.map(() => Array(leaves.length).fill(0));
        const dist = leaves.map(() => Array(leaves.length).fill(0));
        for (let i = 0; i < leaves.length; i++) for (let j = i + 1; j < leaves.length; j++) {
            const A = languages[leaves[i].id], B = languages[leaves[j].id];
            let both = 0, cognate = 0, phon = 0;
            for (let k = 0; k < GLOSSES.length; k++) {
                if (!A.ids[k] || !B.ids[k]) continue;
                both += 1;
                if (A.ids[k] === B.ids[k] && !A.ids[k].startsWith('compound')) { cognate += 1; phon += lev(A.words[k], B.words[k]); }
            }
            const lx = both ? 1 - cognate / both : 1;
            const ph = cognate ? phon / cognate : 1;
            lexical[i][j] = lexical[j][i] = +lx.toFixed(3);
            sound[i][j] = sound[j][i] = +ph.toFixed(3);
            dist[i][j] = dist[j][i] = +(0.5 * lx + 0.5 * ph).toFixed(3);
        }
        distances = { ids: leaves.map((l) => l.id), lexical, sound, combined: dist };
        computed = upgma(leaves.map((l) => l.id), dist);
    }
    return {
        name: cfg.name,
        character: character ? {
            morphology: character.morphology, order: character.syntax?.order, vowelCount: character.vowelCount,
            laryngeal: character.laryngeal, suffixShare: character.suffixShare, reasons: character.reasons,
        } : null,
        distances,
        computedTree: computed,
    };
}
