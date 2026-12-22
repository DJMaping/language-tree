/**
 * Lastnu: the language everyone uses, built from its sources.
 *
 *   node scripts/build-lastnu.js        (npm run lastnu)
 *
 * DJ, 31 Oct 2026: "kind of built like Esperanto is, where it's a mix of
 * different languages, but it's based on one kind of, and is made to be
 * simple and easy for lots of people to learn"; based on Lycroan; "the
 * language that everyone uses, so many things will go into that language and
 * then back out into others, like the word for Internet ... It may have
 * originate in one language and then add to it."
 *
 * Lastnu is constructed (the chart: born about 1700, kind "constructed",
 * its sources as extraParents, Lycroan its lexifier). Built the way the
 * a-posteriori auxiliary languages were:
 *
 *   ROOTS   each meaning's root from one source as it stood when Lastnu was
 *           made: eight in ten from the lexifier (about three quarters of
 *           Esperanto's roots are Romance), the rest from the other sources
 *           by their weights; fitted to one plain sound system (the
 *           consonants most of Earth's large languages share, five vowels,
 *           no tone, no length), clipped to two syllables at most, and a
 *           root already taken by another meaning gives way to the next
 *           source, as a planned language keeps its roots apart;
 *   GRAMMAR one ending for each thing and no exceptions, drawn once: a
 *           vowel that marks a noun, another an adjective, another an
 *           adverb (Esperanto -o, -a, -e); one plural ending; one ending
 *           for each tense and one for a command, the same for every
 *           person (Esperanto -as, -is, -os, -u); no case, no gender, no
 *           agreement; subject, verb, object; spelled as it is said;
 *   MODERN  a modern thing's word born where the thing was first made or
 *           named (data/lastnu-origins.json) is that people's word, fitted
 *           to Lastnu; anything else is coined in Lastnu from its own roots
 *           (iron + road). Every family borrows its modern words from here
 *           (js/engine/lexicon/modern.js), and the people a word was born
 *           with keep their own.
 *
 * Written to data/lastnu.json: `roots` and `words` (what the families
 * borrow), and `language`, the whole of Lastnu as the app shows it (its
 * dictionary, its grammar for the translator, its spelling). A modern word
 * born in another language needs that language's own word, which it coins
 * only once it is known as the word's birthplace, so the build runs itself
 * a second time when a road is new.
 */

import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { stateInWorld } from './world.js';
import { parseWord, wordToIpa } from '../js/engine/features.js';
import { repairHiatus, syllabify } from '../js/engine/phonology/phonotactics.js';
import { adapt } from '../js/engine/contact.js';
import { derive } from '../js/engine/rng.js';
import { MODERN, MODERN_PARTS } from '../js/engine/lexicon/modern.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = (rel, fallback = null) => { try { return JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8')); } catch { return fallback; } };
const doc = read('data/languages.json');
const node = doc.languages.find((l) => l.id === 'lastnu');
if (!node) { console.log('No Lastnu on the chart.'); process.exit(0); }
const born = node.born ?? 1700;
const sources = (node.extraParents || []).filter((p) => p.role === 'source' || p.role === 'lexifier')
    .map((p) => ({ id: p.id, role: p.role, weight: p.weight ?? 1, state: stateInWorld(p.id, born) }))
    .filter((s) => s.state);
if (!sources.length) { console.log('None of Lastnu’s sources has an engine yet.'); process.exit(1); }
const base = sources.find((s) => s.role === 'lexifier') || [...sources].sort((a, b) => b.weight - a.weight)[0];
const others = sources.filter((s) => s !== base);
const BASE_SHARE = 0.8;
const origins = read('data/lastnu-origins.json', { origins: {} }).origins || {};
const previous = read('data/lastnu.json', {});

/**
 * The plain international system: the consonants found in most of Earth's
 * larger languages and five vowels, no tone, no length. Plain syllables: at
 * most two consonants before a vowel, of the kinds most languages allow (pr,
 * tr, st...), and one after it.
 */
