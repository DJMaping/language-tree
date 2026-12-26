/**
 * Dialect gradients (Views > Maps; DJ, 21 Dec 2026, map idea 3: "dialect
 * continuums as gradients, especially through history"). Each place's speech
 * as a colour within its own people: a dialect chain is a smooth blend, a
 * levelled standard a flat field, a dark line two neighbours too far apart to
 * be one language. The maps and their numbers are made by
 * `andah-sim gradients steered all` (sim/src/gradients.rs) into
 * data/sim/gradients/; this view only shows them, with one family's
 * continuum against standard through time. Changes no language.
 */

import { esc } from '../views.js';
import { mapHtml, mountMap } from './sim-map.js';

let DATA = null;
let timer = null;

const yearLabel = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const rgb = (c) => `rgb(${c[0]},${c[1]},${c[2]})`;
const pct = (x) => `${(x * 100).toFixed(1)}%`;

export async function render(el, ctx) {
    const { state } = ctx;
    if (!DATA) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        DATA = await fetch('data/sim/gradients/index.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => ({ error: true }));
    }
    if (DATA.error) { el.innerHTML = '<div class="hint">No gradient maps yet: run <code>target/release/andah-sim gradients steered all</code> in sim/ to make data/sim/gradients/.</div>'; return; }
    const years = DATA.years;
    state.k ??= years.findIndex((y) => y.year === 1000) >= 0 ? years.findIndex((y) => y.year === 1000) : years.length - 1;
    const k = Math.max(0, Math.min(years.length - 1, state.k));
    const Y = years[k];
    const colour = new Map(DATA.families.map((f) => [f.name, f.rgb]));
    const swatch = (name) => `<span style="display:inline-block;width:12px;height:12px;border-radius:2px;vertical-align:-1px;background:${rgb(colour.get(name) || [160, 150, 135])}"></span>`;
    const names = [...new Set(years.flatMap((y) => y.families.map((f) => f.name)))].sort();
    state.fam ??= Y.families[0]?.name || names[0];
    const famAt = (y) => y.families.find((f) => f.name === state.fam);
    // one family's chain against its standard through time: spread (how far its
    // speech reaches) as bars, the share of hard language edges as a line
    const W = 6;
    const maxSpread = Math.max(0.01, ...years.map((y) => famAt(y)?.spread ?? 0));
    const maxEdge = Math.max(0.001, ...years.map((y) => famAt(y)?.edgeShare ?? 0));
    const bars = years.map((y, i) => {
        const f = famAt(y);
        if (!f) return '';
        const h = Math.max(1, Math.round((f.spread / maxSpread) * 50));
        return `<rect x="${i * W}" y="${54 - h}" width="${W - 1}" height="${h}" fill="${i === k ? 'var(--accent, #a82d64)' : 'var(--text-muted, #9a917f)'}" data-k="${i}"><title>${yearLabel(y.year)}: spread ${f.spread} radii, ${pct(f.edgeShare)} language edges</title></rect>`;
    }).join('');
    const pts = years.map((y, i) => { const f = famAt(y); return f ? `${i * W + W / 2},${54 - Math.round((f.edgeShare / maxEdge) * 50)}` : null; }).filter(Boolean).join(' ');
    const rows = Y.families.map((f) => `<tr data-fam="${esc(f.name)}" style="cursor:pointer${f.name === state.fam ? ';font-weight:600' : ''}"><td>${swatch(f.name)} ${esc(f.name)}</td><td>${f.spread.toFixed(2)}</td><td>${pct(f.edgeShare)}</td><td>${pct(f.isoglossShare)}</td></tr>`).join('');
    el.innerHTML = `
      <div class="views-controls">
        <button id="gr-play" class="linklike">${timer ? 'pause' : 'play'}</button>
        <input id="gr-year" type="range" min="0" max="${years.length - 1}" value="${k}" style="width:320px">
        <strong>${yearLabel(Y.year)}</strong>
        <label>Family <select id="gr-fam">${names.map((n) => `<option${n === state.fam ? ' selected' : ''}>${esc(n)}</option>`).join('')}</select></label>
      </div>
      <div class="views-main">
        ${mapHtml(`data/sim/gradients/${Y.file}`, `Dialect gradients in ${yearLabel(Y.year)}`)}
        <div class="hint">Within each people the colour turns as its speech changes from place to place: a smooth blend is a dialect chain, where neighbours understand each other but the ends do not (as across the Romance and Slavic lands before schools); a flat colour is a levelled standard. Dark line: neighbouring places whose speech is too far apart to be one language. Grey line: a bundle of isoglosses inside one language. Each people is coloured on its own scale, so colours compare within a people, not between two.</div>
        <div style="margin:8px 0">${DATA.families.map((f) => `<span style="margin-right:10px;white-space:nowrap">${swatch(f.name)} ${esc(f.name)}</span>`).join('')}</div>
        <div class="views-split">
          <div>
            <h4>Chains and standards, ${yearLabel(Y.year)}</h4>
            <table class="kv-table"><tr><th>Family</th><th title="How far its speech reaches from its mean, in the radius one language may cover">Spread</th><th title="Neighbouring places of one people too far apart to be one language">Language edges</th><th title="Neighbouring places past half of that">Isogloss bundles</th></tr>${rows}</table>
            <div class="hint">Click a family to follow it through time.</div>
          </div>
          <div>
            <h4>${esc(state.fam)}, 3000 BFA to 1765 AFA</h4>
            <svg id="gr-spark" width="${years.length * W}" height="58" style="cursor:pointer">${bars}<polyline points="${pts}" fill="none" stroke="var(--fam-1, #3b7dd8)" stroke-width="1.5"/></svg>
            <div class="hint">Bars: spread (wider speech, taller bar). Line: share of hard language edges. A standard spreading shows as the bars falling while the line stays low; a chain breaking into languages as the line rising. Click a bar to go to that century.</div>
          </div>
        </div>
      </div>`;
    mountMap(el, ctx, { year: Y.year, key: 'gr' });
    const go = (i) => { state.k = i; render(el, ctx); };
    el.querySelector('#gr-year').addEventListener('input', (e) => go(+e.target.value));
    el.querySelector('#gr-fam').addEventListener('change', (e) => { state.fam = e.target.value; render(el, ctx); });
    for (const tr of el.querySelectorAll('tr[data-fam]')) tr.addEventListener('click', () => { state.fam = tr.dataset.fam; render(el, ctx); });
    el.querySelector('#gr-spark').addEventListener('click', (e) => { const i = e.target.getAttribute('data-k'); if (i != null) go(+i); });
    el.querySelector('#gr-play').addEventListener('click', () => {
        if (timer) { clearInterval(timer); timer = null; render(el, ctx); return; }
        if (state.k >= years.length - 1) state.k = 0;
        timer = setInterval(() => {
            if (!el.isConnected || state.k >= years.length - 1) { clearInterval(timer); timer = null; if (el.isConnected) render(el, ctx); return; }
            go(state.k + 1);
        }, 700);
        render(el, ctx);
    });
}
