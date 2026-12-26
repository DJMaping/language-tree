/**
 * Lingua francas (Views > Maps; DJ, 21 Dec 2026, map idea 18): the language
 * people with no mother tongue in common would have spoken together, century
 * by century from 3000 BFA. Worked out by `target/release/lingua build`
 * (sim/src/bin/lingua.rs, where the method is) into data/sim/lingua/; this
 * view only shows it. Changes no language.
 */

import { esc } from '../views.js';
import { mapHtml, mountMap } from './sim-map.js';

let DATA = null;
let timer = null;

const yearLabel = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const rgb = (c) => `rgb(${c[0]},${c[1]},${c[2]})`;
const NAMED = 12;

export async function render(el, ctx) {
    const { state } = ctx;
    if (!DATA) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        DATA = await fetch('data/sim/lingua/index.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => ({ error: true }));
    }
    if (DATA.error) { el.innerHTML = '<div class="hint">No lingua franca maps yet: run <code>target/release/lingua build</code> to make data/sim/lingua/.</div>'; return; }
    const years = DATA.years;
    state.k ??= Math.max(0, years.findIndex((y) => y.year === 1500));
    const k = Math.max(0, Math.min(years.length - 1, state.k));
    const Y = years[k];
    const swatch = (l) => `<span style="display:inline-block;width:12px;height:12px;border-radius:2px;vertical-align:-1px;background:${rgb(l.rgb)}"></span>`;
    // the biggest first; a name that would cover a bigger one's is left to the table
    const placed = [];
    const labels = Y.languages.slice(0, NAMED).filter((l) => l.x != null).map((l, i) => {
        const x = Math.max(60, Math.min(940, l.x));
        const half = l.name.length * (i < 4 ? 4.2 : 3.1);
        if (placed.some((p) => Math.abs(p.y - l.y) < 13 && Math.abs(p.x - x) < p.half + half)) return '';
        placed.push({ x, y: l.y, half });
        return `<text x="${x}" y="${l.y}" text-anchor="middle" font-size="${i < 4 ? 15 : 11}" font-weight="600" fill="var(--text, #1c1a22)" stroke="var(--surface, #fff)" stroke-width="3" paint-order="stroke">${esc(l.name)}</text>`;
    }).join('');
    const why = (l) => (l.learnedTowns === 0 ? '' : l.ruled >= 0.6 ? 'rule' : l.ruled >= 0.25 ? 'rule and trade' : 'trade');
    const lastnu = Y.languages.length === 1 && Y.languages[0].id === 'lastnu';
    const rows = lastnu ? '' : Y.languages.map((l) => `<tr><td>${swatch(l)} ${esc(l.name)}</td><td>${l.learnedTowns}</td><td>${l.towns - l.learnedTowns}</td><td>${why(l)}</td><td>${l.learners.map(esc).join(', ')}${l.learnerLanguages > l.learners.length ? ` and ${l.learnerLanguages - l.learners.length} more` : ''}</td></tr>`).join('');
    // how long each language served, over all the centuries
    const spans = new Map();
    years.forEach((y) => y.languages.forEach((l) => { const s = spans.get(l.name) || { l, years: [], most: 0 }; s.years.push(y.year); s.most = Math.max(s.most, l.learnedTowns); spans.set(l.name, s); }));
    const longest = [...spans.values()].filter((s) => s.l.id !== 'lastnu').sort((a, b) => b.years.length - a.years.length || b.most - a.most).slice(0, 14);
    const picture = `<svg viewBox="0 0 1000 500" style="width:100%;display:block;border-radius:4px" role="img" aria-label="Map of lingua francas in ${yearLabel(Y.year)}">
          <image href="data/sim/lingua/${esc(Y.file)}" width="1000" height="500" style="image-rendering:pixelated"/>${labels}
        </svg>`;
    el.innerHTML = `
      <div class="views-controls">
        <button id="lf-play" class="linklike">${timer ? 'pause' : 'play'}</button>
        <input id="lf-year" type="range" min="0" max="${years.length - 1}" value="${k}" style="width:320px">
        <strong>${yearLabel(Y.year)}</strong>
        <span class="hint">${lastnu ? 'Lastnu everywhere.' : `${Y.languages.length} lingua francas, used in ${Y.coveredTowns} of ${Y.allTowns} towns.`}</span>
      </div>
      <div class="views-main">
        ${mapHtml(null, null, picture)}
        <div class="hint">Colour: the language strangers would have spoken to each other there. Solid where it is the people's own, striped where they learned it. Pale: no language did that job, or no town is near. This is an estimate from the history simulation's towns: people learn the language that opens the most conversations, near and big places count most, and a ruling people's language counts extra. Languages that split less than a few centuries ago still understand each other.</div>
        <div class="views-split">
          <div>
            <h4>Lingua francas, ${yearLabel(Y.year)}</h4>
            ${lastnu ? '<p>By 1765 every nation uses Lastnu with the others.</p>' : `<table class="kv-table"><tr><th>Language</th><th>Towns that learned it</th><th>Towns born to it</th><th>Spread by</th><th>Learned by speakers of</th></tr>${rows}</table>`}
          </div>
          <div>
            <h4>Those that served longest</h4>
            <table class="kv-table"><tr><th>Language</th><th>From</th><th>Until</th><th>Most towns that learned it</th></tr>${longest.map((s) => `<tr><td>${swatch(s.l)} ${esc(s.l.name)}</td><td>${yearLabel(s.years[0])}</td><td>${yearLabel(s.years.at(-1))}</td><td>${s.most}</td></tr>`).join('')}</table>
          </div>
        </div>
      </div>`;
    mountMap(el, ctx, { year: Y.year, key: 'lf', ownNames: true });
    const go = (i) => { state.k = i; render(el, ctx); };
    el.querySelector('#lf-year').addEventListener('input', (e) => go(+e.target.value));
    el.querySelector('#lf-play').addEventListener('click', () => {
        if (timer) { clearInterval(timer); timer = null; render(el, ctx); return; }
        if (state.k >= years.length - 1) state.k = 0;
        timer = setInterval(() => {
            if (!el.isConnected || state.k >= years.length - 1) { clearInterval(timer); timer = null; if (el.isConnected) render(el, ctx); return; }
            go(state.k + 1);
        }, 900);
        render(el, ctx);
    });
}