const inventory = { consonants: parseWord('pbtdkɡfvszʃhmnlrjw'), vowels: parseWord('aeiou') };
const phonotactics = {
    ...base.state.phonotactics,
    syllable: '(C)(C)V(C)',
    onset: { max: 2, sonorityMinDistance: 2, forbidden: [], repair: 'deletion',
        licensedExceptions: ['pr', 'tr', 'kr', 'br', 'dr', 'ɡr', 'pl', 'kl', 'bl', 'ɡl', 'fl', 'fr', 'st', 'sp', 'sk'] },
    nucleus: { diphthongs: [], longVowels: false },
    coda: { max: 1, allowed: ['n', 'l', 'r', 's', 'm', 'k', 't'], licensedExceptions: [] },
    stress: { rule: 'penultimate', label: 'always on the next to last syllable' },
};
const lastnu = { inventory, phonotactics };
const ph = (ipa) => parseWord(ipa);
const ipaOf = (form) => wordToIpa(form);

/**
 * The grammar: one ending for each thing, drawn once from Lastnu's own
 * sounds and then never varied. Three vowels mark noun, adjective and
 * adverb; a consonant the plural; vowel + consonant each tense; a vowel the
 * command.
 */
const g = derive('lastnu', 'grammar');
const V = g.shuffle(['a', 'e', 'i', 'o', 'u']);
const pluralC = g.pick(['s', 'n', 'l', 'r']);
const tenseC = g.pick(['s', 'n', 'l', 'r'].filter((c) => c !== pluralC));
const ENDINGS = {
    n: V[0], adj: V[1], adv: V[2],
    PL: pluralC,
    PRS: `${V[3]}${tenseC}`, PST: `${V[4]}${tenseC}`, FUT: `${V[0]}${tenseC}`, IMP: V[1],
};
const isVowel = (p) => p?.type === 'V';

/** Roots are clipped, as the auxiliary languages clipped theirs (Volapük vol from world, pük from speak). */
const clip = (form, n) => {
    const syl = syllabify(form, phonotactics);
    if (syl.length <= n) return form;
    const keep = syl.slice(0, n).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]);
    const next = syl[n]?.onset?.[0];
    return next && !syl[n - 1].coda.length && phonotactics.coda.allowed.includes(next.ipa) ? [...keep, next] : keep;
};
/** A content word's root: the source word fitted and clipped, a final vowel dropped so the ending can follow (Esperanto dom-o, grand-a). */
/** No doubled consonants: Lastnu is said as it is spelled, one consonant at a time. */
const single = (form) => form.filter((p, i) => !(i > 0 && p.type === 'C' && form[i - 1].ipa === p.ipa));
const rootOf = (form, n = 2) => {
    let r = single(clip(adapt(form, lastnu), n));
    // a final vowel gives way to the ending only where one consonant is then left to end the root (dom-o, never palsr-o)
    if (r.length > 2 && isVowel(r[r.length - 1]) && !isVowel(r[r.length - 2]) && isVowel(r[r.length - 3])) r = r.slice(0, -1);
    // (a root's last consonant is never left closing a syllable: every ending begins with a vowel)
    return r;
};
const withEnding = (r, ending) => repairHiatus([...r, ...ph(ending)], phonotactics);
// nouns, adjectives and adverbs carry their ending; a verb is its root, and every tense adds its own ending
const formOf = (pos, r) => (pos === 'n' ? withEnding(r, ENDINGS.n) : pos === 'adj' ? withEnding(r, ENDINGS.adj) : pos === 'adv' ? withEnding(r, ENDINGS.adv) : r);
const CONTENT = new Set(['n', 'v', 'adj', 'adv']);

// ── the dictionary ───────────────────────────────────────────────────────────
const liveOf = (st) => st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length && !String(e.id).startsWith('modern:') && e.domain !== 'modern'
    // (a loan narrowed to one kind of the thing, "house (grand)", is no meaning of its own: lexicon/settle.js)
    && e.settled?.fate !== 'narrowed');
const byGlossOf = new Map(sources.map((s) => { const m = new Map(); for (const e of liveOf(s.state)) if (!m.has(e.gloss) || (e.core && !m.get(e.gloss).core)) m.set(e.gloss, e); return [s.id, m]; }));
const glosses = [...byGlossOf.get(base.id).keys()];
for (const s of others) for (const gl of byGlossOf.get(s.id).keys()) if (!byGlossOf.get(base.id).has(gl) && !glosses.includes(gl)) glosses.push(gl);

