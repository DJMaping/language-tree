/**
 * Rulers and ruled (Views > Maps; DJ, 21 Dec 2026, map ideas 2 and 11):
 * century by century from 3000 BFA, what each place's people spoke against
 * what the state ruling it spoke, and where the borders of rule and of speech
 * disagree. Read from the steered history run by
 * `andah-sim rulers steered all` (sim/src/rulers.rs) into data/sim/rulers/;
 * this view only shows the maps and their numbers. Changes no language.
 */

import { esc } from '../views.js';
import { mapHtml, mountMap } from './sim-map.js';

let DATA = null;
let timer = null;

const yearLabel = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const rgb = (c) => `rgb(${c[0]},${c[1]},${c[2]})`;
const count = (n) => (n >= 1e6 ? `${(n / 1e6).toFixed(1)} million` : n >= 1000 ? `${Math.round(n / 1000)} thousand` : `${Math.round(n)}`);

export async function render(el, ctx) {
    const { state } = ctx;
    if (!DATA) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        DATA = await fetch('data/sim/rulers/index.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => ({ error: true }));
    }
    if (DATA.error) { el.innerHTML = '<div class="hint">No maps yet: run <code>target/release/andah-sim rulers steered all</code> in sim/ to make data/sim/rulers/.</div>'; return; }
    const years = DATA.years;
    state.k ??= Math.max(0, years.findIndex((y) => y.year === 1500));
    const k = Math.max(0, Math.min(years.length - 1, state.k));
    const Y = years[k];
    const colour = new Map(DATA.families.map((f) => [f.name, f.rgb]));
    const swatch = (name) => `<span style="display:inline-block;width:12px;height:12px;border-radius:2px;vertical-align:-1px;background:${rgb(colour.get(name) || [160, 150, 135])}"></span>`;
    const bars = years.map((y, i) => {
        const h1 = Math.max(1, Math.round(y.ruledShare * 40)), h2 = Math.round(y.foreignShare * 40);
        const tip = `${yearLabel(y.year)}: ${Math.round(y.ruledShare * 100)}% inside a state, ${Math.round(y.foreignShare * 100)}% ruled by another family`;
        return `<g data-k="${i}"><rect x="${i * 6}" y="${42 - h1}" width="5" height="${h1}" fill="var(--text-muted, #9a917f)" opacity="${i === k ? 1 : 0.45}" data-k="${i}"><title>${tip}</title></rect>`
            + `<rect x="${i * 6}" y="${42 - h2}" width="5" height="${h2}" fill="var(--accent, #a82d64)" data-k="${i}"><title>${tip}</title></rect></g>`;
    }).join('');
    const rows = Y.pairs.map((p) => `<tr><td>${swatch(p.rulers)} ${esc(p.rulers)}</td><td>${swatch(p.people)} ${esc(p.people)}</td><td>${count(p.people_count)}</td><td>${Math.round(p.km2).toLocaleString()} km²</td></tr>`).join('') || '<tr><td class="hint" colspan="4">nobody</td></tr>';
    el.innerHTML = `
      <div class="views-controls">
        <button id="ru-play" class="linklike">${timer ? 'pause' : 'play'}</button>
        <input id="ru-year" type="range" min="0" max="${years.length - 1}" value="${k}" style="width:320px">
        <strong>${yearLabel(Y.year)}</strong>
        <span class="hint">${Math.round(Y.ruledShare * 100)}% of everyone lives inside a state; ${Math.round(Y.foreignShare * 100)}% is ruled by speakers of another family.</span>
      </div>
      <div class="views-main">
        ${mapHtml(`data/sim/rulers/${Y.file}`, `Map of rulers and ruled in ${yearLabel(Y.year)}`)}
        <div class="hint">Colour: what the people speak, strong inside a state and pale outside one. Dots: the rulers speak another family's language, and the dots are in theirs (what the elite spoke over what the commoners spoke). Dark lines: where rule changes hands. Where a dark line runs through one colour, or a change of colour has no line, the border of rule and the border of speech disagree. From the history simulation, on your yearly maps' states.</div>
        <div style="margin:8px 0">${DATA.families.map((f) => `<span style="margin-right:10px;white-space:nowrap">${swatch(f.name)} ${esc(f.name)}</span>`).join('')}</div>
        <div class="views-split">
          <div>
            <h4>Ruled by speakers of another family, ${yearLabel(Y.year)}</h4>
            <table class="kv-table"><tr><th>Rulers' family</th><th>People's family</th><th>People</th><th>Land</th></tr>${rows}</table>
          </div>
          <div>
            <h4>Inside a state (grey) and ruled by another family (colour), 3000 BFA to 1765 AFA</h4>
            <svg id="ru-spark" width="${years.length * 6}" height="44" style="cursor:pointer">${bars}</svg>
            <div class="hint">Click a bar to go to that century.</div>
          </div>
        </div>
      </div>`;
    mountMap(el, ctx, { year: Y.year, key: 'ru' });
    const go = (i) => { state.k = i; render(el, ctx); };
    el.querySelector('#ru-year').addEventListener('input', (e) => go(+e.target.value));
    el.querySelector('#ru-spark').addEventListener('click', (e) => { const i = e.target.getAttribute('data-k'); if (i != null) go(+i); });
    el.querySelector('#ru-play').addEventListener('click', () => {
        if (timer) { clearInterval(timer); timer = null; render(el, ctx); return; }
        if (state.k >= years.length - 1) state.k = 0;
        timer = setInterval(() => {
            if (!el.isConnected || state.k >= years.length - 1) { clearInterval(timer); timer = null; if (el.isConnected) render(el, ctx); return; }
            go(state.k + 1);
        }, 700);
        render(el, ctx);
    });
}
