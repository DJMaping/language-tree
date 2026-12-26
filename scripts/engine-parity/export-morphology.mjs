/**
 * Parity export for js/engine/morphology/{paradigm,articles,classifiers,erosion,type-measure}.js,
 * js/engine/syntax/drift.js and js/engine/text/sentence.js (engine/README.md):
 *
 *   node --max-old-space-size=8000 scripts/engine-parity/export-morphology.mjs [module ...]   (default: all seven)
 *
 * writes target/engine-parity/<module>.json for paradigm, articles, classifiers, erosion, type-measure, drift,
 * sentence. Real calls are recorded while five languages build (capture.mjs: casan, old-dahen, qai, iarevan,
 * lastnu, and a few more for drift and articles). A call that takes an rng is not replayed as recorded (a plain
 * copy of a stream keeps only its label): its other arguments are, with a fresh derive() stream, and the case also
 * records the stream's next draw after it (`after`), so a missing or extra draw shows. Every output is computed from
 * the plain copy of its arguments, as the Rust side gets them. Synthetic cases on fixed seeds cover the rest.
 */
import fs from 'node:fs';
import path from 'node:path';
import { capture } from './capture.mjs';
import { run, write, plain } from './plain.mjs';
import { pack, Phonemes } from './pack.mjs';

const ALL = ['paradigm', 'articles', 'classifiers', 'erosion', 'type-measure', 'drift', 'sentence'];
const want = new Set(process.argv.slice(2).filter((a) => !a.startsWith('--')));
const doing = (m) => !want.size || want.has(m);
const LANGS = ['casan', 'old-dahen', 'qai', 'iarevan', 'lastnu', 'lycroan', 'jathuan', 'hujan'];

const { calls, states } = await capture(
    ['morphology/paradigm.js', 'morphology/articles.js', 'morphology/classifiers.js', 'morphology/erosion.js',
        'morphology/type-measure.js', 'syntax/drift.js', 'text/sentence.js'],
    LANGS, { buildParadigms: 6, paradigmFromEntries: 10, erosionReport: 8, applyClassifiers: 10, applyArticles: 10, planClassifiers: 4,
        planArticles: 4, buildClassifierSystem: 4, buildArticleSystem: 4, planSyntaxChange: 6, applySyntaxChanges: 40, coreCaseDistinctness: 20,
        contactWeight: 40, inflect: 0, classifierOf: 0, classifierCandidates: 0, isParadigmEntry: 0, parseCellId: 0, cellIdOf: 0, isMoodCellEntry: 0 }, 3);

const F = await import('../../js/engine/features.js');
const { derive } = await import('../../js/engine/rng.js');
const P = await import('../../js/engine/morphology/paradigm.js');

const recorded = (fn) => (calls.get(fn) || []);
const g = derive('parity', 'morphology', 'inputs');
const unpack = (p) => p.entries.map((e) => (Array.isArray(e.form) ? { ...e, form: e.form.map((i) => p.phonemes[i]) } : e));
const statesList = LANGS.map((id) => plain(states.get(id)));
const out = {};
const push = (mod, c) => (out[mod] ||= []).push(c);
/** A case with an rng: the stream's next draw after the call is recorded too. */
const runR = (fn, args, seed, f) => run(fn, [...args, seed], (...a) => { const rng = derive(...a[a.length - 1]); const r = f(rng, ...a.slice(0, -1)); return { out: r, after: rng.next() }; });
const histMap = (h) => new Map(h);

