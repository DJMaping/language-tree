/**
 * A sign language from its lineage (DJ, 19 Dec 2026): lexicon, fingerspelling,
 * grammar and a measure of how far it has worn.
 *
 * `buildSignLanguages(input)` takes the lineage spec (languages.js), the
 * spoken-language words for mouthings (only mouthings and initialised signs
 * ever read speech), each national script in outline, and returns every
 * language's signs as they stood in `year`, each with its notation, plain
 * description, motivation, measured iconicity, age, cognate id and history.
 *
 * Everything is a pure function of the input and one seed; a language's
 * streams are derived from its own id (rng.js derive), so editing one
 * language's dials never moves another's signs.
 */

import { derive } from '../rng.js';
import { CONCEPTS, CONCEPT_KEYS } from './concepts.js';
import { HANDSHAPES, UNMARKED, battisonFaults, describe, ham, stokoe, formDifference, formSimilarity, nearestIn, handDistance } from './params.js';
import { foundLexicon, coinSign, iconicity, inherit } from './lexicon.js';
import { DEFAULT_DIALS, evolveLexicon, borrowSigns, initialiseSigns, GENERATION } from './change.js';
import { buildFingerspelling, letterHand } from './fingerspell.js';
import { freshGrammar, inheritGrammar, exampleClauses, classifierTable } from './grammar.js';

export const SIGN_SOURCES = [
    'Stokoe, W. C. (1960). Sign Language Structure: An Outline of the Visual Communication Systems of the American Deaf. Studies in Linguistics, Occasional Papers 8.',
    'Stokoe, W. C., Casterline, D. C. and Croneberg, C. G. (1965). A Dictionary of American Sign Language on Linguistic Principles. Gallaudet College Press.',
    'Battison, R. (1978). Lexical Borrowing in American Sign Language. Linstok Press. (the symmetry and dominance conditions; the unmarked handshapes)',
    'Brentari, D. (1998). A Prosodic Model of Sign Language Phonology. MIT Press.',
    'Liddell, S. K. and Johnson, R. E. (1989). American Sign Language: the phonological base. Sign Language Studies 64.',
    'Frishberg, N. (1975). Arbitrariness and iconicity: historical change in American Sign Language. Language 51(3), 696-719.',
    'Klima, E. S. and Bellugi, U. (1979). The Signs of Language. Harvard University Press.',
    'Woodward, J. (1978). Historical bases of American Sign Language. In P. Siple (ed.), Understanding Language through Sign Language Research. Academic Press. (about three in five signs shared with French Sign Language)',
    'Groce, N. E. (1985). Everyone Here Spoke Sign Language: Hereditary Deafness on Martha\u2019s Vineyard. Harvard University Press.',
    'Sandler, W., Meir, I., Padden, C. and Aronoff, M. (2005). The emergence of grammar: systematic structure in a new language. PNAS 102(7), 2661-2665. (Al-Sayyid Bedouin Sign Language)',
    'Sandler, W. (2011). The emergence of phonology and phonetics in a new sign language. In The Handbook of Phonological Theory (2nd ed.).',
    'Marsaja, I. G. (2008). Desa Kolok: A Deaf Village and its Sign Language in Bali, Indonesia. Ishara Press. (Kata Kolok)',
    'Supalla, T. (1986). The classifier system in American Sign Language. In C. Craig (ed.), Noun Classes and Categorization. Benjamins.',
    'Emmorey, K. (ed.) (2003). Perspectives on Classifier Constructions in Sign Languages. Erlbaum.',
    'Padden, C. (1988). Interaction of Morphology and Syntax in American Sign Language. Garland.',
    'Liddell, S. K. (1980). American Sign Language Syntax. Mouton. (topic and comment; non-manual markers)',
    'Baker-Shenk, C. (1983). A Microanalytic Approach to the Nonmanual Behaviors of American Sign Language. PhD thesis, Berkeley.',
    'Taub, S. F. (2001). Language from the Body: Iconicity and Metaphor in American Sign Language. Cambridge University Press.',
    'Hanke, T. (2004). HamNoSys: representing sign language data in language resources and language processing contexts. LREC workshop on representation and processing of sign languages.',
    'Mesch, J. (2010) and others on International Sign: McKee, R. and Napier, J. (2002), Interpreting into International Sign Pidgin. Sign Language and Linguistics 5(1).',
];

