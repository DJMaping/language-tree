/**
 * Exports what the translator reads, for the Rust port (translator/).
 *
 *   node --max-old-space-size=8192 scripts/translator-export.mjs --english
 *       -> data/sim/translator/english.json (everything language-independent:
 *          english.js tables, the concept list, the modern glosses)
 *
 *   node --max-old-space-size=8192 scripts/translator-export.mjs <langId> [--year 1765]
 *                                  [--js-out file --corpus file]
 *       -> data/sim/translator/<id>.json: the language as the translator
 *          reads it (entries, the paradigm's cells, the syntax, the segments
 *          the spelling is made of, the calendar's months, each noun's
 *          classifier, the pieces of derive() the translator draws), built
 *          with the engine exactly as the app does (scripts/world.js).
 *          With --js-out and --corpus it also runs js/engine/text/translate.js
 *          over the corpus (a JSON array of English strings) and writes the
 *          reference output the Rust port is compared with.
 *
 * Rust does not rebuild the language: it reads these tables. Two small
 * helpers it does carry, because they act on forms the translator makes at
 * render time (a verb with "not" fused on, a noun with its article's ending):
 * repairHiatus and inflect (js/engine/text/sentence.js), over the exported
 * segments and paradigm cells.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { stateInWorld } from './world.js';
import { vowel, consonant, wordToIpa, sonorityOf } from '../js/engine/features.js';
import { spellEntry } from '../js/engine/phonology/romanise.js';
import { classifierOf } from '../js/engine/morphology/classifiers.js';
import { subjectAgreement } from '../js/engine/morphology/type-measure.js';
import { monthNames } from '../js/engine/lexicon/calendar.js';
import { derive } from '../js/engine/rng.js';
import { translate, analyseEnglish } from '../js/engine/text/translate.js';
import { conceptList } from '../js/engine/lexicon/swadesh.js';
import { MODERN } from '../js/engine/lexicon/modern.js';
import { SENSES, MORE_SYNONYMS, VERB_SENSES, NOUN_SENSES, ADJ_SENSES } from '../js/engine/text/english.js';
import { ENGLISH_MONTHS } from '../js/engine/lexicon/calendar.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const OUT = path.join(root, 'data/sim/translator');

/**
 * The module-private tables of translate.js (the irregular verbs, the pronouns, the prepositions, the word sets), read out of its
 * source as the JavaScript literals they are, so the Rust port starts from the very same data, not a copy typed by hand.
 */
function privateTables() {
    const src = fs.readFileSync(path.join(root, 'js/engine/text/translate.js'), 'utf8');
    const names = ['IRREGULAR_VERBS', 'IRREGULAR_PLURALS', 'SAME_PLURAL', 'ORDINALS', 'UNDONE', 'SAME_PAST', 'TWO_OBJECTS', 'PEOPLE_ADJS', 'PRONOUNS', 'PREPS', 'MOTION', 'SPEECH_TO',
        'TIME_WORDS', 'TIME_NOUNS', 'THERE_VERBS', 'TIME_LEAD', 'CAUSE_VERBS', 'CONJ', 'SUBORDINATE', 'LINK_WORDS', 'COPULAR', 'WH', 'NUMBERS', 'QUANT', 'ADDRESSED', 'INTERJ',
        'DEFAULT_SENSE', 'SYNONYMS', 'EVIDENCE_WORDS', 'IRREGULAR_DEGREE', 'COMP_VERBS', 'REL_WORDS', 'AUX', 'DETS', 'CONTENT_NOUNS', 'TELL_VERBS', 'STATE_PARTICIPLES', 'PURE_PAST',
        'NAME_LEADS', 'NAME_KINDS', 'UNITS', 'ROLE_WORDS', 'APPROX', 'PERSON_OF', 'SHORT', 'PEOPLE', 'PEOPLE_DOMAINS', 'TEENS', 'TENS', 'ORD_UNITS', 'ORD_TEENS', 'ORD_TENS'];
    const out = {};
    for (const name of names) {
        const at = src.search(new RegExp('^(?:export )?const ' + name + ' = ', 'm'));
        if (at < 0) throw new Error('no table ' + name);
        let i = src.indexOf('=', at) + 1;
        const start = i;
        let depth = 0, q = null;
        for (; i < src.length; i++) {
            const c = src[i];
            if (q) { if (c === '\\') i++; else if (c === q) q = null; continue; }
            if (c === "'" || c === '"' || c === '`') { q = c; continue; }
            if (c === '/' && src[i + 1] === '/') { while (src[i] !== '\n') i++; continue; }
            if ('([{'.includes(c)) depth++;
            else if (')]}'.includes(c)) depth--;
            else if (c === ';' && depth === 0) break;
        }
        const v = new Function('return ' + src.slice(start, i))();
        out[name] = v instanceof Set ? { set: [...v] } : Array.isArray(v) ? { list: v } : { map: Object.entries(v) };
    }
    return out;
}

