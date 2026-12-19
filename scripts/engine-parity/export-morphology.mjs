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