/**
 * A rebuild keeps the words it made before (DJ, 31 Oct 2026, a third wave of
 * meanings: the words a language has stay as they are). Each meaning the last
 * build had is made first, in that build's order, and keeps its root while its
 * source word is the same; the new meanings come after, from the roots left.
 * Without this a new meaning early in the lexifier's list took a root an old
 * one had, and one in eight of Lastnu's words moved.
 */
const indexOf = (id) => +String(id).replace(/^lastnu:/, '');
const before = new Map((previous.language?.entries || []).filter((e) => /^lastnu:\d+$/.test(String(e.id))).map((e) => [e.gloss, e]));
const rank = (gl) => (before.has(gl) ? indexOf(before.get(gl).id) : Infinity);
const ordered = [...glosses].map((gl, k) => [gl, k]).sort((a, b) => rank(a[0]) - rank(b[0]) || a[1] - b[1]).map(([gl]) => gl);
let nextId = before.size ? Math.max(...[...before.values()].map((e) => indexOf(e.id))) + 1 : 0;
let kept = 0;

const takenRoots = new Map();   // root ipa -> gloss
const entries = [];
const roots = {};
let fromBase = 0;
for (const gloss of ordered) {
    const i = before.has(gloss) ? indexOf(before.get(gloss).id) : nextId++;
    const rng = derive('lastnu', 'root', gloss);
    // (the last build's word, where its source still says the same)
    const was = before.get(gloss);
    const wasSource = was && sources.find((s) => s.id === was.from);
    const wasWord = wasSource && byGlossOf.get(wasSource.id).get(gloss);
    let keep = null;
    if (wasWord && wasWord.ipa === was.sourceIpa && !takenRoots.has(was.ipa)) {
        const pos = wasWord.pos || 'n';
        for (const n of wasSource === base ? [2, 3, 4] : [2]) {
            const r = CONTENT.has(pos) ? rootOf(wasWord.form, n) : single(clip(adapt(wasWord.form, lastnu), n));
            if (r.length && ipaOf(formOf(pos, r)) === was.ipa) { keep = { s: wasSource, e: wasWord, pos, r }; break; }
        }
    }
    if (keep) kept += 1;
    // the sources in the order this meaning tries them: the lexifier eight times in ten, else the others by weight
    const order = [];
    const pool = [...others];
    const baseFirst = rng.bool(BASE_SHARE);
    if (baseFirst) order.push(base);
    while (pool.length) { const s = rng.pickWeighted(pool, (x) => x.weight); order.push(s); pool.splice(pool.indexOf(s), 1); }
    if (!baseFirst) order.push(base);
    let chosen = keep, fallback = null;
    for (const s of keep ? [] : order) {
        const e = byGlossOf.get(s.id).get(gloss);
        if (!e) continue;
        const pos = e.pos || 'n';
        // a word another meaning has: the lexifier's kept a syllable longer before another source is tried
        // (one root under two endings is no clash: Esperanto virin-o "woman", virin-a "womanly")
        for (const n of s === base ? [2, 3, 4] : [2]) {
            const r = CONTENT.has(pos) ? rootOf(e.form, n) : single(clip(adapt(e.form, lastnu), n));
            if (!r.length) continue;
            const cand = { s, e, pos, r };
            fallback ??= cand;
            if (!takenRoots.has(ipaOf(formOf(pos, r)))) { chosen = cand; break; }
        }
        if (chosen) break;
    }
    chosen ??= fallback;
    if (!chosen) continue;
    const { s, e, pos, r } = chosen;
    const form = formOf(pos, r);
    takenRoots.set(ipaOf(form), gloss);
    if (s === base) fromBase += 1;
    const entry = {
        id: `lastnu:${i}`, gloss, pos, ipa: ipaOf(form), root: ipaOf(r), core: !!e.core, domain: e.domain ?? null, rank: e.rank ?? 999,
        from: s.id, sourceIpa: e.ipa, ...(pos === 'n' ? { class: 'n1' } : pos === 'v' ? { class: 'v1' } : pos === 'pron' ? { class: 'pron' } : {}),
    };
    entries.push(entry);
    roots[gloss] = { ipa: entry.root, from: s.id, sourceIpa: e.ipa, form: r };
}