export function exportEnglish() {
    fs.mkdirSync(OUT, { recursive: true });
    const data = {
        tables: privateTables(),
        senses: SENSES, moreSynonyms: MORE_SYNONYMS, verbSenses: VERB_SENSES, nounSenses: NOUN_SENSES, adjSenses: ADJ_SENSES,
        concepts: conceptList(5000).map((c) => [c.gloss, c.pos]),
        modern: MODERN.map((m) => m.gloss),
        months: ENGLISH_MONTHS,
    };
    fs.writeFileSync(path.join(OUT, 'english.json'), JSON.stringify(data));
    return data;
}

/** The language as the translator reads it. */
export function exportLanguage(st) {
    const segs = [], segIndex = new Map();
    const spellSeg = (ph) => st.romanisation.spell([ph]);
    const keyOf = (ph) => `${ph.ipa}\u0001${ph.type}\u0001${JSON.stringify(ph.f)}`;
    const pending = [];
    const seg = (ph) => {
        const k = keyOf(ph);
        let i = segIndex.get(k);
        if (i == null) {
            i = segs.length; segIndex.set(k, i);
            const f = ph.f || {};
            segs.push({ i: ph.ipa, t: ph.type, s: spellSeg(ph), h: f.height ?? 0, r: !!f.round, b: f.back ?? 0, st: f.stress || 0, so: sonorityOf(ph),
                pl: f.place ?? null, pal: !!f.palatalised, lab: !!f.labialised, asp: !!f.aspirated, lg: -1 });
            if (ph.type === 'V') pending.push([i, ph]);
        }
        return i;
    };
    const form = (f) => (f || []).map(seg);

    const entries = st.entries.map((e) => {
        const o = {
            id: e.id, gloss: e.gloss, pos: e.pos, form: form(e.form), ipa: e.ipa ?? wordToIpa(e.form || []),
            sp: spellEntry(st, e) || null,
        };
        if (e.core) o.core = 1;
        if (e.retired) o.retired = 1;
        if (e.paradigm) o.paradigm = 1;
        if (e.class != null) o.class = e.class;
        if (e.article) o.article = e.article;
        if (e.mood) o.mood = e.mood;
        if (e.bound) o.bound = e.bound;
        if (e.classifier) o.classifier = e.classifier;
        if (e.domain) o.domain = e.domain;
        if (e.gender) o.gender = e.gender;
        if (e.compoundOf?.incorporated) o.incorp = { head: e.compoundOf.head, modifier: e.compoundOf.modifier };
        if (e.derivedFrom?.affix) o.derivedFrom = { affix: e.derivedFrom.affix, base: e.derivedFrom.base };
        return o;
    });
    // each noun's classifier, as the language counts it (morphology/classifiers.js; needs the whole lexicon, so precomputed)
    const sys = st.paradigm?.categories?.classifiers;
    if (sys) {
        const byId = new Map(st.entries.map((e) => [e.id, e]));
        st.entries.forEach((e, k) => { if (e.pos === 'n') { const c = classifierOf(e, sys, byId); if (c) entries[k].clf = c; } });
    }
    const classes = {};
    for (const [k, c] of Object.entries(st.paradigm?.classes || {})) {
        classes[k] = { pos: c.pos, members: c.members ?? 0, exemplarId: c.exemplarId, cells: Object.fromEntries(Object.entries(c.cells || {}).map(([cell, x]) => [cell, form(x.form)])) };
    }
    const months = monthNames(st).map((m) => (m.missing ? { missing: 1, english: m.english } : { english: m.english, meaning: m.meaning, form: form(m.form), ipa: m.ipa, sp: m.spelling }));
    const clfWords = {};
    for (const c of ['GEN', ...(sys?.classes || [])]) { const w = st.entries.find((e) => e.classifier === c && !e.retired); if (w) clfWords[c] = w.id; }
    const syntax = { ...(st.syntax || {}) };
    delete syntax.changes;
    // the two draws the translator takes from derive() (relativeStrategy, complementiserFor), exported to check the Rust copy of the generator
    const r = derive(`${st.langId}`, 'relative-clause');
    // (checks of the generator itself, for the Rust copy: the language's own streams and the awkward strings: empty, accented, an astral letter, a long one)
    const rngCheck = [[`${st.langId}`, 'relative-clause'], [`${st.langId}`, 'complementiser'], [`${st.langId}`, ''], ['', ''], ['\u00e9'], ['a\u{1F600}b', 'z'], ['x'.repeat(500), st.langId], [`${st.langId}`, 'caf\u00e9', '\u4e2d\u6587']]
        .map((parts) => { const d = derive(...parts); return { parts, floats: [d.float(0, 1), d.float(0, 1), d.float(0, 1), d.float(0, 1)] }; });
    const rng = { relative: [r.float(0, 1), r.float(0, 1)], complementiser: derive(`${st.langId}`, 'complementiser').float(0, 1) };

    // the glides, the trill and the long vowel repairHiatus and absorbGlides make
    const aux = { j: seg(consonant({ place: 'palatal', manner: 'approximant', voice: true })), w: seg(consonant({ place: 'labiovelar', manner: 'approximant', voice: true })), trill: seg(consonant({ place: 'alveolar', manner: 'trill', voice: true })) };
    while (pending.length) { const [i, ph] = pending.pop(); segs[i].lg = seg(vowel({ ...ph.f, long: true })); }
    return {
        langId: st.langId, segs, entries, categories: st.paradigm?.categories || {}, classes, syntax,
        pt: { diphthongs: st.phonotactics?.nucleus?.diphthongs || [], longVowels: st.phonotactics?.nucleus?.longVowels !== false },
        months, clfWords, rich: !!subjectAgreement(st).rich, rng, rngCheck, aux,
    };
}