/** Strip tones and length from an IPA word to what a signer's lips can show. */
const mouthShape = (ipa, old) => {
    const s = String(ipa || '').replace(/[\u02e5-\u02e9\u02d0\u02d1\u0361\u035c]/g, '').replace(/[\u02c8\u02cc.\u02bc\u02b7]/g, '');
    const segs = [...s];
    return (old ? segs.slice(0, 3) : segs.slice(0, 7)).join('');
};

/**
 * input: { spec (languages.js SPEC), nations (NATIONS), seed, year, spoken: { spokenId: { conceptKey: ipa } },
 *          scripts: { spokenId: scriptSummary }, freq: { spokenId: { letterKey: n } }, glossOf: { conceptKey: gloss },
 *          facts: { langId: { capital, population, ... } } }
 */
export function buildSignLanguages(input) {
    const { spec, nations, seed, year, spoken = {}, scripts = {}, freq = {}, facts = {} } = input;
    const concepts = CONCEPT_KEYS;
    const freqOf = (k) => CONCEPTS.find((c) => c.key === k).freq;
    const byId = new Map(nations.map((n) => [n.id, n]));
    const specOf = (id) => spec[id];

    // finger-spelling of every language with a script, before any lexicon, since initialised signs need it
    const fingerspelling = {};
    for (const n of nations) {
        const sp = specOf(n.id);
        if (n.kind === 'village' || !scripts[n.spoken]) continue;
        fingerspelling[n.id] = buildFingerspelling({ lang: n.id, seed, script: scripts[n.spoken], handed: sp.handed, freq: freq[n.spoken] || {} });
    }
    // the sign for a concept is initialised from the first letter of the local word: which letter, in the script's own keys
    const firstLetterKey = (nId, k) => {
        const n = byId.get(nId); const w = spoken[n.spoken]?.[k]; const fs = fingerspelling[nId];
        if (!w || !fs) return null;
        const stripped = String(w).replace(/[\u02e5-\u02e9\u02d0\u02d1\u02c8\u02cc.]/g, '');
        const keys = fs.letters.map((l) => l.key).sort((a, b) => b.length - a.length);
        return keys.find((key) => stripped.startsWith(key)) ?? null;
    };

    const raw = new Map();   // id@year -> lexicon before initialisation and contact
    const dialsOf = (id) => ({ ...DEFAULT_DIALS, ...(specOf(id).dials || {}) });
    const inventoryOf = (id) => specOf(id).village?.inventory ?? null;
    const ctxOf = (id) => ({ lang: id, seed, dials: dialsOf(id), freqOf, inventory: inventoryOf(id) });

    function rawLexicon(id, y) {
        const key = `${id}@${y}`;
        if (raw.has(key)) return raw.get(key);
        const o = specOf(id).origin;
        let lex, from;
        if (o.type === 'founded') {
            lex = foundLexicon(concepts, seed, { lang: id, year: o.year, inventory: inventoryOf(id) }); from = o.year;
        } else if (o.type === 'descends') {
            const parent = rawLexicon(o.from, o.year);
            lex = {}; from = o.year;
            for (const k of concepts) {
                const r = derive(seed, 'sign', id, 'split', k);
                lex[k] = r.bool(o.local) ? coinSign(k, derive(seed, 'sign', id, 'split-coin', k), { year: o.year, lang: id, avoid: parent[k].motive.idx }) : inherit(parent[k], { lang: id, year: o.year, via: o.from });
            }
        } else {
            const parts = o.from.map((s) => ({ ...s, lex: rawLexicon(s.id, o.year) }));
            lex = {}; from = o.year;
            for (const k of concepts) {
                const r = derive(seed, 'sign', id, 'merge', k);
                if (r.bool(o.local)) { lex[k] = coinSign(k, derive(seed, 'sign', id, 'merge-coin', k), { year: o.year, lang: id }); continue; }
                // a koine takes the sign more transparent of those on offer; a contact language mixes by weight
                const pick = r.pickWeighted(parts, (p) => p.weight * (o.koine ? Math.pow(0.15 + iconicity(p.lex[k]), 3) : 1));
                const s = inherit(pick.lex[k], { lang: id, year: o.year, via: pick.id });
                s.from = pick.id;
                lex[k] = s;
            }
        }
        const out = y > from ? evolveLexicon(lex, from, y, ctxOf(id)) : lex;
        raw.set(key, out);
        return out;
    }

    const final = new Map();
    function lexiconOf(id) {
        if (final.has(id)) return final.get(id);
        const sp = specOf(id), n = byId.get(id);
        let lex = rawLexicon(id, year);
        if (sp.initialise > 0 && fingerspelling[id]) {
            lex = initialiseSigns(lex, { rate: sp.initialise, year: year - 30, seed, lang: id, letterHand: (k) => { const key = firstLetterKey(id, k); return key ? letterHand(fingerspelling[id], key) : null; } });
        }
        if (sp.lastnuInfluence > 0 && id !== 'lastnu-sl') {
            lex = borrowSigns(lex, lexiconOf('lastnu-sl'), { rate: sp.lastnuInfluence, from: 'lastnu-sl', year: year - 20, seed, lang: id });
        }
        lex = JSON.parse(JSON.stringify(lex));
        // mouthings: a spoken word shaped on the lips, more on newer signs, less on the oldest
        if (n.spoken && sp.mouthing > 0) {
            for (const [k, s] of Object.entries(lex)) {
                const w = spoken[n.spoken]?.[k];
                if (!w || s.form.nm.mouthing || s.form.nm.mouth !== 'none') continue;
                const rr = derive(seed, 'sign', id, 'mouthing', k);
                const age = year - s.coinedYear;
                if (rr.bool(sp.mouthing * (age > 150 ? 0.6 : 1))) { s.form.nm.mouthing = mouthShape(w, age > 150); s.mouthingFrom = w; }
            }
        }
        // a young community's handshapes are not yet contrastive: each sign keeps free variants
        const inv = inventoryOf(id);
        if (inv) for (const [k, s] of Object.entries(lex)) {
            const rr = derive(seed, 'sign', id, 'variants', k);
            const near = inv.filter((h) => h !== s.form.hs && handDistance(h, s.form.hs) <= 3);
            s.variants = near.length ? rr.sample(near, rr.int(0, 2)).map((h) => ({ hs: h })) : [];
        }
        final.set(id, lex);
        return lex;
    }

    // grammars follow the lineage
    const grammars = new Map();
    function grammarOf(id) {
        if (grammars.has(id)) return grammars.get(id);
        const sp = specOf(id), o = sp.origin;
        let g;
        if (o.type === 'founded') g = freshGrammar(id, seed, { village: sp.village != null });
        else {
            const main = o.type === 'descends' ? o.from : o.from.reduce((a, b) => (b.weight > a.weight ? b : a)).id;
            g = inheritGrammar(grammarOf(main), id, seed, year - o.year);
        }
        grammars.set(id, g);
        return g;
    }

    // signers: proposals, scaled from the atlas population
    const languages = {};
    for (const n of nations) {
        if (specOf(n.id).hidden) continue;
        const sp = specOf(n.id);
        const lex = lexiconOf(n.id);
        const gloss = Object.fromEntries(CONCEPTS.map((c) => [c.key, c.gloss]));
        const signs = {};
        for (const k of concepts) {
            const s = lex[k];
            signs[k] = {
                concept: k, gloss: gloss[k], form: s.form, ham: ham(s.form), stokoe: stokoe(s.form), description: describe(s.form),
                motive: s.motive, iconicity: iconicity(s), ideal: s.ideal, idealHam: ham(s.ideal), coinedYear: s.coinedYear, age: year - s.coinedYear,
                cog: s.cog, origin: s.origin, from: s.from, via: s.via ?? null, replaced: s.replaced ?? null, initialised: !!s.initialised,
                history: s.history, spoken: n.spoken ? spoken[n.spoken]?.[k] ?? null : null, variants: s.variants ?? undefined,
                faults: battisonFaults(s.form),
            };
        }
        const g = grammarOf(n.id);
        languages[n.id] = {
            id: n.id, name: n.name, kind: n.kind, nation: n.nation, spokenLanguage: n.spoken, ...(facts[n.id] || {}),
            origin: sp.origin, schools: sp.schools || [], events: sp.events || [], handed: sp.handed, dials: dialsOf(n.id), village: sp.village ?? null,
            mouthingRate: sp.mouthing, lastnuInfluence: sp.lastnuInfluence ?? 0,
            lexicon: signs, fingerspelling: fingerspelling[n.id] ?? null,
            grammar: g, classifiers: classifierTable(g), examples: exampleClauses(g, gloss),
            stats: statsOf(Object.values(signs)),
        };
    }
    return { year, seed, languages, comparison: compare(languages, nations, concepts), sources: SIGN_SOURCES };
}

