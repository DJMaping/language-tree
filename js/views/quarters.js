/**
 * Foreign quarters (Views > Contact; DJ, 21 Dec 2026, language idea 22:
 * diaspora languages): which peoples kept a street of their own in whose
 * harbours, century by century, and how their speech there differs from
 * home's. The quarters are data/sim/quarters.json (sim/src/bin/quarters.rs,
 * where the method is); the speech is the mother's language with some of her
 * later changes never arrived, as a colony's (js/engine/lexicon/colonial.js),
 * worked out live. Changes no language.
 */

import { esc } from '../views.js';
import { countryMap } from './geo.js';
import { makeZoomable } from './zoom.js';
import { projectFor, configFor } from '../lang-project.js';
import { varietyFor } from '../colonies.js';
import { sayButton } from '../speech.js';

let DATA = null;
const yearLabel = (y) => (y == null ? '1765, still there' : y < 0 ? `${-y} BFA` : `${y} AFA`);
const lonLat = (x, y) => ({ lon: ((x + 0.5) * 360) / 1000 - 180, lat: 90 - ((y + 0.5) * 180) / 500 });
const SIZE = { large: 'var(--fam-5)', middling: 'var(--fam-2)', small: 'var(--fam-0)' };
const SAMPLE = ['water', 'fire', 'house', 'mother', 'eat', 'sea', 'ship', 'market', 'big', 'day', 'hand', 'fish'];