function arg(name) { const k = process.argv.indexOf(name); return k >= 0 ? process.argv[k + 1] : null; }

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
    if (process.argv.includes('--analysis')) {
        // the language-independent half: analyseEnglish over a corpus, as JSON, for checking the Rust analysis against it
        const sentences = JSON.parse(fs.readFileSync(arg('--corpus'), 'utf8'));
        // (the phrase a question asks about is the same object as the clause's subject, object or predicate: mark it, so the Rust copy can tell)
        const markWh = (o, seen = new Set()) => {
            if (!o || typeof o !== 'object' || seen.has(o)) return;
            seen.add(o);
            if (o.whNP && typeof o.whNP === 'object') o.whNP.isWh = true;
            for (const v of Array.isArray(o) ? o : Object.values(o)) markWh(v, seen);
        };
        const out = sentences.map((x) => { try { const a = analyseEnglish(x); markWh(a); return a; } catch (e) { return { error: String(e.message).slice(0, 200) }; } });
        const t0 = process.hrtime.bigint();
        for (const x of sentences) { try { analyseEnglish(x); } catch { /* the same */ } }
        const ms = Number(process.hrtime.bigint() - t0) / 1e6;
        fs.writeFileSync(arg('--analysis-out'), JSON.stringify({ ms, out }, (k, v) => (v instanceof Set ? [...v] : v)));
        console.error(`analysed ${sentences.length} sentences`);
    } else if (process.argv.includes('--english')) {
        exportEnglish();
        console.log('wrote english.json');
    } else {
        const id = process.argv[2];
        const year = +(arg('--year') || 1765);
        const t0 = Date.now();
        const st = stateInWorld(id, year);
        if (!st) { console.error(`no language ${id}`); process.exit(1); }
        console.error(`built ${id} in ${Date.now() - t0} ms`);
        fs.mkdirSync(OUT, { recursive: true });
        const data = exportLanguage(st);
        fs.writeFileSync(path.join(OUT, `${id}.json`), JSON.stringify(data));
        console.error(`wrote ${id}.json (${data.entries.length} entries)`);
        const jsOut = arg('--js-out'), corpus = arg('--corpus');
        if (jsOut && corpus) {
            const sentences = JSON.parse(fs.readFileSync(corpus, 'utf8'));
            const t1 = process.hrtime.bigint();
            const out = sentences.map((s) => {
                try {
                    const r = translate(st, s);
                    return { spelling: r.sentences.map((x) => x.spelling), ipa: r.sentences.map((x) => x.ipa), gloss: r.sentences.map((x) => x.gloss), missing: [...r.missing].sort() };
                } catch (e) { return { error: String(e.message).slice(0, 200) }; }
            });
            const ms = Number(process.hrtime.bigint() - t1) / 1e6;
            fs.writeFileSync(jsOut, JSON.stringify({ lang: id, ms, perSentenceMs: ms / sentences.length, out }));
            console.error(`js translated ${sentences.length} sentences in ${ms.toFixed(0)} ms`);
        }
    }
}