// ---------------------------------------------------------------------------------------------------------------
// paradigm
// ---------------------------------------------------------------------------------------------------------------
if (doing('paradigm')) {
    const M = 'paradigm';
    push(M, run('MORPH_TYPES', [], () => Object.entries(P.MORPH_TYPES)));
    push(M, run('CASE_NOTES', [], () => Object.entries(P.CASE_NOTES)));
    push(M, run('DEFAULT_MORPHOLOGY', [], () => P.DEFAULT_MORPHOLOGY));
    push(M, run('TRANSITIVE', [], () => P.TRANSITIVE));
    // resolveCategories over generated configs
    const TYPES = ['isolating', 'agglutinative', 'fusional', 'polysynthetic', 'bogus'];
    const configs = [{}, { morphology: null }];
    for (let k = 0; k < 600; k++) {
        const m = {};
        if (g.bool(0.9)) m.type = g.pick(TYPES);
        if (g.bool(0.5)) m.alignment = g.pick(['nom-acc', 'erg-abs', 'tripartite']);
        if (g.bool(0.3)) m.cases = g.pick([[], ['NOM', 'ACC', 'GEN'], ['ERG', 'ABS', 'LOC', 'DAT'], ['GEN', 'LOC'], null]);
        if (g.bool(0.3)) m.numbers = g.pick([['SG'], ['SG', 'PL'], ['SG', 'DU', 'PL'], null]);
        if (g.bool(0.3)) m.tenses = g.pick([[], ['PRS', 'PST'], ['PRS', 'PST', 'FUT', 'REM'], null]);
        if (g.bool(0.3)) m.persons = g.pick([['1SG', '3SG'], ['1SG', '2SG', '3SG', '1PL', '2PL', '3PL'], []]);
        if (g.bool(0.3)) m.objectAgreement = g.bool(0.5);
        if (g.bool(0.4)) m.gender = g.pick(['none', 'sex2', 'sex3', 'animacy', 'classes', null]);
        if (g.bool(0.4)) m.genders = g.pick([['M', 'F'], ['M', 'F', 'N'], ['HUM', 'ANI', 'THG'], [], null]);
        if (g.bool(0.3)) m.nounClassPrefix = g.bool(0.6);
        if (g.bool(0.2)) m.personPosition = g.pick(['prefix', 'suffix', null]);
        if (g.bool(0.2)) m.tensePosition = g.pick(['prefix', 'suffix']);
        if (g.bool(0.2)) m.agreement = g.pick(['subject', 'absolutive']);
        configs.push({ morphology: m });
    }
    for (const c of configs) push(M, run('resolveCategories', [c], P.resolveCategories));

    // buildParadigms: the real calls' arguments with a fresh stream, then the same lexicons under other configs
    const built = recorded('buildParadigms');
    const bases = [];
    built.forEach((c, i) => {
        const [entries, phonology, pools, , config] = c.args;
        const pk = pack(entries);
        const args = [pk, { phonotactics: phonology.phonotactics }, pools, plain(config)];
        bases.push(args);
        push(M, runR('buildParadigms', args, ['parity', 'paradigm', 'real', String(i)], (rng, p, ph, po, cf) => P.buildParadigms(unpack(p), ph, po, rng, cf)));
    });
    const MORPHS = [
        { type: 'agglutinative' }, { type: 'fusional' }, { type: 'isolating' }, { type: 'polysynthetic' },
        { type: 'agglutinative', personPosition: 'prefix' }, { type: 'agglutinative', personPosition: 'prefix', tensePosition: 'prefix' },
        { type: 'polysynthetic', personPosition: 'prefix', alignment: 'erg-abs' }, { type: 'fusional', gender: 'sex3', genders: ['M', 'F', 'N'] },
        { type: 'agglutinative', gender: 'classes', genders: ['HUM', 'ANI', 'PLA', 'THG'], nounClassPrefix: true },
        { type: 'agglutinative', gender: 'classes', genders: ['HUM', 'ANI', 'PLA', 'THG', 'MAS', 'ABS', 'LNG', 'RND'], nounClassPrefix: true, cases: [] },
        { type: 'isolating', gender: 'animacy', genders: ['AN', 'IN'] }, { type: 'agglutinative', objectAgreement: true, gender: 'sex2', genders: ['M', 'F'] },
        { type: 'fusional', cases: [], tenses: ['PRS', 'PST', 'FUT'] }, { type: 'agglutinative', numbers: ['SG', 'DU', 'PL'], tenses: ['PRS', 'PST', 'REM', 'FUT'] },
    ];
    let k = 0;
    for (const [pk, ph, pools] of bases) {
        const es = unpack(pk);
        // give some words a class of one (baseClass) and a gender, as irregular.js and gender.js would
        const mut = es.map((e) => {
            if (e.class && g.bool(0.004)) return { ...e, class: `${e.class[0]}x${g.int(1, 3)}`, baseClass: e.class };
            if (e.pos === 'adj' && g.bool(0.2)) return { ...e, class: g.pick(['a1', 'a2']) };
            if (e.pos === 'n' && g.bool(0.1)) return { ...e, class: g.pick(['nHUM', 'nANI', 'nTHG']) };
            return e;
        });
        const pkm = pack(mut);
        for (const morphology of MORPHS) {
            push(M, runR('buildParadigms', [k % 2 ? pkm : pk, ph, pools, { morphology }], ['parity', 'paradigm', 'gen', String(k++)],
                (rng, p, phh, po, cf) => P.buildParadigms(unpack(p), phh, po, rng, cf)));
        }
    }
    // makeEnding / makePrefix
    for (const [, , pools] of bases) {
        for (let s = 0; s < 40; s++) {
            push(M, runR('makeEnding', [pools, s % 2 === 0], ['parity', 'ending', String(k++)], (rng, po, z) => Array.from({ length: 30 }, () => P.makeEnding(po, rng, { zeroAllowed: z }))));
            push(M, runR('makePrefix', [pools], ['parity', 'prefix', String(k++)], (rng, po) => Array.from({ length: 30 }, () => P.makePrefix(po, rng))));
        }
        push(M, runR('makeEnding', [{ ...pools, codas: [] }, false], ['parity', 'ending', String(k++)], (rng, po, z) => Array.from({ length: 30 }, () => P.makeEnding(po, rng, { zeroAllowed: z }))));
    }

    // paradigmFromEntries: recorded
    for (const c of recorded('paradigmFromEntries')) {
        const [entries, prev, cats] = c.args;
        push(M, run('paradigmFromEntries', [pack(entries.filter((e) => P.isParadigmEntry(e))), prev, cats ?? null], (pk, pv, ct) => P.paradigmFromEntries(unpack(pk), pv, ct ?? undefined)));
    }
    // on each state: its own paradigm as the previous one, its cells dropped and changed
    for (const st of statesList) {
        if (!st.paradigm) continue;
        const cells = st.entries.filter((e) => P.isParadigmEntry(e));
        const some = cells.filter(() => g.bool(0.7));
        const extra = cells.slice(0, 8).map((e, i) => ({ ...e, id: `para:vx${i + 7}:${e.id.split(':')[2]}` }));
        for (const es of [cells, some, [...some, ...extra], []]) {
            push(M, run('paradigmFromEntries', [pack(es), st.paradigm, g.bool(0.5) ? st.paradigm.categories : null], (pk, pv, ct) => P.paradigmFromEntries(unpack(pk), pv, ct ?? undefined)));
        }
        push(M, run('paradigmFromEntries', [pack(cells), null, null], (pk, pv) => P.paradigmFromEntries(unpack(pk), pv)));
    }

    // the splitting functions on every class's cells, with the real stem and changed ones
    const paradigms = [...statesList.map((s) => s.paradigm).filter(Boolean), ...(out[M].filter((c) => c.fn === 'buildParadigms' && c.out?.out).map((c) => c.out.out.paradigm))];
    const byId = new Map(statesList.flatMap((s) => s.entries.map((e) => [e.id, e])));
    let n = 0;
    for (const par of paradigms) {
        for (const [cls, c] of Object.entries(par.classes || {})) {
            const stem0 = byId.get(c.exemplarId)?.form || (Object.values(c.cells)[0]?.form || []).slice(0, 3);
            for (const cell of [...Object.keys(c.cells), 'NOPE.1SG']) {
                const stems = [stem0, stem0.slice(1), stem0.slice(0, -1), [...stem0.slice(0, 1), ...stem0.slice(2)], [], null];
                for (const stem of stems) {
                    if (n++ % 3 !== 0 && stem !== stem0) continue;
                    const form = c.cells[cell]?.form;
                    push(M, run('splitAround', [stem, form ?? null, false], (s, f, x) => P.splitAround(s, f ?? undefined, { exact: x })));
                    push(M, run('splitAround', [stem, form ?? null, true], (s, f, x) => P.splitAround(s, f ?? undefined, { exact: x })));
                    push(M, run('splitForm', [stem, c.cells, cell], P.splitForm));
                }
                push(M, run('paradigmSplit', [c.cells, cell], P.paradigmSplit));
                const other = g.pick(Object.values(c.cells));
                if (c.cells[cell] && other) {
                    push(M, run('sharedSuffix', [c.cells[cell].form, other.form], P.sharedSuffix));
                    push(M, run('stemTail', [stem0, c.cells[cell].form], P.stemTail));
                }
            }
            push(M, run('endingsOf', [par, cls], P.endingsOf));
            push(M, run('formatParadigm', [par, cls], P.formatParadigm));
        }
        push(M, run('conflatedClasses', [par], P.conflatedClasses));
        push(M, run('formatParadigm', [par, 'zz'], P.formatParadigm));
    }
    push(M, run('paradigmSplit', [null, 'PRS.1SG'], P.paradigmSplit));
    push(M, run('endingsOf', [null, 'n1'], P.endingsOf));
    push(M, run('conflatedClasses', [null], P.conflatedClasses));
    for (const s of ['vx1', 'nx12', 'ax3', 'v1', 'n', 'vx', 'x1', 'vx1a', 'Vx1', 'bx2', '', 'nHUM']) push(M, run('isIrregularClass', [s], P.isIrregularClass));
    for (const s of ['PRS.1SG', 'IMP.2SG', 'IRR.3PL', 'NFH.1SG', 'IMP', 'PST', '', 'x.y.z']) { push(M, run('slotOf', [s], P.slotOf)); push(M, run('isMoodCell', [s], P.isMoodCell)); }
    for (const id of ['para:v1:IMP.2SG', 'para:v1:PRS.1SG', 'para:v1', 'mood:x', 'evid:y', 'moody', 'x:para:v1:IMP.1SG', 'para:n1:NOM.SG']) {
        const e = { id };
        push(M, run('isMoodCellEntry', [e], P.isMoodCellEntry)); push(M, run('isMoodWord', [e], P.isMoodWord));
        push(M, run('isParadigmEntry', [e], P.isParadigmEntry)); push(M, run('parseCellId', [id], P.parseCellId));
    }
    push(M, run('cellIdOf', ['v1', 'PRS.1SG'], P.cellIdOf));
}

