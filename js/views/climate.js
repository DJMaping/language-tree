/**
 * Sounds and climate (Views > Maps; DJ, 21 Dec 2026, language idea 20): do
 * Andah's languages sound the way their weather would have them, as some
 * claim Earth's do? Two claims, both argued over:
 * - Tone wants moist air. Everett, Blasi & Roberts (2015, PNAS 112: 1322)
 *   found complex tone rare in dry and cold places, since dry air makes the
 *   voice harder to hold on pitch; critics answered that languages of one
 *   family are not separate witnesses.
 * - Warm, wet, wooded places have more vowel to the consonant. Maddieson &
 *   Coupé (2015): leaves and hot air blur the quick, high sounds first.
 *
 * So each climate is given twice: over every living language, and with one
 * vote for each family living there. Climates are each country's (Köppen, from
 * the atlas). Reads only; no language is changed.
 */

import { esc } from '../views.js';
import { countryMap, legend } from './geo.js';
import { mainLanguages } from './main-lang.js';

export const CLIMATES = [['wet', 'hot and wet', 'hsl(150 45% 42%)'], ['hotdry', 'hot, dry in part', 'hsl(48 70% 52%)'], ['dry', 'dry', 'hsl(25 65% 52%)'], ['mild', 'mild', 'hsl(95 35% 60%)'], ['cold', 'cold', 'hsl(210 55% 58%)']];

/** One climate for a land's flags. */
export function climateOf(f) {
    if (!f) return null;
    if (f.tropical) return f.dry ? 'hotdry' : 'wet';
    if (f.cold || f.polar) return 'cold';
    return f.dry ? 'dry' : 'mild';
}

const mean = (xs) => (xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : null);
/** rows [{family, climate, value}] -> climate -> { n, families, all, voted }: the mean over languages, and over families' own means. */
export function byClimate(rows) {
    const out = {};
    for (const [k] of CLIMATES) {
        const here = rows.filter((r) => r.climate === k && r.value != null);
        const fam = new Map();
        for (const r of here) { if (!fam.has(r.family)) fam.set(r.family, []); fam.get(r.family).push(r.value); }
        out[k] = { n: here.length, families: fam.size, all: mean(here.map((r) => r.value)), voted: mean([...fam.values()].map(mean)) };
    }
    return out;
}

/** Inside each family that lives in both kinds of place: how many have more of it in `a` than in `b`. */
export function within(rows, a, b) {
    const fam = new Map();
    for (const r of rows) if (r.value != null) { if (!fam.has(r.family)) fam.set(r.family, { a: [], b: [] }); if (a.includes(r.climate)) fam.get(r.family).a.push(r.value); else if (b.includes(r.climate)) fam.get(r.family).b.push(r.value); }
    const both = [...fam.values()].filter((f) => f.a.length && f.b.length).map((f) => mean(f.a) - mean(f.b));
    return { families: both.length, more: both.filter((d) => d > 1e-9).length, less: both.filter((d) => d < -1e-9).length };
}

