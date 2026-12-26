/**
 * Bilingual zones (Views > Maps; DJ, 21 Dec 2026, map idea 1): where people
 * speak two languages, century by century from 3000 BFA. Read from the
 * steered history run: each place keeps its main speech community and a
 * second one with its share, and a place counts as bilingual when the second
 * is at least `minShare` of its people. The maps and their numbers are made by
 * `andah-sim bilingual steered all` (sim/src/bilingual.rs) into
 * data/sim/bilingual/; this view only shows them. Changes no language.
 */

import { esc } from '../views.js';
import { mapHtml, mountMap } from './sim-map.js';

let DATA = null;
let timer = null;

const yearLabel = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const rgb = (c) => `rgb(${c[0]},${c[1]},${c[2]})`;
const thousands = (n) => (n >= 1e6 ? `${(n / 1e6).toFixed(1)} million` : n >= 1000 ? `${Math.round(n / 1000)} thousand` : `${Math.round(n)}`);

export async function render(el, ctx) {
    const { state } = ctx;
    if (!DATA) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        DATA = await fetch('data/sim/bilingual/index.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => ({ error: true }));
    }
    if (DATA.error) { el.innerHTML = '<div class="hint">No bilingual maps yet: run <code>target/release/andah-sim bilingual steered all</code> in sim/ to make data/sim/bilingual/.</div>'; return; }
    const years = DATA.years;
    state.k ??= years.findIndex((y) => y.year === 1000) >= 0 ? years.findIndex((y) => y.year === 1000) : years.length - 1;
    const k = Math.max(0, Math.min(years.length - 1, state.k));
    const Y = years[k];
    const colour = new Map(DATA.families.map((f) => [f.name, f.rgb]));
    const swatch = (name) => `<span style="display:inline-block;width:12px;height:12px;border-radius:2px;vertical-align:-1px;background:${rgb(colour.get(name) || [160, 150, 135])}"></span>`;
    const max = Math.max(...years.map((y) => y.bilingualShare));
    const spark = years.map((y, i) => {
        const h = Math.max(1, Math.round((y.bilingualShare / max) * 40));
        return `<rect x="${i * 6}" y="${42 - h}" width="5" height="${h}" fill="${i === k ? 'var(--accent, #a82d64)' : 'var(--text-muted, #9a917f)'}" data-k="${i}"><title>${yearLabel(y.year)}: ${Math.round(y.bilingualShare * 100)}%</title></rect>`;
    }).join('');
    const rows = Y.pairs.map((p) => `<tr><td>${swatch(p.main)} ${esc(p.main)}</td><td>${swatch(p.second)} ${esc(p.second === p.main ? `${p.second} (another of its own)` : p.second)}</td><td>${thousands(p.speakers)}</td><td>${Math.round(p.km2).toLocaleString()} km²</td></tr>`).join('') || '<tr><td class="hint" colspan="4">nowhere</td></tr>';
    el.innerHTML = `
      <div class="views-controls">
        <button id="bi-play" class="linklike">${timer ? 'pause' : 'play'}</button>
        <input id="bi-year" type="range" min="0" max="${years.length - 1}" value="${k}" style="width:320px">
        <strong>${yearLabel(Y.year)}</strong>
        <span class="hint">${Math.round(Y.bilingualShare * 100)}% of everyone lives in a bilingual place (${Math.round(Y.bilingualKm2).toLocaleString()} km²).</span>
      </div>
      <div class="views-main">
        ${mapHtml(`data/sim/bilingual/${Y.file}`, `Map of bilingual places in ${yearLabel(Y.year)}`)}
        <div class="hint">Stripes: a place where two languages are spoken. The thinner stripe is the second language, and the wider it is, the more people speak it. Pale: one language. A place is bilingual when at least ${Math.round(DATA.minShare * 100)}% of its people speak a second language from the history simulation.${Y.year === 1765 ? ' The 1765 map is drawn to match your 1765 map, which has hard borders, so it shows far fewer mixed places than 1700.' : ''}</div>
        <div style="margin:8px 0">${DATA.families.map((f) => `<span style="margin-right:10px;white-space:nowrap">${swatch(f.name)} ${esc(f.name)}</span>`).join('')}</div>
        <div class="views-split">
          <div>
            <h4>Who speaks what as a second language, ${yearLabel(Y.year)}</h4>
            <table class="kv-table"><tr><th>Main language's family</th><th>Second language's family</th><th>Speakers</th><th>Land</th></tr>${rows}</table>
          </div>
          <div>
            <h4>Share living in bilingual places, 3000 BFA to 1765 AFA</h4>
            <svg id="bi-spark" width="${years.length * 6}" height="44" style="cursor:pointer">${spark}</svg>
            <div class="hint">Click a bar to go to that century.</div>
          </div>
        </div>
      </div>`;
    mountMap(el, ctx, { year: Y.year, key: 'bi' });
    const go = (i) => { state.k = i; render(el, ctx); };
    el.querySelector('#bi-year').addEventListener('input', (e) => go(+e.target.value));
    el.querySelector('#bi-spark').addEventListener('click', (e) => { const i = e.target.getAttribute('data-k'); if (i != null) go(+i); });
    el.querySelector('#bi-play').addEventListener('click', () => {
        if (timer) { clearInterval(timer); timer = null; render(el, ctx); return; }
        if (state.k >= years.length - 1) state.k = 0;
        timer = setInterval(() => {
            if (!el.isConnected || state.k >= years.length - 1) { clearInterval(timer); timer = null; if (el.isConnected) render(el, ctx); return; }
            go(state.k + 1);
        }, 700);
        render(el, ctx);
    });
}
