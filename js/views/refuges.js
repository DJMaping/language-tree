/**
 * Language refuges (Views > Maps; DJ, 21 Dec 2026, map idea 13): places that
 * kept their speech for five hundred years while most of the land around them
 * changed, century by century from 3000 BFA, with the kind of ground they hold
 * against Earth's residual zones (Nichols 1992: the Caucasus, the Pyrenees, the
 * Himalaya). Made by `andah-sim refuges steered all` (sim/src/refuges.rs) into
 * data/sim/refuges/; this view only shows them. Changes no language.
 */

import { esc } from '../views.js';
import { mapHtml, mountMap } from './sim-map.js';

let DATA = null;
let timer = null;

const yearLabel = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const rgb = (c) => `rgb(${c[0]},${c[1]},${c[2]})`;

export async function render(el, ctx) {
    const { state } = ctx;
    if (!DATA) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        DATA = await fetch('data/sim/refuges/index.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => ({ error: true }));
    }
    if (DATA.error) { el.innerHTML = '<div class="hint">No refuge maps yet: run <code>target/release/andah-sim refuges steered all</code> in sim/ to make data/sim/refuges/.</div>'; return; }
    const years = DATA.years;
    state.k ??= years.length - 1;
    const k = Math.max(0, Math.min(years.length - 1, state.k));
    const Y = years[k];
    const colour = new Map(DATA.families.map((f) => [f.name, f.rgb]));
    const swatch = (name) => `<span style="display:inline-block;width:12px;height:12px;border-radius:2px;vertical-align:-1px;background:${rgb(colour.get(name) || [160, 150, 135])}"></span>`;
    const max = Math.max(1, ...years.map((y) => y.refugeKm2));
    const spark = years.map((y, i) => {
        const h = Math.max(1, Math.round((y.refugeKm2 / max) * 40));
        return `<rect x="${i * 6}" y="${42 - h}" width="5" height="${h}" fill="${i === k ? 'var(--accent, #a82d64)' : 'var(--text-muted, #9a917f)'}" data-k="${i}"><title>${yearLabel(y.year)}: ${Math.round(y.refugeKm2).toLocaleString()} km²</title></rect>`;
    }).join('');
    const ratio = (r) => (r == null ? '<span class="hint">none lived in</span>' : `${r.toFixed(2)}×`);
    const ground = Y.enrichment.map((g, k) => `<tr><td>${esc(g.ground)}</td><td>${ratio(g.ratio)}</td><td>${Y.kept ? ratio(Y.kept[k]?.ratio) : ''}</td></tr>`).join('');
    const pockets = Y.pockets.map((p) => `<tr><td>${swatch(p.family)} ${esc(p.people)}</td><td>${esc(p.family)}</td><td>${Math.round(p.km2).toLocaleString()} km²</td><td>${esc(p.ground)}</td></tr>`).join('') || '<tr><td class="hint" colspan="4">none</td></tr>';
    el.innerHTML = `
      <div class="views-controls">
        <button id="rf-play" class="linklike">${timer ? 'pause' : 'play'}</button>
        <input id="rf-year" type="range" min="0" max="${years.length - 1}" value="${k}" style="width:320px">
        <strong>${yearLabel(Y.year)}</strong>
        <span class="hint">${Math.round(Y.refugeKm2).toLocaleString()} km² of refuges.</span>
      </div>
      <div class="views-main">
        ${mapHtml(`data/sim/refuges/${Y.file}`, `Language refuges in ${yearLabel(Y.year)}`)}
        <div class="hint">Strong colour, outlined: a refuge, a place whose people spoke the same language ${DATA.window} years before while at least ${Math.round(DATA.turnover * 100)}% of the land around it (about 330 km) changed speech. Faint: land that changed hands. Fainter: land that kept its speech without being surrounded. On Earth such pockets gather in mountains and on islands (Basque in the Pyrenees, the many languages of the Caucasus), and spread zones like the steppe have almost none.</div>
        <div class="views-split">
          <div>
            <h4>Where refuges are, ${yearLabel(Y.year)}</h4>
            <table class="kv-table"><tr><th>Ground</th><th title="Its share of refuge land over its share of all land lived in">Refuges per share of land</th><th title="Its share of land that kept its speech over the window, against all land: the island test, since an island is seldom surrounded by change">Kept its speech</th></tr>${ground}</table>
            <div class="hint">Above 1×: refuges gather on that ground.</div>
            <h4>Largest pockets</h4>
            <table class="kv-table"><tr><th>People</th><th>Family</th><th>Land</th><th>Mostly</th></tr>${pockets}</table>
          </div>
          <div>
            <h4>Refuge land, 3000 BFA to 1765 AFA</h4>
            <svg id="rf-spark" width="${years.length * 6}" height="44" style="cursor:pointer">${spark}</svg>
            <div class="hint">Click a bar to go to that century.</div>
          </div>
        </div>
      </div>`;
    mountMap(el, ctx, { year: Y.year, key: 'rf' });
    const go = (i) => { state.k = i; render(el, ctx); };
    el.querySelector('#rf-year').addEventListener('input', (e) => go(+e.target.value));
    el.querySelector('#rf-spark').addEventListener('click', (e) => { const i = e.target.getAttribute('data-k'); if (i != null) go(+i); });
    el.querySelector('#rf-play').addEventListener('click', () => {
        if (timer) { clearInterval(timer); timer = null; render(el, ctx); return; }
        if (state.k >= years.length - 1) state.k = 0;
        timer = setInterval(() => {
            if (!el.isConnected || state.k >= years.length - 1) { clearInterval(timer); timer = null; if (el.isConnected) render(el, ctx); return; }
            go(state.k + 1);
        }, 700);
        render(el, ctx);
    });
}
