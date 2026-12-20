/**
 * How different are they: each living language coloured by how far it has
 * drifted from its mother (or from its family's proto-language), measured on
 * the 207 basic words of data/views.json.
 *
 * Two measures, as in Distance plots / Measured relatedness (the same ruler):
 *   words   the share of the 207 meanings the language no longer says with the
 *           mother's word (a different root, a loan or a compound where the
 *           mother had a root) -- lexical replacement, Swadesh-style;
 *   sounds  the mean normalised Levenshtein distance, over IPA segments, of
 *           the words it kept (the length-normalised edit distance ASJP's LDN
 *           uses: Holman et al. 2008, "Explorations in automated language
 *           classification", Folia Linguistica 42);
 *   both    half and half, as in build-views.js.
 *
 * Time. Glottochronology states a rate per thousand years, so each number can
 * also be read as a rate: the share replaced is turned into the share lost
 * per millennium, 1 - (1 - x)^(1000 / years). The years run from the end of
 * the mother (its snapshot in views.json) to the end of the daughter, never
 * under 100. Where the mother went on changing after the daughter split from
 * her, her own drift is in the number too: it measures how unlike the two
 * forms are, not the daughter alone.
 *
 * Earth beside it (rates of basic-vocabulary replacement per thousand years):
 *   - Swadesh 1950 ("Salish internal relationships", IJAL 16) set retention at
 *     about 85% a millennium from Old to Modern English; Lees 1953 ("The basis
 *     of glottochronology", Language 29) found 80.5% on the 200-word list (19.5%
 *     lost); Swadesh 1955 ("Towards greater accuracy in lexicostatistic
 *     dating", IJAL 21) 86.4% (13.6% lost) on the 100-word list.
 *   - Bergsland and Vogt 1962 ("On the validity of glottochronology", Current
 *     Anthropology 3: 115-153) showed the rate is not constant: Icelandic has
 *     changed about 4% a millennium from Old Norse, Riksmal Norwegian, under
 *     heavy loaning, about 20%.
 */

import { esc } from '../views.js';
import { sayButton } from '../speech.js';
import { countryMap, legend } from './geo.js';
import { makeZoomable } from './zoom.js';
import { mainLanguages } from './main-lang.js';
import { compare } from './drift-measure.js';

/** Earth's rates of basic-vocabulary replacement per thousand years (see the header). */
export const EARTH = [
    { name: 'Icelandic from Old Norse', rate: 0.04, src: 'Bergsland & Vogt 1962' },
    { name: 'English from Old English', rate: 0.15, src: 'Swadesh 1950 (85% kept a millennium)' },
    { name: 'Swadesh\u2019s 100-word average', rate: 0.136, src: 'Swadesh 1955 (86.4% kept)' },
    { name: 'Lees\u2019s 200-word average', rate: 0.195, src: 'Lees 1953 (80.5% kept)' },
    { name: 'Riksm\u00e5l Norwegian from Old Norse', rate: 0.20, src: 'Bergsland & Vogt 1962' },
];

const MEASURES = { combined: 'Words and sounds', lex: 'Words replaced', sound: 'Sounds changed' };
// a sequential scale that stays readable in light and dark and for the colourblind (light yellow to deep purple)
const SCALE = ['#f6e8a6', '#f2c25c', '#e8913a', '#d0572f', '#a02f4e', '#5b2a86'];

/** Everything per living leaf, from views.json. */
export function drifts(ctx) {
    const { views, model, doc, presentYear } = ctx;
    const G = views.glosses;
    const kids = new Set(model.languages.map((l) => l.parentId));
    const out = new Map();
    const endOf = (l) => model.diedOf?.(l) ?? l.died ?? presentYear;
    for (const l of model.languages) {
        const V = views.languages[l.id];
        if (!V || l.died != null || l.diverged || kids.has(l.id)) continue;
        let p = model.byId.get(l.parentId);
        while (p && !views.languages[p.id]) p = model.byId.get(p.parentId);
        const rootId = V.family;
        const proto = views.languages[rootId] ? model.byId.get(rootId) : null;
        const one = (anc) => {
            if (!anc || anc.id === l.id) return null;
            const c = compare(views.languages[anc.id], V, G);
            const years = Math.max(100, presentYear - Math.min(endOf(anc), presentYear - 100));
            const per = (x) => (x == null ? null : 1 - Math.pow(1 - Math.min(x, 0.999), 1000 / years));
            return { ...c, years, anc, lexPer: per(c.lex), combinedPer: c.combined == null ? null : per(c.combined) };
        };
        out.set(l.id, { id: l.id, lang: l, family: ctx.familyOf(l.id), parent: one(p), proto: one(proto) });
    }
    return out;
}