export async function render(el, ctx) {
    const { state, shapes, model, presentYear } = ctx;
    if (!DATA) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        DATA = await fetch('data/sim/quarters.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => null);
    }
    if (!DATA?.quarters) { el.innerHTML = '<div class="hint">No quarters yet: run <code>target/release/quarters build</code> to make data/sim/quarters.json.</div>'; return; }
    state.year ??= 1700;
    const there = DATA.quarters.filter((q) => q.from <= state.year && (q.until ?? 9999) > state.year);
    const ports = new Map();
    for (const q of there) ports.set(q.port, [...(ports.get(q.port) || []), q]);
    const dots = [...ports].map(([port, qs]) => ({ ...lonLat(qs[0].x, qs[0].y), key: port, color: SIZE[qs[0].size], title: `${port} (${qs[0].nation}): ${qs.map((q) => q.traderName).join(', ')}` }));
    let map = countryMap(shapes, { fill: () => 'var(--bg-sunken)', title: (n) => n, dots, selectedDot: state.port });
    // the way home from each quarter
    const [x0, , x1, y1] = shapes.bounds, k = 1100 / (x1 - x0);
    const px = (p) => [(p.lon - x0) * k, (y1 - p.lat) * k];
    const ways = there.filter((q) => !state.port || q.port === state.port).map((q) => {
        const [ax, ay] = px(lonLat(q.homeX, q.homeY)), [bx, by] = px(lonLat(q.x, q.y));
        const cx = (ax + bx) / 2 - (by - ay) * 0.15, cy = (ay + by) / 2 + (bx - ax) * 0.15;
        return `<path d="M${ax.toFixed(1)},${ay.toFixed(1)} Q${cx.toFixed(1)},${cy.toFixed(1)} ${bx.toFixed(1)},${by.toFixed(1)}" fill="none" style="stroke:${SIZE[q.size]};stroke-width:1.2;opacity:.65"><title>${esc(`${q.traderName}, from ${q.home} to ${q.port}`)}</title></path>`;
    }).join('');
    map = map.replace('</svg>', `${ways}</svg>`);
    const rows = [...ports.values()].sort((a, b) => b.length - a.length).slice(0, 25).map((qs) => `<tr><td><button class="linklike" data-port="${esc(qs[0].port)}">${esc(qs[0].port)}</button> <span class="hint">${esc(qs[0].nation)}</span></td><td>${esc(qs[0].hostName)}</td><td>${qs.map((q) => `${esc(q.traderName)} <span class="hint">since ${yearLabel(q.from)}</span>`).join(', ')}</td></tr>`).join('');
    const chosen = state.port ? DATA.quarters.filter((q) => q.port === state.port).sort((a, b) => a.from - b.from) : [];
    el.innerHTML = `
      <div class="views-controls">
        <label>Year <input id="qu-year" type="range" min="-1000" max="1700" step="100" value="${state.year}" style="width:300px"></label> <strong>${yearLabel(state.year)}</strong>
        <span class="hint">${there.length} quarters in ${ports.size} ports.</span>
      </div>
      <div class="views-split">
        <div class="views-main">${map}
          <div class="hint">A dot: a port with foreign streets. A line: the way home. <span style="color:${SIZE.large}">Large</span>, <span style="color:${SIZE.middling}">middling</span> and <span style="color:${SIZE.small}">small</span> among all quarters of all times. Worked out from who met whom by sea on your yearly maps: a people settles in the best harbours it can reach under someone else\u2019s rule. Proposals, not lore.</div>
          <table class="kv-table"><tr><th>Port</th><th>The town speaks</th><th>Foreign streets</th></tr>${rows || '<tr><td colspan="3" class="hint">none</td></tr>'}</table>
        </div>
        <div class="views-side" id="qu-side">${chosen.length ? `<h3>${esc(state.port)} <span class="hint">${esc(chosen[0].nation)}</span></h3>
          <table class="kv-table"><tr><th>People</th><th>From</th><th>Until</th><th>Home port</th></tr>${chosen.map((q) => `<tr><td>${esc(q.traderName)} <span class="hint">${q.size}</span></td><td>${yearLabel(q.from)}</td><td>${yearLabel(q.until)}</td><td>${esc(q.home)} <span class="hint">${q.km.toLocaleString('en-GB')} km</span></td></tr>`).join('')}</table>
          <div id="qu-speech"></div>` : '<div class="hint">Click a port for its foreign quarters and how they speak.</div>'}
          <p class="hint">On Earth: the Hansa\u2019s wharf at Bergen, the Genoese at Galata, Gujaratis and Chinese at Malacca, Armenians in half the ports of Asia (Curtin 1984, Cross-Cultural Trade in World History).</p></div>
      </div>`;
    el.querySelector('#qu-year').addEventListener('change', (e) => { state.year = +e.target.value; render(el, ctx); });
    const pick = (port) => { state.port = state.port === port ? null : port; render(el, ctx); };
    el.querySelectorAll('[data-port]').forEach((b) => b.addEventListener('click', () => pick(b.getAttribute('data-port'))));
    const svg = el.querySelector('.views-map');
    if (svg) makeZoomable(svg, state, 'quarters');
    svg?.addEventListener('click', (e) => { const d = e.target.closest('[data-dot]'); if (d) pick(d.getAttribute('data-dot')); });

    // the oldest quarter still there: its own way of saying a dozen words
    const q = chosen.find((x) => x.until == null && model.byId.get(x.trader) && configFor(model.familyRootOf.get(x.trader), model));
    if (!q) return;
    const box = el.querySelector('#qu-speech');
    // the language is worked out only when asked for: a large one takes some seconds
    box.innerHTML = `<button class="btn" id="qu-hear">How ${esc(q.traderName)} sounds in the quarter</button>`;
    await new Promise((r) => box.querySelector('#qu-hear').addEventListener('click', r, { once: true }));
    box.innerHTML = '<div class="hint">Listening to the quarter…</div>';
    await new Promise((r) => setTimeout(r, 20));
    try {
        const st = projectFor(model, q.trader, presentYear).stateOf(q.trader);
        const v = varietyFor(model, q.trader, { name: `${q.port} quarter`, from: q.from, independence: null, km2: 0 }, st);
        const live = st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
        const words = SAMPLE.map((g) => live.find((e) => e.gloss === g && e.core) || live.find((e) => e.gloss === g)).filter(Boolean).map((e) => ({ e, there: v.formOf(e) }));
        const ipaOf = (x) => (typeof x === 'string' ? x : x?.ipa ?? '');
        const changed = words.filter((w) => ipaOf(w.there) && ipaOf(w.there) !== w.e.ipa);
        box.innerHTML = `<h4 class="ty-head">${esc(q.traderName)} as the quarter speaks it</h4>
          <div class="hint">Settled ${yearLabel(q.from)}, so some of what changed at home since never arrived.${changed.length ? '' : ' In these everyday words it still sounds like home.'}</div>
          ${changed.length ? `<table class="views-table compact"><tr><th>Meaning</th><th>At home</th><th>In the quarter</th></tr>${changed.map((w) => `<tr><td>${esc(w.e.gloss)}</td><td class="ipa">/${esc(w.e.ipa)}/ ${sayButton(w.e.ipa, 'Hear it', st)}</td><td class="ipa">/${esc(ipaOf(w.there))}/ ${sayButton(ipaOf(w.there), 'Hear it', st)}</td></tr>`).join('')}</table>` : ''}`;
    } catch (err) { box.innerHTML = `<div class="hint">${esc(err.message)}</div>`; console.error(err); }
}