// ---------------------------------------------------------------------------------------------------------------
// articles and classifiers
// ---------------------------------------------------------------------------------------------------------------
/** An output lexicon: each word the input had as its index there, a new one in full. */
const encEntries = (input, list) => list.map((e) => { const i = input.indexOf(e); return i >= 0 ? i : e; });
const SOURCE_GLOSSES = new Set(['that', 'one', 'thing', 'piece', 'fruit', 'grain', 'person', 'man (male)', 'mouth', 'name', 'body', 'tail', 'head', 'animal',
    'branch', 'stick', 'root', 'rope', 'leaf', 'skin', 'bark', 'cloth', 'seed', 'eye', 'egg', 'stone', 'tree', 'grass', 'hand', 'hold', 'back', 'house', 'roof']);
/** A state's lexicon cut to what articles and classifiers read: their sources, their own words, and a few nouns more. */
const trimmed = (st) => {
    let n = 0;
    return st.entries.filter((e) => SOURCE_GLOSSES.has(e.gloss) || e.classifier || e.article || e.pos === 'dem' || e.pos === 'num' || (e.pos === 'n' && n++ < 120));
};
const catsVariants = (st) => {
    const c = st.paradigm?.categories || {};
    return [c, { ...c, articles: { definite: 'word', indefinite: 'one' } }, { ...c, articles: { definite: 'demonstrative', indefinite: null } },
        { ...c, articles: { definite: null, indefinite: 'word' } }, { ...c, articles: { definite: 'word', indefinite: 'affix' }, type: 'isolating' },
        { ...c, definite: true, articles: { definite: 'word', indefinite: 'word' } }, { ...c, articles: null, classifiers: null },
        { ...c, type: 'isolating', genders: [], numbers: ['SG'] }, { ...c, type: 'fusional', genders: ['M', 'F'] },
        { ...c, classifiers: { use: 'optional', order: 'num-clf', bound: false, withDem: false, definite: false, classes: ['GEN'], erosion: {}, seed: 'x@1', since: 1 } },
        { ...c, classifiers: { use: 'obligatory', order: 'num-clf', bound: false, withDem: true, definite: false, classes: ['GEN', 'HUM', 'LONG', 'ANI'], erosion: { HUM: 0.2 }, seed: 'y@5', since: 5 } }];
};

if (doing('articles')) {
    const M = 'articles';
    const A = await import('../../js/engine/morphology/articles.js');
    let s = 0;
    for (const declared of [{}, { definiteArticle: 'word' }, { indefiniteArticle: null }, { definiteArticle: null, indefiniteArticle: 'one' }]) {
        for (let k = 0; k < 60; k++) push(M, runR('drawArticleSpec', [declared], ['parity', 'art-spec', String(s++)], (rng, d) => A.drawArticleSpec(rng, d)));
    }
    for (const st of statesList) {
        const pt = st.phonotactics;
        const es = trimmed(st);
        const pk = pack(es);
        for (const e of es.slice(0, 60)) push(M, run('weakened', [e.form, pt], A.weakened));
        for (const e of es.filter((x) => x.gloss === 'that' || x.gloss === 'one').slice(0, 6)) {
            push(M, run('makeArticle', ['DEF', e, pt, null], A.makeArticle));
            push(M, run('makeArticle', ['INDF', e, pt, 400], A.makeArticle));
        }
        for (const spec of [null, { definite: 'word', indefinite: 'word' }, { definite: 'demonstrative', indefinite: 'one' }, { definite: null, indefinite: 'affix' }, { definite: 'word', indefinite: null }]) {
            push(M, run('buildArticleSystem', [pk, spec, pt], (p, sp, ptt) => { const input = unpack(p); const r = A.buildArticleSystem(input, sp, ptt); return { entries: encEntries(input, r.entries), system: r.system }; }));
        }
        for (const cats of catsVariants(st)) {
            push(M, run('articleValues', [cats], A.articleValues));
            push(M, run('describeArticles', [cats], A.describeArticles));
            for (const [from, to, rate] of [[0, 1000, 1], [-500, 1500, 3], [100, 100, 1], [0, 3000, 8], [0, 800, 0.5]]) {
                const seed = ['parity', 'art-plan', String(s++)];
                const c = run('planArticles', [cats, pk, from, to, rate, seed], (ct, p, f, t, r, sd) => { const rng = derive(...sd); const o = A.planArticles({ paradigm: { categories: ct }, entries: unpack(p) }, rng, { from: f, to: t, rate: r }); return { out: o, after: rng.next() }; });
                push(M, c);
                const events = c.out.out || [];
                push(M, run('applyArticles', [pk, events, pt, cats], (p, ev, ptt, ct) => { const input = unpack(p); const r = A.applyArticles(input, ev, { phonotactics: ptt, categories: ct }); return { ...r, entries: encEntries(input, r.entries) }; }));
            }
            // events out of order and doubled
            const evs = [{ article: 'definite', step: 'word', year: 3 }, { article: 'indefinite', step: 'one', year: 4 }, { article: 'indefinite', step: 'word', year: 5 },
                { article: 'indefinite', step: 'affix', year: 6 }, { article: 'definite', step: 'lost', year: 7 }, { article: 'definite', step: 'bogus', year: 8 }, { article: 'definite', step: 'demonstrative', year: 9 }];
            push(M, run('applyArticles', [pk, evs, pt, cats], (p, ev, ptt, ct) => { const input = unpack(p); const r = A.applyArticles(input, ev, { phonotactics: ptt, categories: ct }); return { ...r, entries: encEntries(input, r.entries) }; }));
            push(M, run('applyArticles', [pk, [], pt, cats], (p, ev, ptt, ct) => { const input = unpack(p); const r = A.applyArticles(input, ev, { phonotactics: ptt, categories: ct }); return { ...r, entries: encEntries(input, r.entries) }; }));
        }
    }
    push(M, run('articleValues', [null], A.articleValues));
    push(M, run('describeArticles', [null], A.describeArticles));
}