export async function render(el, ctx) {
    const { views, shapes, measures, model, state } = ctx;
    state.show ??= 'climate';
    let env;
    try { env = await (await fetch('data/canon/environment.json', { cache: 'no-store' })).json(); } catch { el.innerHTML = '<div class="views-empty">data/canon/environment.json could not be read.</div>'; return; }
    const living = Object.keys(measures.languages).filter((id) => views.languages[id] && env.languages[id] && model.byId.get(id)?.died == null);
    const rowsOf = (f) => living.map((id) => ({ id, family: views.languages[id].family, climate: climateOf(env.languages[id]), value: f(id) }));
    const tone = (id) => views.languages[id].features.toneLevels ?? 0;
    const FACTS = {
        tone: { label: 'Rich tone (three levels or more)', of: (id) => (tone(id) >= 3 ? 1 : 0), show: (v) => `${Math.round(100 * v)}%`, a: ['wet', 'hotdry'], b: ['dry', 'cold'], more: 'hot places than dry or cold ones', claim: 'Everett, Blasi and Roberts (2015): rare where the air is dry or cold.' },
        anytone: { label: 'Any tone', of: (id) => (tone(id) > 0 ? 1 : 0), show: (v) => `${Math.round(100 * v)}%`, a: ['wet', 'hotdry'], b: ['dry', 'cold'], more: 'hot places than dry or cold ones', claim: 'The same claim, more weakly: two-level tone was found in dry places too.' },
        vowels: { label: 'Vowels in running speech', of: (id) => measures.languages[id].vowelShare, show: (v) => `${(100 * v).toFixed(1)}%`, a: ['wet'], b: ['dry', 'cold', 'mild'], more: 'hot, wet places than others', claim: 'Maddieson and Coup\u00e9 (2015): more vowel where it is hot, wet and wooded.' },
    };
    const mainOf = mainLanguages(ctx, (id) => !!views.languages[id]);
    const colours = Object.fromEntries(CLIMATES.map(([k, , c]) => [k, c]));
    const fact = FACTS[state.show];
    const val = (c) => { const m = mainOf.get(c); return m && measures.languages[m.id] ? fact.of(m.id) : null; };
    const shareRamp = (v) => { const t = Math.max(0, Math.min(1, state.show === 'vowels' ? (v - 0.42) / 0.14 : v)); return `hsl(${Math.round(215 - 195 * t)} 55% 52%)`; };
    const map = countryMap(shapes, {
        fill: (c) => (fact ? (val(c) == null ? 'var(--bg-sunken)' : shareRamp(val(c))) : colours[climateOf(env.lands[c])] ?? 'var(--bg-sunken)'),
        title: (c) => { const m = mainOf.get(c); const k = CLIMATES.find(([x]) => x === climateOf(env.lands[c])); return `${c}: ${k?.[1] ?? 'no climate known'}${m ? `, ${model.byId.get(m.id)?.name}` : ''}${fact && val(c) != null ? `, ${state.show === 'vowels' ? fact.show(val(c)) : val(c) ? 'yes' : 'no'}` : ''}`; },
    });
    const tables = Object.values(FACTS).map((f) => {
        const rows = rowsOf(f.of), by = byClimate(rows), w = within(rows, f.a, f.b);
        return `<div class="card"><h4 class="ty-head">${esc(f.label)}</h4>
          <table class="views-table compact"><tr><th>Climate</th><th class="num">Languages</th><th class="num">Families</th><th class="num">Every language</th><th class="num">One vote a family</th></tr>
          ${CLIMATES.map(([k, name, c]) => `<tr><td><i class="sw" style="background:${c}"></i> ${name}</td><td class="num">${by[k].n}</td><td class="num">${by[k].families}</td><td class="num">${by[k].n ? f.show(by[k].all) : ''}</td><td class="num">${by[k].n ? f.show(by[k].voted) : ''}</td></tr>`).join('')}</table>
          <p>${w.families ? `Of ${w.families} families living in both, ${w.more} have more of it in ${esc(f.more)}, ${w.less} less, ${w.families - w.more - w.less} the same.` : 'No family lives in both kinds of place, so nothing can be said within one.'}</p>
          <p class="hint">Claimed of Earth: ${esc(f.claim)}</p></div>`;
    }).join('');
    el.innerHTML = `
      <div class="views-controls"><label>Map <select id="cl-show"><option value="climate">the climates</option>${Object.entries(FACTS).map(([k, f]) => `<option value="${k}"${k === state.show ? ' selected' : ''}>${esc(f.label)}</option>`).join('')}</select></label></div>
      ${map}
      ${fact ? legend(state.show === 'vowels' ? [0.42, 0.46, 0.5, 0.54].map((v) => ({ label: fact.show(v), color: shareRamp(v) })) : [{ label: 'yes', color: shareRamp(1) }, { label: 'no', color: shareRamp(0) }]) : legend(CLIMATES.map(([k, name, c]) => ({ label: name, color: c, count: Object.values(env.lands).filter((l) => climateOf(l) === k).length })))}
      ${tables}
      <p class="hint">Linguists dispute both claims: neighbours and sisters sound alike whatever the weather, which is why the last column and the count within families matter most.</p>`;
    el.querySelector('#cl-show').addEventListener('change', (e) => { state.show = e.target.value; render(el, ctx); });
}