// ── the modern words: born somewhere, taken into Lastnu, lent to everyone ──────
const words = {};
const pending = [];
for (const m of MODERN) {
    const o = origins[m.gloss];
    if (o) {
        let st = null;
        try { st = stateInWorld(o.from, Math.max(m.year, born) + 1) || stateInWorld(o.from, 1765); } catch { st = null; }
        const e = st?.entries.find((x) => x.gloss === m.gloss && !x.retired && !x.paradigm);
        // the birthplace's own word: not one it borrowed from Lastnu (on a first build it has not yet been told it is the birthplace)
        if (e && !e.loan) {
            const r = single(clip(adapt(e.form, lastnu), 3));
            const form = isVowel(r[r.length - 1]) ? r : withEnding(r, ENDINGS.n);
            words[m.gloss] = { ipa: ipaOf(form), from: o.from, sourceIpa: e.ipa, road: [o.from, 'lastnu'], earth: o.earth };
            continue;
        }
        if (e?.loan?.from === 'lastnu') pending.push(m.gloss);
    }
    // coined in Lastnu from its own roots, modifier then head (iron + road), the first clipped to one syllable
    const [a, b] = m.calque.map((gl) => roots[gl]);
    if (!a || !b) continue;
    const form = withEnding(repairHiatus([...clip(a.form, 1), ...b.form], phonotactics), ENDINGS.n);
    // (a birthplace still to coin its own keeps its name on the word, so the next build's languages know it)
    const waiting = pending.includes(m.gloss);
    words[m.gloss] = { ipa: ipaOf(form), from: waiting ? o.from : 'lastnu', ...(waiting ? { pending: true } : {}), parts: [`${m.calque[0]} (${a.from} ${a.sourceIpa})`, `${m.calque[1]} (${b.from} ${b.sourceIpa})`], road: waiting ? [o.from, 'lastnu'] : ['lastnu'] };
}
// Lastnu's dictionary has its modern words too
for (const [gloss, w] of Object.entries(words)) {
    entries.push({ id: `lastnu:modern:${gloss}`, gloss, pos: 'n', ipa: w.ipa, root: w.ipa, core: false, domain: 'modern', rank: 400, from: w.from, sourceIpa: w.sourceIpa ?? null, class: 'n1', road: w.road });
}

// ── the grammar as the app's translator reads it (js/engine/text/translate.js) ──
const exemplar = (cls) => entries.find((e) => e.class === cls && e.core) || entries.find((e) => e.class === cls);
const PERSONS = ['1SG', '2SG', '3SG', '1PL', '2PL', '3PL'];
const nEx = exemplar('n1'), vEx = exemplar('v1');
const cellsN = nEx ? { 'NOM.SG': nEx.ipa, 'NOM.PL': ipaOf(withEnding(ph(nEx.ipa), ENDINGS.PL)) } : {};
const cellsV = {};
if (vEx) {
    for (const t of ['PRS', 'PST', 'FUT']) for (const p of PERSONS) cellsV[`${t}.${p}`] = ipaOf(withEnding(ph(vEx.ipa), ENDINGS[t]));
    cellsV['IMP.2SG'] = cellsV['IMP.2PL'] = ipaOf(withEnding(ph(vEx.ipa), ENDINGS.IMP));
}
const count = (cls) => entries.filter((e) => e.class === cls).length;
const paradigm = {
    categories: {
        type: 'agglutinative', typeNote: 'One ending for each thing and no exceptions, as the planned languages have it (Esperanto).',
        alignment: 'nom-acc', gender: 'none', genders: [], cases: ['NOM'], numbers: ['SG', 'PL'], tenses: ['PRS', 'PST', 'FUT'], persons: PERSONS,
        personPosition: 'none', tensePosition: 'suffix', agreement: 'none', nounClassPrefix: false,
        classifiers: null, pronouns: { clusivity: false, polite: null, subject: null }, articles: { definite: null, indefinite: null },
        moods: { imperative: { sg: 'own', pl: 'own' }, prohibitive: { neg: 'normal', verb: 'imperative' }, irrealis: { series: null, hortative: false } },
    },
    classes: {
        n1: { pos: 'n', exemplarId: nEx?.id, members: count('n1'), cells: cellsN },
        v1: { pos: 'v', exemplarId: vEx?.id, members: count('v1'), cells: cellsV },
        // pronouns never change
        pron: { pos: 'pron', exemplarId: null, members: count('pron'), cells: {} },
    },
};
const syntax = {
    ...(base.state.syntax || {}), changes: [],
    order: 'SVO', headFinal: false, freedom: 'rigid', dominant: true, negation: 'before', polar: 'intonation', adposition: 'preposition',
    genitive: 'NGen', relative: 'NRel', complementiser: 'initial', auxiliary: 'AuxV', question: 'initial', manner: 'VAdv',
    adjective: 'AdjN', numeral: 'NumN', demonstrative: 'DemN',
};