export function statsOf(signs) {
    const n = signs.length;
    const forms = signs.map((s) => s.form);
    const mean = (xs) => (xs.length ? +(xs.reduce((a, b) => a + b, 0) / xs.length).toFixed(3) : 0);
    return {
        signs: n,
        iconicity: mean(signs.map((s) => s.iconicity)),
        twoHanded: +(forms.filter((f) => f.two).length / n).toFixed(3),
        unmarkedHandshapes: +(forms.filter((f) => UNMARKED.includes(f.hs)).length / n).toFixed(3),
        faceOrNeutral: +(forms.filter((f) => LOC_FACE_OR_NEUTRAL.has(f.loc)).length / n).toFixed(3),
        compounds: forms.filter((f) => f.then).length,
        mouthed: signs.filter((s) => s.form.nm.mouthing).length,
        borrowed: signs.filter((s) => s.origin === 'borrowed').length,
        initialised: signs.filter((s) => s.initialised).length,
        battisonFaults: signs.filter((s) => s.faults.length).length,
        meanAge: Math.round(mean(signs.map((s) => s.age))),
    };
}
const LOC_FACE_OR_NEUTRAL = new Set(['N', 'Hd', 'Fh', 'Ey', 'Ea', 'Ns', 'Ck', 'Mo', 'Ch']);

