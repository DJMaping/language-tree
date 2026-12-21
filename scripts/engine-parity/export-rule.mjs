/**
 * Parity export for js/engine/soundchange/rule.js and its fixtures (grimm.js, latin-spanish.js):
 *   node scripts/engine-parity/export-rule.mjs [out.json] [--lang a,b,...]
 * Every rule the families' edges hold (scripts/world.js), every rule the catalogue builds on real inventories, and a
 * hand-made set for the odd paths, each applied to a batch of real words (paradigm cells too) with their real
 * {rootId, rank, domain, pos, diffusionKey}. Then formatRule/ruleLine/makeRule, and the two fixtures run as chains.
 */
import * as R from '../../js/engine/soundchange/rule.js';
import { CATALOGUE } from '../../js/engine/soundchange/catalogue.js';
import { parseWord, wordToIpaStressed } from '../../js/engine/features.js';
import { markStress } from '../../js/engine/phonology/phonotactics.js';
import { derive } from '../../js/engine/rng.js';
import { GRIMM_VERNER, GRIMM_CASES, GRIMM_RULES, VERNER_RULE } from '../../js/engine/soundchange/fixtures/grimm.js';
import { LATIN_SPANISH_RULES, LATIN_SPANISH_CASES, ORDERING_PAIRS } from '../../js/engine/soundchange/fixtures/latin-spanish.js';
import { run, write, plain, YEAR } from './plain.mjs';
import { stateInWorld, projectInWorld } from '../world.js';

const li = process.argv.indexOf('--lang');
const langs = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'trian', 'old-dahen', 'marame', 'anymnan', 'hyian', 'mylanese', 'pifanobi', 'duhmi'];
const g = derive('parity', 'rule', 'inputs');
const cases = [];

// ── words: real entries and paradigm cells, with their contexts ──────────────────────────────────────────────
const words = [];
const states = [];
const rules = new Map();
for (const id of langs) {
    const st = stateInWorld(id, YEAR);
    states.push(st);
    for (const e of st.entries) if (e.form?.length) words.push({ form: e.form, ctx: { rootId: e.id, rank: e.rank, domain: e.domain, pos: e.pos } });
    for (const [cid, cls] of Object.entries(st.paradigm?.classes || {})) {
        for (const [key, cell] of Object.entries(cls.cells || {})) if (cell.form?.length) words.push({ form: cell.form, ctx: { rootId: `para:${cid}:${key}`, rank: 50, diffusionKey: cls.exemplarId } });
    }
    const p = projectInWorld(id);
    for (const k of Object.keys(p.serialise().edges || {})) {
        const cs = p.changeSetOf(k);
        for (const r of cs?.rules || []) rules.set(JSON.stringify(r), r);
    }
}
console.log(`${words.length} words, ${rules.size} edge rules`);

// ── rules the catalogue builds on real inventories (every shape the generator emits) ───────────────────────
const built = [];
for (const st of states) {
    const probe = st.entries.filter((e) => e.form?.length).slice(0, 300);
    for (const t of CATALOGUE) {
        for (let k = 0; k < 3; k++) {
            let spec = null;
            try { spec = t.build(st.inventory, derive('parity', 'rule', st.langId, t.id, k), st.phonotactics, { probe, morphology: k ? 'isolating' : 'fusional', open: k === 2 }); } catch { spec = null; }
            if (!spec) continue;
            const r = R.makeRule({ ...spec, id: `${t.id}-${k}`, category: t.category, template: t.id, year: g.int(-3000, 1700) });
            const key = JSON.stringify({ ...r, id: 0, year: 0 });
            if (!built.some((b) => b.key === key)) built.push({ key, r });
        }
    }
}
console.log(`${built.length} catalogue-built rules`);