const out = {
    _readme: 'Built by scripts/build-lastnu.js (npm run lastnu): Lastnu, the language everyone uses, from its sources as they stood when it was made, Lycroan its lexifier. `roots` and `words` are what every family borrows (js/engine/lexicon/modern.js: a modern word\'s `from` is the people it was born with, who keep their own); `language` is the whole of Lastnu as the app shows it. Not canon until DJ locks it.',
    born,
    sources: sources.map((s) => ({ id: s.id, weight: s.weight, ...(s === base ? { lexifier: true } : {}) })),
    grammar: { endings: ENDINGS, note: 'noun, adjective and adverb by their vowel; plural, tenses and the command by one ending each, the same for every person; no case, gender or agreement' },
    roots: Object.fromEntries(Object.entries(roots).filter(([gl]) => MODERN_PARTS.includes(gl)).map(([gl, r]) => [gl, { ipa: r.ipa, from: r.from, sourceIpa: r.sourceIpa }])),
    words,
    language: {
        name: 'Lastnu', born,
        consonants: inventory.consonants.map((x) => x.ipa), vowels: inventory.vowels.map((x) => x.ipa),
        phonotactics, syntax, paradigm, entries,
    },
};
fs.writeFileSync(path.join(root, 'data/lastnu.json'), `${JSON.stringify(out, null, 1)}\n`);
const born2 = Object.values(words).filter((w) => w.from !== 'lastnu').length;
const baseHas = glosses.filter((gl) => byGlossOf.get(base.id).has(gl)).length;
console.log(`Wrote data/lastnu.json: ${entries.length} words; of the ${baseHas} meanings ${base.id} has, ${Math.round((100 * fromBase) / Math.max(1, baseHas))}% from it (the rest of the ${glosses.length} from the other sources); ${Object.keys(words).length} modern words, ${born2} born in another language; ${kept} of the last build's ${before.size} words kept.`);
console.log(`Endings: noun -${ENDINGS.n}, adjective -${ENDINGS.adj}, adverb -${ENDINGS.adv}, plural -${ENDINGS.PL}, present -${ENDINGS.PRS}, past -${ENDINGS.PST}, future -${ENDINGS.FUT}, command -${ENDINGS.IMP}.`);
for (const gl of ['water', 'house', 'internet', 'railway', 'car', 'telephone']) if (words[gl] || roots[gl]) console.log(`  ${gl.padEnd(12)} ${(words[gl] || entries.find((e) => e.gloss === gl))?.ipa}  ${words[gl] ? `(${words[gl].road.join(' > ')})` : ''}`);

/**
 * A road that is new: its birthplace did not yet know it was one, so it had
 * borrowed the word from the old Lastnu. Now that data/lastnu.json names it,
 * the birthplace coins its own; build once more to take that word.
 */
if (pending.length && !process.argv.includes('--second')) {
    console.log(`${pending.length} birthplace${pending.length === 1 ? '' : 's'} had borrowed the word back (${pending.slice(0, 6).join(', ')}${pending.length > 6 ? '...' : ''}): building again now that they coin their own.`);
    const r = spawnSync(process.execPath, ['--max-old-space-size=8000', path.join(root, 'scripts/build-lastnu.js'), '--second'], { cwd: root, stdio: 'inherit' });
    process.exit(r.status ?? 1);
}
void previous;
