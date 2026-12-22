/**
 * A map of one habit of each country's main language that comes from its
 * family's seed alone (what its insults aim at, how its court speaks), so it
 * needs no language worked out. Shared by Slang & oaths and Court and street.
 */

import { countryMap, legend } from './geo.js';
import { mainLanguages } from './main-lang.js';
import { configFor } from '../lang-project.js';
import { esc } from '../views.js';

const HUES = [265, 28, 345, 95, 190, 50, 220, 0];

/** `kinds`: [{id, name}]; `kindOf(seed, langId)` -> one of them. */
export function cultureMap(ctx, title, kinds, kindOf) {
    const { model, shapes, presentYear } = ctx;
    const mainOf = mainLanguages(ctx, (id) => !!configFor(model.familyRootOf.get(id), model));
    const of = new Map([...mainOf].map(([c, m]) => { const root = model.familyRootOf.get(m.id); return [c, kindOf(configFor(root, model)?.seed ?? root, m.id)]; }));
    const colour = (k) => `hsl(${HUES[kinds.indexOf(k) % HUES.length]} 50% 52%)`;
    const n = (k) => [...of.values()].filter((x) => x === k).length;
    return `<div class="card"><h4 class="ty-head">${esc(title)} <span class="hint">each country by its main language in ${presentYear}; click one to read it</span></h4>
      ${countryMap(shapes, { fill: (c) => (of.get(c) ? colour(of.get(c)) : 'var(--bg-sunken)'), title: (c) => `${c}: ${of.get(c)?.name ?? 'no data'}${mainOf.get(c) ? ` (${model.byId.get(mainOf.get(c).id)?.name})` : ''}`, cls: 'culture-map' })}
      ${legend(kinds.filter(n).map((k) => ({ label: k.name, color: colour(k), count: n(k) })))}</div>`;
}

/** A click on a country opens its main language: `open(id)`. */
export function bindCultureMap(el, ctx, langs, open) {
    const has = new Set(langs.map((l) => l.id));
    el.querySelectorAll('.culture-map [data-country]').forEach((p) => p.addEventListener('click', () => { const m = mainLanguages(ctx, (id) => has.has(id)).get(p.dataset.country); if (m) open(m.id); }));
}