if (doing('classifiers')) {
    const M = 'classifiers';
    const C = await import('../../js/engine/morphology/classifiers.js');
    push(M, run('CLASSIFIER_CLASSES', [], () => Object.entries(C.CLASSIFIER_CLASSES)));
    push(M, run('CLASSIFIER_LABELS', [], () => Object.entries(C.CLASSIFIER_LABELS)));
    push(M, run('CLASSIFIER_USE', [], () => Object.entries(C.CLASSIFIER_USE)));
    push(M, run('CLASSIFIER_RATES', [], () => Object.entries(C.CLASSIFIER_RATES).map(([k, v]) => [k, Object.entries(v)])));
    let s = 0;
    const systems = [null,
        { use: 'optional', classes: ['GEN'], seed: 'a@1' },
        { use: 'obligatory', classes: ['GEN', 'HUM', 'ANI', 'LONG', 'FLAT', 'ROUND', 'PLANT', 'TOOL', 'BLD'], erosion: {}, seed: 'b@2' },
        { use: 'obligatory', classes: ['GEN', 'HUM', 'LONG', 'ROUND'], erosion: { HUM: 0.3, LONG: 0.65 }, seed: 'c@3' },
        { use: 'obligatory', classes: ['GEN', 'ANI', 'TOOL', 'BLD', 'FLAT'], erosion: { ANI: 0.1, TOOL: null }, seed: null },
        { use: 'optional', classes: ['GEN', 'PLANT', 'LONG'], erosion: null }];
    for (const st of statesList) {
        const pt = st.phonotactics;
        const nouns = st.entries.filter((e) => e.pos === 'n' || e.pos === 'clf' || e.pos === 'v');
        const pkN = pack(nouns);
        push(M, run('classifierCandidates', [pkN, true], (p, by) => { const es = unpack(p); const byId = by ? new Map(es.map((e) => [e.id, e])) : undefined; return es.map((e) => C.classifierCandidates(e, byId)); }));
        push(M, run('classifierCandidates', [pkN, false], (p, by) => { const es = unpack(p); const byId = by ? new Map(es.map((e) => [e.id, e])) : undefined; return es.map((e) => C.classifierCandidates(e, byId)); }));
        for (const sys of systems) push(M, run('classifierOf', [pkN, sys], (p, sy) => { const es = unpack(p); const byId = new Map(es.map((e) => [e.id, e])); return es.map((e) => C.classifierOf(e, sy, byId)); }));
        const es = trimmed(st);
        const pk = pack(es);
        for (const cls of ['GEN', 'HUM', 'ANI', 'X']) push(M, run('classifierWord', [pk, cls], (p, c) => C.classifierWord(unpack(p), c)));
        for (const e of es.filter((x) => SOURCE_GLOSSES.has(x.gloss)).slice(0, 12)) {
            for (const cls of ['GEN', 'HUM', 'BLD']) {
                push(M, run('makeClassifier', [cls, e, pt, false, null], (c, so, ptt, b, y) => C.makeClassifier(c, so, ptt, { bound: b, year: y })));
                push(M, run('makeClassifier', [cls, e, pt, true, 250], (c, so, ptt, b, y) => C.makeClassifier(c, so, ptt, { bound: b, year: y })));
            }
        }
        for (const spec of [null, { use: 'optional', order: 'num-clf', bound: false, withDem: false, definite: false, count: 1 },
            { use: 'optional', order: 'clf-num', bound: true, count: 3 }, { use: 'obligatory', order: 'num-clf', bound: false, withDem: true, definite: true, count: 8 },
            { use: 'obligatory', order: 'num-clf', bound: true, withDem: false, definite: false, count: 4 }, { use: 'obligatory', count: 0 }]) {
            for (const [seed, year] of [['k@1', null], [undefined, 300]]) {
                push(M, runR('buildClassifierSystem', [pk, spec, pt, seed ?? null, year], ['parity', 'clf-build', String(s++)],
                    (rng, p, sp, ptt, sd, y) => { const r = C.buildClassifierSystem(unpack(p), sp, ptt, rng, { seed: sd ?? undefined, year: y }); return r; }));
            }
        }
        for (const cats of catsVariants(st)) {
            for (const [from, to, rate, pressure] of [[0, 1000, 1, 0], [-500, 2500, 4, 0.5], [100, 100, 1, 0], [0, 4000, 10, 1], [0, 900, 0.7, 0]]) {
                const seed = ['parity', 'clf-plan', String(s++)];
                const key = `k${s}`;
                const c = run('planClassifiers', [cats, pk, from, to, rate, key, pressure, seed], (ct, p, f, t, r, ky, pr, sd) => {
                    const rng = derive(...sd); const o = C.planClassifiers({ paradigm: { categories: ct }, entries: unpack(p) }, rng, { from: f, to: t, rate: r, key: ky, pressure: pr }); return { out: o, after: rng.next() };
                });
                push(M, c);
                const events = c.out.out || [];
                push(M, run('formatClassifierChanges', [events], C.formatClassifierChanges));
                push(M, run('applyClassifiers', [pk, events, pt, cats], (p, ev, ptt, ct) => { const input = unpack(p); const r = C.applyClassifiers(input, ev, { phonotactics: ptt, categories: ct }); return { ...r, entries: encEntries(input, r.entries) }; }));
            }
            const sys = cats.classifiers;
            push(M, run('describeClassifiers', [sys ?? null, null, null], (sy) => C.describeClassifiers(sy)));
        }
        // the language's own system, described in its own spelling
        const live = states.get(LANGS[statesList.indexOf(st)]);
        for (const sys of systems.filter(Boolean)) {
            push(M, run('describeClassifiers', [sys, pk, st.romanisation], (sy, p, rom) => C.describeClassifiers(sy, unpack(p), rom ? (w) => live.romanisation.spell(w.form) : null)));
        }
        const fake = [{ step: 'rise', year: 3, use: 'optional', order: 'num-clf', bound: false, seed: 'q@3', classes: [{ cls: 'GEN', sourceId: es.find((e) => e.gloss === 'thing')?.id ?? 'nope' }, { cls: 'HUM', sourceId: es.find((e) => e.gloss === 'person')?.id ?? 'nope' }] },
            { step: 'new-class', cls: 'LONG', sourceId: es.find((e) => e.gloss === 'stick')?.id ?? 'nope', year: 9 }, { step: 'new-class', cls: 'LONG', sourceId: 'x', year: 10 },
            { step: 'erosion', amounts: { HUM: 0.4, LONG: 0.5, ANI: 0.2 }, year: 11 }, { step: 'erosion', amounts: { HUM: 0.4 }, year: 12 },
            { step: 'obligatory', year: 13 }, { step: 'with-dem', value: 1, year: 14 }, { step: 'definite', year: 15 }, { step: 'class-lost', cls: 'HUM', year: 16 },
            { step: 'class-lost', cls: 'GEN', year: 17 }, { step: 'bound', year: 18 }, { step: 'odd', year: 19 }, { step: 'optional', year: 20 }, { step: 'lost', year: 21 }, { step: 'erosion', amounts: { GEN: 1 } }];
        for (const cats of catsVariants(st).slice(-3)) {
            for (let n = 0; n <= fake.length; n += 3) push(M, run('applyClassifiers', [pk, fake.slice(0, n), pt, cats], (p, ev, ptt, ct) => { const input = unpack(p); const r = C.applyClassifiers(input, ev, { phonotactics: ptt, categories: ct }); return { ...r, entries: encEntries(input, r.entries) }; }));
        }
    }
    for (const type of ['isolating', 'agglutinative', 'fusional', 'polysynthetic', 'other']) {
        for (const gender of [null, 'none', 'sex2']) {
            for (const declared of [null, 'obligatory', 'optional', 'none']) {
                for (let k = 0; k < 6; k++) push(M, runR('drawClassifierSpec', [type, gender, declared], ['parity', 'clf-spec', String(s++)], (rng, t, gd, d) => C.drawClassifierSpec(rng, t, gd, d)));
            }
        }
    }
    push(M, run('formatClassifierChanges', [null], C.formatClassifierChanges));
}