// ── the odd paths, by hand ───────────────────────────────────────────────────────────────────────────────────
const V = { type: 'V' }, C = { type: 'C' };
const odd = [
    { a: { seq: [V, { boundary: '#' }] }, b: { delta: { long: true } } },
    { a: { seq: [C, { not: { type: 'V' } }, {}] }, b: { swap: true } },
    { a: { seq: [C, { not: { type: 'V' } }, { stress: 'stressed' }] }, b: { empty: true } },
    { a: { seq: [V, { boundary: '#' }] }, b: { assimilate: { from: 'after', features: ['place'] } } },
    { a: { seq: [C, { any: [V, { boundary: '#' }] }] }, b: { assimilate: { from: 'after', features: ['height', 'voice'] } } },
    { a: { seq: [C, { any: [V, { boundary: '#' }] }] }, b: { delta: { type: 'V', height: 2 } } },
    { a: { seq: [{ boundary: '#' }] }, b: { set: 'a' } },
    { a: V, b: { assimilate: { from: 'before', features: ['back', 'round'], nearest: 'V' } } },
    { a: C, b: { assimilate: { from: 'before', features: ['place'], nearest: 'C' } } },
    { a: C, b: { assimilate: { from: null, features: ['voice'] } } },
    { a: { empty: true }, b: { assimilate: { from: 'before' } }, env: { after: [{ boundary: '#' }] } },
    { a: { empty: true }, b: { set: ['ə', ''] }, env: { before: [{ boundary: '#' }] } },
    { a: '∅', b: { set: 'i' }, env: { before: [C], after: [C] } },
    { a: '', b: { set: 'h' }, env: { after: [V] } },
    { a: { seq: [V, C] }, b: { keep: 5, delta: { long: true } } },
    { a: { seq: [V, C] }, b: { keep: 1 } },
    { a: { seq: [V, C] }, b: { keep: '0', delta: {} } },
    { a: { seq: [V, V] }, b: { set: 'ai' } },
    { a: V, b: { set: 'e˥' } },
    { a: { seq: [V, C] }, b: { set: ['o', 'ː'] } },
    { a: { seq: [] }, b: { set: 'x' } },
    { a: { match: { type: 'C', manner: 'nasal' } }, b: { delta: { place: 'velar' } } },
    { a: { type: 'V', stress: 1 }, b: { delta: { height: '+1' } } },
    { a: { type: 'V', stress: 0, optional: true }, b: { delta: { back: '-1', tone: 3 } } },
    { a: { type: 'V', stress: 2 }, b: { delta: { tone: null } } },
    { a: { not: null }, b: { delta: { long: true } } },
    { a: { not: { not: { type: 'C' } } }, b: { delta: { voice: true } }, env: { before: [{ not: { boundary: '#' } }] } },
    { a: { any: [] }, b: { set: 'a' } },
    { a: {}, b: { delta: { nasal: true } }, env: { after: [{ boundary: '#' }] } },
    { a: { class: ['liquid', 'glide'] }, b: { set: 'r' }, env: { before: [V], after: [V] } },
    { a: { type: 'C', place: { not: ['velar', 'uvular'] }, manner: 'stop' }, b: { delta: { aspirated: true } }, env: { before: [{ boundary: '#' }] } },
    { a: { type: 'V', height: { min: 2, max: 4 } }, b: { delta: { height: '-1' } }, env: { after: [C, V, C, V] } },
    { a: { is: 'a' }, b: { set: 'o' }, env: { before: [C, V, C] } },
    { a: { is: ['k', 'g', 'ɡ'] }, b: { set: 't͡ʃ' }, env: { after: [{ type: 'V', back: 1 }] } },
    { a: C, b: { empty: true }, env: { after: [{ boundary: '#' }] }, conditions: { maxRank: 300 } },
    { a: V, b: { empty: true }, env: { after: [{ boundary: '#' }] }, conditions: { minRank: 100 } },
    { a: V, b: { delta: { long: false } }, conditions: { domains: [] } },
    { a: V, b: { delta: { nasal: true } }, conditions: { domains: ['body', 'nature'], pos: ['n'] } },
    { a: C, b: { delta: { voice: true } }, conditions: { pos: ['v', 'adj'] }, probability: 0.5 },
    { a: C, b: { delta: { voice: false } }, probability: 0 },
    { a: V, b: { delta: { round: true } }, probability: 0.3 },
    { a: { type: 'C', manner: 'stop' }, b: { delta: { manner: 'fricative' } }, env: { before: [V], after: [V] }, probability: 0.85 },
    { a: { seq: [C, C] }, b: { swap: true }, env: { before: [V] } },
    { a: { seq: [C, V, C] }, b: { swap: true } },
    { a: V, b: { set: 'ʔa' } },
    { a: V, b: {} },
    { a: V, b: '∅', env: { before: [V] } },
    { a: { seq: [V, { stress: 'unstressed' }] }, b: { keep: 0 } },
];
const oddRules = odd.map((spec, k) => R.makeRule({ id: `odd-${k}`, label: k % 3 ? `odd ${k}` : undefined, ...spec }));

// ── apply: each rule to a batch of words ─────────────────────────────────────────────────────────────────────
const outOf = (res, full) => ({ ...(full ? { segments: res.segments } : { ipa: wordToIpaStressed(res.segments) }), applied: res.applied, sites: res.sites, ...(res.skipped ? { skipped: res.skipped } : {}) });
const apply = (rule, n) => {
    const batch = g.sample(words, n);
    const out = batch.map((w, i) => { try { return outOf(R.applyRule(w.form, rule, w.ctx), i < 12); } catch (e) { return { $throw: e.message }; } });
    cases.push({ fn: 'applyRule', args: plain([rule, batch.map((w) => [w.form, w.ctx])]), out: plain(out) });
};
for (const r of rules.values()) apply(r, 120);
for (const { r } of built) apply(r, 120);
for (const r of oddRules) { apply(r, 200); apply(r, 200); }