/**
 * The same meanings across all languages: each cell's notation, the share of
 * cognate signs (same coinage by descent) and of similar signs (the same
 * form, by chance or by descent) between each pair, and iconicity by age.
 */
export function compare(languages, nations, concepts) {
    const ids = nations.filter((n) => languages[n.id]).map((n) => n.id);
    const cognate = {}, similar = {};
    for (const a of ids) {
        cognate[a] = {}; similar[a] = {};
        for (const b of ids) {
            let c = 0, sim = 0;
            for (const k of concepts) {
                const x = languages[a].lexicon[k], y = languages[b].lexicon[k];
                if (x.cog === y.cog) c += 1;
                const diff = formDifference(x.form, y.form).filter((d) => d !== 'non-manual');
                if (diff.length <= 1) sim += 1;
            }
            cognate[a][b] = +(c / concepts.length).toFixed(3);
            similar[a][b] = +(sim / concepts.length).toFixed(3);
        }
    }
    const bins = [[0, 50], [50, 100], [100, 200], [200, 300], [300, 1e9]];
    const byAge = bins.map(([lo, hi]) => {
        const xs = [];
        for (const id of ids) for (const k of concepts) { const s = languages[id].lexicon[k]; if (s.age >= lo && s.age < hi) xs.push(s.iconicity); }
        return { from: lo, to: hi > 1e8 ? null : hi, n: xs.length, iconicity: xs.length ? +(xs.reduce((a, b) => a + b, 0) / xs.length).toFixed(3) : null };
    });
    const rows = concepts.map((k) => ({
        concept: k, gloss: CONCEPTS.find((c) => c.key === k).gloss,
        cells: Object.fromEntries(ids.map((id) => { const s = languages[id].lexicon[k]; return [id, { ham: s.ham, stokoe: s.stokoe, cog: s.cog, iconicity: s.iconicity, spoken: s.spoken, origin: s.origin }]; })),
    }));
    return { ids, concepts, cognate, similar, byAge, rows };
}

export { nearestIn, formSimilarity, HANDSHAPES, GENERATION };