// ---------------------------------------------------------------------------------------------------------------
// erosion and type-measure: the states' own paradigms, the proto lexicons' paradigms under other configs, and
// each of those worn down (cells cut short, so endings fall together and stems change)
// ---------------------------------------------------------------------------------------------------------------
const paradigmSets = [];
if (doing('erosion') || doing('type-measure') || doing('drift') || doing('sentence')) {
    const P2 = await import('../../js/engine/morphology/paradigm.js');
    const MORPHS2 = [{ type: 'agglutinative' }, { type: 'fusional' }, { type: 'polysynthetic' }, { type: 'isolating', gender: 'animacy', genders: ['AN', 'IN'] },
        { type: 'agglutinative', personPosition: 'prefix' }, { type: 'agglutinative', personPosition: 'prefix', tensePosition: 'prefix' },
        { type: 'polysynthetic', personPosition: 'prefix', alignment: 'erg-abs' }, { type: 'fusional', gender: 'sex3', genders: ['M', 'F', 'N'] },
        { type: 'agglutinative', gender: 'classes', genders: ['HUM', 'ANI', 'PLA', 'THG'], nounClassPrefix: true },
        { type: 'fusional', cases: [], tenses: ['PRS', 'PST', 'FUT'] }, { type: 'agglutinative', numbers: ['SG', 'DU', 'PL'], tenses: ['PRS', 'PST', 'REM', 'FUT', 'PRF'] },
        { type: 'agglutinative', objectAgreement: true }];
    statesList.forEach((st, i) => { if (st.paradigm) paradigmSets.push({ paradigm: st.paradigm, entries: st.entries, syntax: st.syntax, histories: st.histories, langId: st.langId, pt: st.phonotactics, live: i }); });
    recorded('buildParadigms').forEach((c, i) => {
        const [entries, phonology, pools] = c.args;
        MORPHS2.forEach((morphology, j) => {
            const r = P2.buildParadigms(entries, phonology, pools, derive('parity', 'tm', String(i), String(j)), { morphology });
            if (r.paradigm && Object.keys(r.paradigm.classes).length) paradigmSets.push({ paradigm: plain(r.paradigm), entries, syntax: statesList[i % statesList.length].syntax, histories: null, pt: phonology.phonotactics, live: i % statesList.length });
        });
    });
    // worn copies: each cell's form cut by one or two segments in some classes, and a few cells dropped
    const n0 = paradigmSets.length;
    for (let i = 0; i < n0; i++) {
        const src = paradigmSets[i];
        const w = derive('parity', 'wear', String(i));
        const classes = {};
        for (const [cls, c] of Object.entries(src.paradigm.classes)) {
            const cut = w.int(0, 2);
            const cells = {};
            for (const [k, x] of Object.entries(c.cells || {})) {
                if (w.bool(0.05)) continue;
                const form = cut ? x.form.slice(0, Math.max(1, x.form.length - cut)) : x.form;
                cells[k] = { ...x, form, ipa: F.wordToIpa(form), key: F.wordToIpaStressed(form) };
            }
            classes[cls] = { ...c, cells };
        }
        paradigmSets.push({ ...src, paradigm: { ...src.paradigm, classes }, worn: true });
    }
}
/** The entries type-measure reads: the exemplars, the incorporated compounds, a few more. */
const tmEntries = (ps) => {
    const ex = new Set(Object.values(ps.paradigm.classes).map((c) => c.exemplarId));
    let n = 0;
    return ps.entries.filter((e) => ex.has(e.id) || e.compoundOf?.incorporated || n++ < 20);
};