// with no ctx at all
for (const r of [...oddRules, ...built.slice(0, 40).map((b) => b.r)]) {
    const batch = g.sample(words, 30).map((w) => [w.form, {}]);
    cases.push({ fn: 'applyRule', args: plain([r, batch]), out: plain(batch.map(([f, c]) => { try { return outOf(R.applyRule(f, r, c), true); } catch (e) { return { $throw: e.message }; } })) });
}

// ── formatting and authoring ─────────────────────────────────────────────────────────────────────────────────
for (const r of [...rules.values(), ...built.map((b) => b.r), ...oddRules]) {
    cases.push(run('formatRule', [r], R.formatRule));
    cases.push(run('ruleLine', [r], R.ruleLine));
}
// (a and b always given: a rule without them is never made, and types::Rule has no absent a/b)
for (const spec of [...odd, { id: 'x', a: null, b: { empty: true } }, { id: 'y', a: { is: 'p' }, b: { set: 'f' }, label: 'y', year: 5, stageId: 'old-x', template: 't', category: 'vowel', analogue: 'A', note: 'N', probability: 0.4, conditions: { maxRank: 3 }, env: { before: [] } }]) {
    cases.push(run('makeRule', [{ id: 'spec', ...spec }], R.makeRule));
}
for (const s of ['kanta', 't͡ʃa', 'aːi˥', 'ˈpatreː']) {
    cases.push(run('lit', [s], R.lit));
    cases.push(run('to', [s], R.to));
}
cases.push({ fn: 'del', args: [], out: plain(R.del) });

// ── the fixtures: rule tables, and each case as a chain (evolveWord's minimal-word block included) ─────────────
cases.push({ fn: 'fixture:GRIMM_RULES', args: [], out: plain(GRIMM_RULES) });
cases.push({ fn: 'fixture:VERNER_RULE', args: [], out: plain(VERNER_RULE) });
cases.push({ fn: 'fixture:GRIMM_VERNER', args: [], out: plain(GRIMM_VERNER) });
cases.push({ fn: 'fixture:GRIMM_CASES', args: [], out: plain(GRIMM_CASES) });
cases.push({ fn: 'fixture:LATIN_SPANISH_RULES', args: [], out: plain(LATIN_SPANISH_RULES) });
cases.push({ fn: 'fixture:LATIN_SPANISH_CASES', args: [], out: plain(LATIN_SPANISH_CASES) });
cases.push({ fn: 'fixture:ORDERING_PAIRS', args: [], out: plain(ORDERING_PAIRS) });
const latinPt = {
    onset: { max: 3, sonorityMinDistance: 1, licensedExceptions: ['tr', 'pr', 'kr', 'br', 'dr', 'ɡr', 'pl', 'kl', 'fl', 'sk', 'sp', 'st'], forbidden: [] },
    coda: { max: 2, allowed: null }, nucleus: { diphthongs: [] }, stress: { rule: 'moraicTrochee' },
};
const chain = (start, ruleList, ctx) => {
    let cur = start;
    const steps = [];
    for (const rule of ruleList) {
        const before = cur;
        const res = R.applyRule(cur, rule, ctx);
        if (res.applied) { if (!res.segments.length && before.length) { steps.push('blocked'); continue; } cur = res.segments; }
        steps.push(wordToIpaStressed(cur));
    }
    return { final: cur, steps };
};
const byId = new Map(LATIN_SPANISH_RULES.map((r) => [r.id, r]));
for (const c of GRIMM_CASES) cases.push({ fn: 'chain', args: plain(['grimm', parseWord(c.pie), null, { rootId: c.gloss, rank: 1 }]), out: plain(chain(parseWord(c.pie), GRIMM_VERNER, { rootId: c.gloss, rank: 1 })) });
cases.push({ fn: 'chain', args: plain(['grimm-reversed', parseWord('ˈdekam'), null, { rootId: 'x', rank: 1 }]), out: plain(chain(parseWord('ˈdekam'), [...GRIMM_VERNER].reverse(), { rootId: 'x', rank: 1 })) });
for (const c of LATIN_SPANISH_CASES) {
    const w = markStress(parseWord(c.latin), latinPt);
    cases.push({ fn: 'chain', args: plain(['latin', w, null, { rootId: c.gloss, rank: 1 }]), out: plain(chain(w, LATIN_SPANISH_RULES, { rootId: c.gloss, rank: 1 })) });
}
for (const p of ORDERING_PAIRS) for (const ids of [p.rules, p.swapped]) {
    const w = markStress(parseWord(p.input), latinPt);
    cases.push({ fn: 'chain', args: plain(['latin', w, ids, { rootId: 'x', rank: 1 }]), out: plain(chain(w, ids.map((i) => byId.get(i)).filter(Boolean), { rootId: 'x', rank: 1 })) });
}
// the fixture rules on real words too
for (const r of [...GRIMM_VERNER, ...LATIN_SPANISH_RULES]) apply(r, 150);

write('rule', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
