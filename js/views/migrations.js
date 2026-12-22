/**
 * Migration arrows (Views > Maps; DJ, 21 Dec 2026, map idea 14: where each
 * family came from). Each family's centre of speakers on each landmass,
 * century by century from the history run, joined into tracks; dashed where a
 * family reached a new landmass across the sea. Made by
 * `andah-sim migrations steered all` (sim/src/migrations.rs) into
 * data/sim/migrations/; this view only shows them. Changes no language.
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
        DATA = await fetch('data/sim/migrations/index.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => ({ error: true }));
    }
    if (DATA.error) { el.innerHTML = '<div class="hint">No migration maps yet: run <code>target/release/andah-sim migrations steered all</code> in sim/ to make data/sim/migrations/.</div>'; return; }
    const years = DATA.years;
    state.k ??= years.length - 1;
    const k = Math.max(0, Math.min(years.length - 1, state.k));
    const Y = years[k];
    const colour = new Map(DATA.families.map((f) => [f.name, f.rgb]));
    const swatch = (name) => `<span style="display:inline-block;width:12px;height:12px;border-radius:2px;vertical-align:-1px;background:${rgb(colour.get(name) || [160, 150, 135])}"></span>`;
    const moves = Y.moves.map((m) => `<tr><td>${swatch(m.family)} ${esc(m.family)}</td><td>${Math.round(m.km).toLocaleString()} km${m.crossing ? ' <span class="hint">(by sea, to a new land)</span>' : ''}</td><td>${thousands(m.people)}</td></tr>`).join('') || '<tr><td class="hint" colspan="3">none</td></tr>';
    // each family's whole track length up to this year: who moved most
    const far = new Map();
    for (const t of DATA.tracks) {
        if (t.year > Y.year) continue;
        let dx = t.to[0] - t.from[0];
        if (dx > 500) dx -= 1000; else if (dx < -500) dx += 1000;
        far.set(t.family, (far.get(t.family) || 0) + Math.hypot(dx, t.to[1] - t.from[1]) * 40);
    }
    const ranked = [...far].sort((a, b) => b[1] - a[1]).slice(0, 10).map(([f, km]) => `<tr><td>${swatch(f)} ${esc(f)}</td><td>about ${Math.round(km / 100) * 100} km</td></tr>`).join('');
    el.innerHTML = `
      <div class="views-controls">
        <button id="mg-play" class="linklike">${timer ? 'pause' : 'play'}</button>
        <input id="mg-year" type="range" min="0" max="${years.length - 1}" value="${k}" style="width:320px">
        <strong>${yearLabel(Y.year)}</strong>
      </div>
      <div class="views-main">
        ${mapHtml(`data/sim/migrations/${Y.file}`, `Migration arrows to ${yearLabel(Y.year)}`)}
        <div class="hint">Each family's centre of speakers on each landmass, joined century to century over the last ${DATA.trail} years, the arrowhead at this century. Wider: more speakers. Dashed: the family reached a new landmass by sea. The arrows show where a family's speech spread; most of that spread was people taking up the language, not a whole people on the move (Renfrew 1987, Bellwood 2005).</div>
        <div style="margin:8px 0">${DATA.families.map((f) => `<span style="margin-right:10px;white-space:nowrap">${swatch(f.name)} ${esc(f.name)}</span>`).join('')}</div>
        <div class="views-split">
          <div><h4>Biggest moves, ${yearLabel(Y.year)}</h4><table class="kv-table"><tr><th>Family</th><th>Centre moved</th><th>Speakers there</th></tr>${moves}</table></div>
          <div><h4>Furthest travelled since ${yearLabel(years[0].year - DATA.trail)}</h4><table class="kv-table">${ranked}</table><div class="hint">Track length summed over every landmass, rough (grid cells as 40 km).</div></div>
        </div>
      </div>`;
    mountMap(el, ctx, { year: Y.year, key: 'mg' });
    const go = (i) => { state.k = i; render(el, ctx); };
    el.querySelector('#mg-year').addEventListener('input', (e) => go(+e.target.value));
    el.querySelector('#mg-play').addEventListener('click', () => {
        if (timer) { clearInterval(timer); timer = null; render(el, ctx); return; }
        if (state.k >= years.length - 1) state.k = 0;
        timer = setInterval(() => {
            if (!el.isConnected || state.k >= years.length - 1) { clearInterval(timer); timer = null; if (el.isConnected) render(el, ctx); return; }
            go(state.k + 1);
        }, 700);
        render(el, ctx);
    });
}