if (doing('erosion')) {
    const M = 'erosion';
    const E = await import('../../js/engine/morphology/erosion.js');
    const paraHist = (h) => (h ? h.filter(([id]) => id.startsWith('para:')) : null);
    for (const c of recorded('erosionReport')) {
        const [paradigm, histories, parent] = c.args;
        push(M, run('erosionReport', [paradigm ?? null, paraHist(histories) || [], parent ?? null], (p, h, pp) => E.erosionReport(p, histMap(h), pp ?? undefined)));
    }
    paradigmSets.forEach((ps, i) => {
        const hist = paraHist(ps.histories) || [];
        // only the histories of cells that fell together: erosionReport reads no others
        const merged = new Set(E.findSyncretism(ps.paradigm).flatMap((m) => m.cells.map((c) => `para:${m.cls}:${c}`)));
        const histM = hist.filter(([id]) => merged.has(id));
        push(M, run('findSyncretism', [ps.paradigm], E.findSyncretism));
        push(M, run('inflectionalSurvival', [ps.paradigm], E.inflectionalSurvival));
        const parent = paradigmSets[(i + 1) % paradigmSets.length].paradigm;
        for (const pp of [null, parent, ps.worn ? paradigmSets[i - paradigmSets.length / 2]?.paradigm ?? null : null]) {
            const c = run('erosionReport', [ps.paradigm, histM, pp], (p, h, ppp) => E.erosionReport(p, histMap(h), ppp ?? undefined));
            push(M, c);
            if (!c.out.$throw) push(M, run('formatErosion', [c.out], (r) => E.formatErosion(r)));
        }
        // every pair of cells in a class with histories, as attributeMerger reads them
        const ids = hist.map(([id]) => id);
        const g2 = derive('parity', 'erosion-pairs', String(i));
        for (let k = 0; k < Math.min(200, ids.length * 2); k++) {
            const a = g2.pick(ids), b = g2.bool(0.9) ? g2.pick(ids) : 'para:none:X';
            push(M, run('attributeMerger', [hist.filter(([id]) => id === a || id === b), a, b], (h, x, y) => E.attributeMerger(histMap(h), x, y)));
        }
        // confirmAcrossClass with an inflection table: a merger holds for most members, not all
        const ents = ps.entries.filter((e) => e.class && !e.derivedFrom);
        for (const m of E.findSyncretism(ps.paradigm).slice(0, 12)) {
            const members = ents.filter((e) => e.class === m.cls).slice(0, 60);
            const table = {};
            for (const e of members) for (const cell of m.cells) { const r = g2.next(); table[`${e.id}|${cell}`] = r < 0.05 ? null : r < 0.15 ? `${e.ipa}${cell}` : `${e.ipa}-x`; }
            const pk = pack(members.concat(ents.filter((e) => e.class !== m.cls).slice(0, 5)));
            for (const size of [8, 3, 1]) {
                push(M, run('confirmAcrossClass', [m, pk, table, size], (mm, p, t, sz) => E.confirmAcrossClass(mm, unpack(p), (e, cls, cell) => t[`${e.id}|${cell}`], sz)));
            }
            push(M, run('confirmAcrossClass', [m, pk, null, 8], (mm, p) => E.confirmAcrossClass(mm, unpack(p), null)));
        }
    });
    push(M, run('findSyncretism', [null], E.findSyncretism));
    push(M, run('inflectionalSurvival', [null], E.inflectionalSurvival));
    push(M, run('erosionReport', [null, [], null], (p, h) => E.erosionReport(p, histMap(h))));
    push(M, run('formatErosion', [{ survival: null }], (r) => E.formatErosion(r)));
    // histories made by hand: steps with and without years (NaN, as a live state has an undated step), analogy, never distinct
    const st = (to, year, category = 'sound', applied = true) => ({ ruleId: `r${to}`, stageId: 's', year, label: `rule ${to}`, category, from: '', to, applied });
    const H = [
        ['para:a:1', { rootId: 'x', protoForm: 'ka', protoStage: 'p', steps: [st('ke', 10), st('ki', 30), st('i', 50)] }],
        ['para:a:2', { rootId: 'x', protoForm: 'ko', protoStage: 'p', steps: [st('ke', 20, 'analogy'), st('ki', 30), st('x', 60, 'sound', false), st('i', NaN)] }],
        ['para:a:3', { rootId: 'x', protoForm: 'ka', protoStage: 'p', steps: [] }],
        ['para:a:4', { rootId: 'x', protoForm: 'pu', protoStage: 'p', steps: [st('pi', NaN), st('i', NaN, 'analogy')] }],
        ['para:a:5', { rootId: 'x', protoForm: 'mu', protoStage: 'p', steps: [st('pu', 5), st('pi', 5)] }],
        ['para:a:6', { rootId: 'x', protoForm: 'zz', protoStage: 'p', steps: [st('yy', 70)] }],
    ];
    for (const [a] of H) for (const [b] of H) push(M, run('attributeMerger', [H, a, b], (h, x, y) => E.attributeMerger(histMap(h), x, y)));
}