const pct = (x, d = 0) => (x == null ? 'n/a' : `${(x * 100).toFixed(d)}%`);

export function render(el, ctx) {
    const { model, state, shapes } = ctx;
    state.measure ??= 'combined';
    state.from ??= 'parent';
    state.rate ??= false;
    const D = drifts(ctx);
    const pick = (d) => (state.from === 'proto' ? d.proto ?? d.parent : d.parent ?? d.proto);
    const rateNote = state.rate && state.measure === 'sound' ? ' (a rate is only defined for words; showing the share instead)' : '';
    const val = (d) => {
        const m = pick(d);
        if (!m) return null;
        if (!state.rate || state.measure === 'sound') return m[state.measure];
        return state.measure === 'lex' ? m.lexPer : m.combinedPer;
    };

    // colour bins: six quantile steps over the living languages
    const vals = [...D.values()].map(val).filter((v) => v != null).sort((a, b) => a - b);
    const cut = SCALE.map((_, i) => vals[Math.min(vals.length - 1, Math.floor((vals.length * (i + 1)) / SCALE.length) - 0)]);
    const bin = (v) => { for (let i = 0; i < cut.length; i++) if (v <= cut[i]) return i; return cut.length - 1; };
    const colour = (v) => (v == null ? 'var(--bg-sunken)' : SCALE[bin(v)]);

    // countries by their main language
    const mainOf = mainLanguages(ctx, (id) => D.has(id));
    const onMap = new Set([...mainOf.values()].map((m) => m.id));
    const valueOfCountry = (c) => { const m = mainOf.get(c); return m && D.has(m.id) ? val(D.get(m.id)) : null; };
    const sel = state.sel && D.has(state.sel) ? state.sel : null;
    const selCountries = new Set([...mainOf].filter(([, m]) => m.id === sel).map(([c]) => c));
    const map = countryMap(shapes, {
        fill: (c) => colour(valueOfCountry(c)),
        title: (c) => {
            const m = mainOf.get(c);
            if (!m || !D.has(m.id)) return `${c}: no language`;
            const d = D.get(m.id), x = pick(d);
            return `${c}: ${model.byId.get(m.id)?.name}, ${pct(val(d))} ${state.rate ? 'lost per thousand years' : 'different'}${x ? ` from ${x.anc.name}` : ''}`;
        },
        selected: [...selCountries][0],
    });
    const lg = SCALE.map((c, i) => {
        const lo = i ? cut[i - 1] : vals[0], hi = cut[i];
        return { label: `${pct(lo)} to ${pct(hi)}`, color: c };
    });

    // the ranking
    const rows = [...D.values()].map((d) => ({ d, v: val(d) })).filter((r) => r.v != null).sort((a, b) => b.v - a.v);
    const maxV = rows[0]?.v || 1;
    const row = (r) => {
        const x = pick(r.d);
        return `<tr data-lang="${esc(r.d.id)}" class="${r.d.id === sel ? 'sel' : ''}">
          <td><button class="linklike" data-pick="${esc(r.d.id)}">${esc(r.d.lang.name)}</button><span class="hint"> ${esc(r.d.family || '')}</span></td>
          <td class="hint">${esc(x?.anc.name ?? '')}${state.rate ? ` &middot; ${x?.years ?? ''} y` : ''}</td>
          <td class="dr-bar"><i style="width:${Math.round((r.v / maxV) * 100)}%;background:${colour(r.v)}"></i><b>${pct(r.v)}</b></td></tr>`;
    };
    const top = rows.slice(0, 12), bottom = rows.slice(-12).reverse();

    // Earth for comparison, in words-replaced-per-thousand-years terms, whatever the map shows
    const lexRates = [...D.values()].map((d) => pick(d)?.lexPer).filter((v) => v != null).sort((a, b) => a - b);
    const med = lexRates[lexRates.length >> 1];
    const below = (x) => Math.round((100 * lexRates.filter((v) => v < x).length) / Math.max(1, lexRates.length));
    const earth = `<table class="ty-compare dr-earth"><tr><th>On Earth</th><th>words lost per thousand years</th><th>Andah languages slower</th></tr>
      ${EARTH.map((e) => `<tr><td>${esc(e.name)}<br><span class="hint">${esc(e.src)}</span></td><td>${pct(e.rate, 1)}</td><td>${below(e.rate)}%</td></tr>`).join('')}
      <tr><td><b>Andah, median</b><br><span class="hint">${lexRates.length} living languages, ${state.from === 'proto' ? 'from the proto-language' : 'from the mother'}</span></td><td><b>${pct(med, 1)}</b></td><td></td></tr></table>`;

    el.innerHTML = `
      <div class="views-controls">
        <label>Measure <select id="dr-measure">${Object.entries(MEASURES).map(([k, v]) => `<option value="${k}"${k === state.measure ? ' selected' : ''}>${v}</option>`).join('')}</select></label>
        <label>Drift from <select id="dr-from"><option value="parent"${state.from === 'parent' ? ' selected' : ''}>its mother language</option><option value="proto"${state.from === 'proto' ? ' selected' : ''}>its family&rsquo;s proto-language</option></select></label>
        <label><input type="checkbox" id="dr-rate"${state.rate ? ' checked' : ''}> as a rate per thousand years</label>
        <span class="hint">Over the 207 basic words. Words replaced: the share the language no longer says with the mother&rsquo;s root. Sounds changed: how much the words it kept have worn, in IPA characters.${esc(rateNote)} ${onMap.size} of ${D.size} living languages are the main language of a country; the ranking has them all.</span>
      </div>
      <div class="views-split">
        <div class="views-main">${map}${legend([...lg, { label: 'no language', color: 'var(--bg-sunken)' }])}
          <h4 class="ty-head">Earth for comparison <span class="hint">how fast basic vocabulary was replaced on Earth, per thousand years</span></h4>${earth}
          <p class="hint">Earth&rsquo;s figures are rates of basic-word replacement. Icelandic is the slow end and Norwegian the fast end of one family, so there is no single rate (Bergsland &amp; Vogt 1962). A rate here is the share replaced since the mother, restated per thousand years, 1 &minus; (1 &minus; x)<sup>1000/years</sup>.</p>
        </div>
        <div class="views-side" id="dr-side">${side(sel ? D.get(sel) : null)}
          <h4>Most changed</h4><table class="dr-rank">${top.map(row).join('')}</table>
          <h4>Least changed</h4><table class="dr-rank">${bottom.map(row).join('')}</table></div>
      </div>`;

    function side(d) {
        if (!d) return '<div class="hint">Click a country or a language for its numbers.</div>';
        const x = pick(d), other = state.from === 'proto' ? d.parent : d.proto;
        if (!x) return `<h3>${esc(d.lang.name)}</h3><div class="hint">No ancestor was derived to compare with.</div>`;
        const ex = (list) => list.map((w) => `<li>${esc(w.gloss)}: ${esc(w.from)} &rarr; <b>${esc(w.to)}</b> ${sayButton(w.to)}${w.how ? ` <span class="hint">${w.how}</span>` : ` <span class="hint">${pct(w.d)} changed</span>`}</li>`).join('');
        const worn = [...x.changed].sort((a, b) => b.d - a.d).slice(0, 5);
        const gone = x.replaced.slice(0, 5);
        const dist = (m) => `${pct(m.lex)} of ${m.both} words replaced, ${pct(m.sound)} sound change on the ${m.kept} kept`;
        return `<h3>${esc(d.lang.name)}</h3>
          <div class="hint">${esc(d.family || '')}. From <b>${esc(x.anc.name)}</b>, ${x.years} years on: ${dist(x)}.</div>
          <div class="hint">Combined ${pct(x.combined)}; the words alone ${pct(x.lexPer, 1)} per thousand years.</div>
          ${other ? `<div class="hint">From ${esc(other.anc.name)} instead: ${pct(other.combined)} combined, ${pct(other.lexPer, 1)} per thousand years.</div>` : ''}
          <h4>Words it replaced</h4><ul class="dr-ex">${ex(gone) || '<li class="hint">none</li>'}</ul>
          <h4>Words that wore most</h4><ul class="dr-ex">${ex(worn) || '<li class="hint">none</li>'}</ul>
          <button class="btn" data-focus-lang="${esc(d.id)}">Show in the tree</button>`;
    }

    const pickLang = (id) => { state.sel = id; render(el, ctx); };
    el.querySelector('#dr-measure').addEventListener('change', (e) => { state.measure = e.target.value; render(el, ctx); });
    el.querySelector('#dr-from').addEventListener('change', (e) => { state.from = e.target.value; render(el, ctx); });
    el.querySelector('#dr-rate').addEventListener('change', (e) => { state.rate = e.target.checked; render(el, ctx); });
    el.querySelectorAll('[data-pick]').forEach((b) => b.addEventListener('click', () => pickLang(b.dataset.pick)));
    makeZoomable(el.querySelector('.views-map'), state, 'drift');
    el.querySelector('.views-map')?.addEventListener('click', (e) => {
        const c = e.target.closest('[data-country]');
        const m = c && mainOf.get(c.getAttribute('data-country'));
        if (m) pickLang(m.id);
    });
}