if (doing('type-measure')) {
    const M = 'type-measure';
    const T = await import('../../js/engine/morphology/type-measure.js');
    const FNS = ['subjectAgreement', 'verbSynthesis', 'cumulativeExponence', 'morphologyChapters', 'morphologyValue'];
    const SYN = [null, { negation: 'prefix', polar: 'verb-suffix' }, { negation: 'suffix', polar: 'particle-initial' }, { negation: 'particle-before', polar: 'intonation' }];
    paradigmSets.forEach((ps, i) => {
        const es = pack(tmEntries(ps));
        const cats = ps.paradigm.categories || {};
        const catsVar = [cats, { ...cats, agreement: 'absolutive', pronouns: { subject: { stage: 'clitic', host: 'second' } }, evidentials: { terms: { NFH: { coding: 'affix' } } } },
            { ...cats, type: 'isolating', pronouns: { subject: { stage: 'clitic', host: 'aux' } } }, { ...cats, type: 'isolating', pronouns: { subject: { stage: 'clitic', host: 'other' } }, evidentials: { terms: [{ coding: 'particle' }] } }];
        const syntaxes = [ps.syntax ?? null, ...SYN.map((s) => (s && ps.syntax ? { ...ps.syntax, ...s } : null))];
        for (let k = 0; k < 4; k++) {
            const paradigm = { ...ps.paradigm, categories: catsVar[k] };
            const syntax = syntaxes[(i + k) % syntaxes.length];
            for (const fn of FNS) push(M, run(fn, [paradigm, es, syntax], (p, e, s) => T[fn]({ paradigm: p, entries: unpack(e), syntax: s ?? undefined })));
        }
    });
    // no paradigm, an empty one, no stem
    for (const fn of FNS) {
        push(M, run(fn, [null, pack([]), null], (p, e, s) => T[fn]({ paradigm: p ?? undefined, entries: unpack(e), syntax: s ?? undefined })));
        const ps = paradigmSets[0];
        push(M, run(fn, [{ ...ps.paradigm, classes: {} }, pack([]), ps.syntax], (p, e, s) => T[fn]({ paradigm: p, entries: unpack(e), syntax: s })));
        push(M, run(fn, [ps.paradigm, pack([]), ps.syntax], (p, e, s) => T[fn]({ paradigm: p, entries: unpack(e), syntax: s })));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// drift
// ---------------------------------------------------------------------------------------------------------------
if (doing('drift')) {
    const M = 'drift';
    const D = await import('../../js/engine/syntax/drift.js');
    /** A paradigm cut to what drift reads: the categories, and each noun class's core cells. */
    const slim = (p) => (p ? { ...p, classes: Object.fromEntries(Object.entries(p.classes).map(([k, c]) => [k, { ...c, cells: c.pos === 'n' ? Object.fromEntries(Object.entries(c.cells || {}).filter(([n]) => /^(NOM|ACC|ABS|ERG)\.SG$/.test(n))) : {} }])) } : null);
    const plan = (syntax, paradigm, child, seed, opts) => run('planSyntaxChange', [syntax, paradigm, child, seed, opts], (sy, pa, ch, sd, o) => {
        const rng = derive(...sd);
        const r = D.planSyntaxChange({ syntax: sy ?? undefined, paradigm: pa ?? undefined }, ch, rng, { ...o, to: o.to ?? undefined });
        return { out: r, after: rng.next() };
    });
    let s = 0;
    recorded('planSyntaxChange').forEach((c) => {
        const [ps, child, , opts] = c.args;
        push(M, plan(ps.syntax ?? null, slim(ps.paradigm), child ?? null, ['parity', 'drift-real', String(s++)], opts || {}));
    });
    const paras = paradigmSets.map((ps) => slim(ps.paradigm));
    for (const p of paras) {
        push(M, run('coreCaseDistinctness', [p], D.coreCaseDistinctness));
        push(M, run('coreCaseDistinctness', [{ ...p, categories: { ...p.categories, alignment: 'erg-abs' } }], D.coreCaseDistinctness));
    }
    push(M, run('coreCaseDistinctness', [null], D.coreCaseDistinctness));
    const syntaxes = statesList.map((st) => st.syntax).filter(Boolean);
    const VARIANTS = [{}, { freedom: 'free', dominant: false }, { freedom: 'free', dominant: true }, { freedom: 'flexible' }, { freedom: 'rigid' },
        { order: 'VSO', headFinal: false }, { order: 'VOS', headFinal: false, freedom: 'free' }, { order: 'SVO', headFinal: false, freedom: 'flexible' },
        { order: 'SOV', headFinal: true, freedom: 'free', adjective: 'AdjN', numeral: 'NNum', demonstrative: 'NDem' }, { order: 'OVS', headFinal: true },
        { negation: 'before', polar: 'particle-final' }, { negation: 'double', polar: 'intonation' }, { negation: 'aux', polar: 'verb-suffix' },
        { negation: 'suffix', polar: 'inversion' }, { adposition: 'mixed', adpositionWas: 'postposition', genitive: 'mixed', relative: 'mixed' },
        { adjective: 'mixed', adjectiveWas: null }, { headFinal: null }, { order: 'VSO', headFinal: true, adposition: 'postposition' }];
    const donors = syntaxes.flatMap((sy) => [sy, { ...sy, order: 'SOV', headFinal: true, adposition: 'postposition', genitive: 'GenN', polar: 'particle-final' },
        { ...sy, order: 'VSO', headFinal: false, negation: 'prefix', adjective: 'mixed', adjectiveWas: 'AdjN', demonstrative: 'DemN' }]);
    const KINDS = ['superstrate', 'loan', 'areal', 'substrate', 'other', undefined];
    for (const a of donors) for (const b of donors.slice(0, 6)) push(M, run('arealOrderPressure', [a, b], D.arealOrderPressure));
    push(M, run('arealOrderPressure', [null, syntaxes[0]], D.arealOrderPressure));
    for (const kind of KINDS) for (const strength of [undefined, 0, 1, 2, 3.5, 6]) for (const rate of [1, 0.5, 3]) push(M, run('contactWeight', [{ kind, strength }, rate], D.contactWeight));
    const g3 = derive('parity', 'drift-inputs');
    let k = 0;
    for (const base of syntaxes) {
        for (const v of VARIANTS) {
            const syntax = { ...base, ...v };
            for (let r = 0; r < 14; r++) {
                const pi = g3.int(0, paras.length - 1);
                const p = g3.bool(0.85) ? paras[pi] : null;
                const childP = g3.bool(0.7) ? paras[(pi + paras.length / 2) % paras.length] : null;
                const child = childP ? D.coreCaseDistinctness(childP) : (g3.bool(0.5) ? { share: g3.float(0, 1), classes: 3, distinct: 1, cases: ['NOM', 'ACC'] } : null);
                const from = g3.int(-3000, 1500);
                const span = g3.pick([0, 50, 250, 800, 1500, 3000, 6000]);
                const areal = g3.bool(0.4) ? Array.from({ length: g3.int(1, 4) }, () => ({ kind: g3.pick(KINDS), strength: g3.pick([undefined, 1, 2, 4]), from: g3.bool(0.8) ? `lang-${g3.int(1, 9)}` : undefined,
                    year: g3.bool(0.5) ? from + g3.int(0, span) : undefined, donorSyntax: g3.bool(0.9) ? g3.pick(donors) : null })) : [];
                const opts = { from, to: g3.bool(0.95) ? from + span : null, rate: g3.pick([1, 1, 0.4, 2.5, 6]), areal };
                const c = plan(syntax, p, child, ['parity', 'drift', String(k++)], opts);
                push(M, c);
                const events = c.out.out;
                if (Array.isArray(events)) {
                    push(M, run('applySyntaxChanges', [syntax, events], D.applySyntaxChanges));
                    if (events.length) push(M, run('formatSyntaxChanges', [events], D.formatSyntaxChanges));
                }
            }
        }
    }
    push(M, plan(null, paras[0], null, ['parity', 'drift', 'none'], { from: 0, to: 100 }));
    push(M, run('applySyntaxChanges', [null, []], D.applySyntaxChanges));
    push(M, run('applySyntaxChanges', [{ ...syntaxes[0], changes: [{ year: 1 }] }, [{ parameter: 'order', from: 'SOV', to: 'VSO', year: 2 }, { parameter: 'adposition', from: 'x', to: 'mixed' },
        { parameter: 'adposition', from: 'mixed', to: 'preposition' }, { parameter: 'freedom', from: 'free', to: 'rigid' }, { parameter: 'order', to: 'XYZ' }, { parameter: 'freedom', to: 'free' }]], D.applySyntaxChanges));
    push(M, run('formatSyntaxChanges', [[]], D.formatSyntaxChanges));
    push(M, run('formatSyntaxChanges', [[{ parameter: 'adposition', from: 'a', to: 'b', year: 3, cause: 'x', note: 'n' }, { parameter: 'weird', year: -12345 }]], D.formatSyntaxChanges));
}

// ---------------------------------------------------------------------------------------------------------------
// sentence
// ---------------------------------------------------------------------------------------------------------------
if (doing('sentence')) {
    const M = 'sentence';
    const S = await import('../../js/engine/text/sentence.js');
    push(M, run('SENTENCES', [], () => S.SENTENCES));
    push(M, run('READER_ALPHABET', [], () => [...S.READER_ALPHABET]));
    const glosses = new Set(S.SENTENCES.flatMap((x) => (x.words || x.clauses.flat()).map((w) => w.gloss)));
    glosses.add('nothing-here');
    const custom = [
        { id: 'c1', english: 'x', words: [{ gloss: 'two', role: 'modifier', cell: null }, { gloss: 'nothing-here', role: 'subject', cell: 'NOM.SG' }, { gloss: 'see', role: 'verb', cell: 'PRS.3SG', extra: 1 },
            { gloss: 'and', role: 'particle' }, { gloss: 'white', role: 'modifier', cell: null }, { gloss: 'stone', role: 'object', cell: 'ACC.PL' }, { gloss: 'but', role: 'particle', cell: null }, { gloss: 'fire', role: 'other', cell: '' }] },
        { id: 'c2', english: 'y', note: 'n', clauses: [] },
        { id: 'c3', words: [] },
        { id: 'c4', english: 'z', clauses: [[{ gloss: 'nothing-here', role: 'subject' }], [{ gloss: 'woman', role: 'object', cell: 'ACC.SG' }, { gloss: 'go', role: 'verb', cell: 'IMP.2SG' }]] },
    ];
    const SYN = [null, { adjective: 'NAdj' }, { adjective: 'AdjN' }, { adjective: 'mixed', adjectiveWas: 'NAdj' }, { adjective: 'mixed' }];
    paradigmSets.forEach((ps, i) => {
        const live = states.get(LANGS[ps.live]);
        const rom = statesList[ps.live].romanisation;
        const ex = new Set(Object.values(ps.paradigm.classes).map((c) => c.exemplarId));
        const es = ps.entries.filter((e) => glosses.has(e.gloss) || ex.has(e.id));
        const pk = pack(es);
        // variants of the categories that put markers before the stem
        const cats = ps.paradigm.categories;
        const paradigm = i % 3 === 1 ? { ...ps.paradigm, categories: { ...cats, personPosition: 'prefix' } } : i % 3 === 2 ? { ...ps.paradigm, categories: { ...cats, nounClassPrefix: true } } : ps.paradigm;
        const state = (p, e, sy) => ({ paradigm: p ?? undefined, entries: unpack(e), phonotactics: ps.pt, romanisation: live.romanisation, syntax: sy ?? undefined });
        // inflect: every word of a class in every cell of its class, by index
        const g4 = derive('parity', 'sentence', String(i));
        const pairs = [];
        es.forEach((e, k) => {
            const c = e.class && paradigm.classes[e.class];
            const cells = c ? Object.keys(c.cells) : ['NOM.SG', null];
            for (const cell of cells) if (g4.bool(c ? 0.5 : 0.2)) pairs.push([k, cell]);
            if (g4.bool(0.05)) pairs.push([k, 'NOPE.1SG']);
        });
        push(M, run('inflect', [pk, pairs, paradigm, ps.pt], (p, prs, pa) => { const st = state(pa, p, ps.syntax); return prs.map(([k, cell]) => S.inflect(st.entries[k], cell, st)); }));
        push(M, run('inflect', [pk, [[0, 'NOM.SG'], [-1, 'NOM.SG']], null, ps.pt], (p, prs, pa) => { const st = state(pa, p, ps.syntax); return prs.map(([k, cell]) => S.inflect(st.entries[k], cell, st)); }));
        const syntax = ps.syntax ? { ...ps.syntax, ...(SYN[i % SYN.length] || {}) } : null;
        for (const order of [null, 'SOV', 'VSO', 'OVS', 'OSV', 'XYZ'].filter((_, j) => j === 0 || (i + j) % 3 === 0)) {
            const optSyn = i % 4 === 0 ? { ...syntax, adjective: 'NAdj' } : null;
            push(M, run('renderAll', [pk, paradigm, ps.pt, rom, syntax, order, optSyn], (p, pa, pt, r, sy, o, os) => S.renderAll(state(pa, p, sy), { order: o ?? undefined, syntax: os ?? undefined })));
        }
        for (const c of custom) push(M, run('renderSentence', [pk, paradigm, ps.pt, rom, syntax, c, null, null], (p, pa, pt, r, sy, sn) => S.renderSentence(state(pa, p, sy), sn)));
        if (ps.live === i || i < statesList.length) {
            const st = statesList[ps.live];
            const first = pack(st.entries.slice(0, 400));
            for (const surv of [st.erosion?.survival ?? null, 0.9, 0.6, 0.2, null]) {
                push(M, run('describeLanguage', [st.inventory, st.phonotactics, first, surv], (inv, pt, p, sv) => S.describeLanguage({ inventory: inv, phonotactics: pt, entries: unpack(p), erosion: sv == null ? undefined : { survival: sv } })));
            }
        }
    });
    // readerSafe on every word of every state, on whole lines, and on odd strings
    for (const st of statesList) {
        const ipas = st.entries.map((e) => e.ipa).filter(Boolean);
        push(M, run('readerSafe', [ipas], (xs) => xs.map(S.readerSafe)));
        push(M, run('readerSafe', [[ipas.slice(0, 40).join(' '), ipas.slice(40, 80).join('  \t\n'), ` ${ipas.slice(80, 90).join(' \u00A0 ')}  `]], (xs) => xs.map(S.readerSafe)));
    }
    push(M, run('readerSafe', [['', '   ', 't\u0361s\u02E5a\u02E9', 'p\u02B0a\u0303 \u0253\u0257 q\u0294a', 'a\u3000b\uFEFFc\u2028d', '\uD83D\uDE00 x', 'ab\u0361', 'a\u200Bb']], (xs) => xs.map(S.readerSafe)));
}

/**
 * Every phoneme in a module's cases (arguments and outputs) written once, in the file's `phonemes`, and `{"$ph": i}` in its
 * place (engine/src/parity/mod.rs decodes the arguments and encodes the Rust output the same way before comparing).
 */
function encode(cases) {
    const index = new Map(), list = [];
    const isPh = (x) => x && typeof x === 'object' && !Array.isArray(x) && typeof x.ipa === 'string' && (x.type === 'C' || x.type === 'V') && x.f && typeof x.f === 'object';
    const enc = (x) => {
        if (Array.isArray(x)) return x.map(enc);
        if (isPh(x)) {
            const k = JSON.stringify(x);
            if (!index.has(k)) { index.set(k, list.length); list.push(x); }
            return { $ph: index.get(k) };
        }
        if (x && typeof x === 'object') { const o = {}; for (const [k, v] of Object.entries(x)) o[k] = enc(v); return o; }
        return x;
    };
    const cs = cases.map((c) => ({ fn: c.fn, args: enc(c.args), out: enc(c.out) }));
    return { phonemes: list, cases: cs };
}
for (const m of ALL) {
    if (!doing(m) || !out[m]) continue;
    const { phonemes, cases } = encode(out[m]);
    const file = path.join('target/engine-parity', `${m}.json`);
    fs.mkdirSync(path.dirname(file), { recursive: true });
    const fd = fs.openSync(file, 'w');
    fs.writeSync(fd, `{"module":${JSON.stringify(m)},"phonemes":${JSON.stringify(phonemes)},"cases":[`);
    cases.forEach((c, i) => fs.writeSync(fd, (i ? ',' : '') + JSON.stringify(c)));
    fs.writeSync(fd, ']}');
    fs.closeSync(fd);
    console.log(`${m}: ${cases.length} cases -> ${file}`);
}
