/**
 * Living dialects (DJ, 31 Oct 2026): a language across its country, town by
 * town (js/engine/lexicon/dialects.js). A map of the country's canon towns
 * with the isoglosses drawn across it (each the line one change stopped at),
 * the towns coloured by the speech they share; everyday words as each town
 * says them; and each town's own name said the local way. Live, so a reroll
 * redraws the dialects.
 */

import { esc } from '../views.js';
import { projectFor, configFor } from '../lang-project.js';
import { dialectChanges, isoglosses, localForm } from '../engine/lexicon/dialects.js';
import { readerJson, readerFrom, readName } from '../engine/text/places.js';
import { loadGazetteer } from './places.js';
import { sayButton } from '../speech.js';

let CITIES = null;
const WORDS = ['water', 'fire', 'man (human)', 'woman', 'child', 'mother', 'father', 'house', 'sun', 'moon', 'one', 'two', 'three', 'eat', 'drink', 'see', 'go', 'good', 'big', 'old'];
const PALETTE = ['#4e79a7', '#f28e2b', '#e15759', '#76b7b2', '#59a14f', '#edc948', '#b07aa1', '#ff9da7', '#9c755f', '#bab0ac', '#86bcb6', '#d37295'];

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!CITIES) { el.innerHTML = '<div class="hint">Loading the towns…</div>'; CITIES = await fetch('data/canon/cities.json').then((r) => r.json()).then((j) => j.cities).catch(() => []); }
    const gaz = await loadGazetteer();
    const states = gaz?.states || {};
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu').sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    state.count ??= 6;
    const lang = model.byId.get(state.lang);
    // its country: where it is official, else where its family is
    // its countries, the most populous first
    const size = (k) => (states[k].cities || []).reduce((a, c) => a + (c.pop ?? 0), 0);
    const own = Object.keys(states).filter((k) => (states[k].official || []).includes(state.lang)).sort((a, b) => size(b) - size(a));
    if (!state.country || !states[state.country]) state.country = own[0] ?? null;
    const countries = Object.keys(states).sort();
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="dl-lang" list="dl-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="dl-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Across <input id="dl-country" list="dl-states" value="${esc(state.country ?? '')}" style="width:12em"></label>
        <datalist id="dl-states">${countries.map((s) => `<option value="${esc(s)}">`).join('')}</datalist>
        <label>Changes <input id="dl-count" type="number" min="1" max="12" value="${state.count}" style="width:4em" title="how many changes are spreading"></label>
      </div><div id="dl-out"><div class="hint">Working it out…</div></div>`;
    const again = () => render(el, ctx);
    el.querySelector('#dl-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; state.country = null; again(); } });
    el.querySelector('#dl-country').addEventListener('change', (e) => { const v = e.target.value.trim(); state.country = countries.find((s) => s.toLowerCase() === v.toLowerCase()) ?? state.country; again(); });
    el.querySelector('#dl-count').addEventListener('change', (e) => { state.count = Math.max(1, Math.min(12, Math.round(+e.target.value || 6))); again(); });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#dl-out');
    try {
        if (!state.country) { out.innerHTML = `<div class="views-empty">${esc(lang.name)} is official in no country of the gazetteer: choose one to spread it across.</div>`; return; }
        const towns = CITIES.filter((c) => c.nation === state.country && c.lat != null && c.lon != null);
        if (towns.length < 3) { out.innerHTML = `<div class="views-empty">${esc(state.country)} has ${towns.length} towns on the canon map; dialects need three or more.</div>`; return; }
        const project = projectFor(model, lang.id, presentYear);
        const st = project.stateOf(lang.id);
        const seed = `${model.byId.get(lang.id)?.uid ?? lang.id}|${lang.reroll ?? 0}|${state.country}`;
        const changes = dialectChanges(st, seed, state.count);
        if (!changes.length) { out.innerHTML = '<div class="views-empty">No change is spreading through it just now.</div>'; return; }
        const { lines, places } = isoglosses(changes, towns, seed);
        // the speech each town shares: towns with the same changes are one dialect
        const groups = new Map();
        for (const p of places) { const k = p.changes.join(','); if (!groups.has(k)) groups.set(k, groups.size); }
        const colour = (p) => PALETTE[groups.get(p.changes.join(',')) % PALETTE.length];
        // the map: the towns by longitude and latitude, the lines across them
        const W = 640, H = 420, pad = 40;
        const xs = towns.map((t) => t.lon), ys = towns.map((t) => t.lat);
        const x0 = Math.min(...xs), x1 = Math.max(...xs), y0 = Math.min(...ys), y1 = Math.max(...ys);
        const k = Math.min((W - pad * 2) / Math.max(0.01, x1 - x0), (H - pad * 2) / Math.max(0.01, y1 - y0));
        const X = (lon) => pad + (lon - x0) * k + ((W - pad * 2) - (x1 - x0) * k) / 2, Y = (lat) => H - pad - (lat - y0) * k - ((H - pad * 2) - (y1 - y0) * k) / 2;
        const lineSvg = lines.map((l, i) => {
            // the points where cos·(lon-cx) + sin·(lat-cy) = cut, across the map's span
            const span = Math.max(x1 - x0, y1 - y0) * 1.5;
            const px = l.cx + l.cut * Math.cos(l.angle), py = l.cy + l.cut * Math.sin(l.angle);
            const dx = -Math.sin(l.angle) * span, dy = Math.cos(l.angle) * span;
            const a = [X(px - dx), Y(py - dy)], b = [X(px + dx), Y(py + dy)];
            const mid = [X(px + dx * 0.18), Y(py + dy * 0.18)];
            return `<line x1="${a[0].toFixed(1)}" y1="${a[1].toFixed(1)}" x2="${b[0].toFixed(1)}" y2="${b[1].toFixed(1)}" stroke="currentColor" stroke-opacity="0.45" stroke-dasharray="5 4"/>
              <text x="${mid[0].toFixed(1)}" y="${mid[1].toFixed(1)}" font-size="11" fill="currentColor" opacity="0.8">${i + 1}</text>`;
        }).join('');
        const reader = readerFrom(readerJson(st));
        // with many towns, names only on the capital and the twenty biggest (each still says its name on hover)
        const named = new Set([...places].sort((a, b) => (b.capital - a.capital) || ((b.pop ?? 0) - (a.pop ?? 0))).slice(0, places.length > 30 ? 21 : places.length).map((p) => p.name));
        const townSvg = places.map((p) => `<circle cx="${X(p.lon).toFixed(1)}" cy="${Y(p.lat).toFixed(1)}" r="${(4 + Math.sqrt(p.pop || 0.5) * 2).toFixed(1)}" fill="${colour(p)}" stroke="#222"${p.capital ? ' stroke-width="2.5"' : ''}><title>${esc(p.name)}</title></circle>
            ${named.has(p.name) ? `<text x="${(X(p.lon) + 7).toFixed(1)}" y="${(Y(p.lat) - 6).toFixed(1)}" font-size="11" fill="currentColor">${esc(p.name)}${p.capital ? ' ★' : ''}</text>` : ''}`).join('');
        const map = `<svg class="dl-map" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}"><defs><clipPath id="dl-clip"><rect width="${W}" height="${H}"/></clipPath></defs><rect width="${W}" height="${H}" fill="none" stroke="currentColor" stroke-opacity="0.2"/><g clip-path="url(#dl-clip)">${lineSvg}</g>${townSvg}</svg>`;
        // everyday words, town by town (the biggest towns, at most eight columns)
        const cols = [...places].sort((a, b) => (b.capital - a.capital) || ((b.pop ?? 0) - (a.pop ?? 0))).slice(0, 8);
        const by = new Map();
        for (const e of st.entries) if (!e.retired && !e.paradigm && e.form?.length && (!by.has(e.gloss) || (e.core && !by.get(e.gloss).core))) by.set(e.gloss, e);
        const spell = (f) => st.romanisation.spell(f);
        const rows = WORDS.map((g) => by.get(g)).filter(Boolean).map((e) => {
            // the standard through the same steps with no change, so only a real difference shows
            const std = spell(localForm(e.form, lines, [], st).form);
            const cells = cols.map((p) => { const lf = localForm(e.form, lines, p.changes, st, { rootId: e.id, rank: e.rank, domain: e.domain, pos: e.pos }); const s = spell(lf.form); return `<td${s !== std ? ' class="dl-diff"' : ''}>${esc(s)} ${sayButton(lf.ipa)}</td>`; }).join('');
            return `<tr><td class="hint">${esc(e.gloss.replace(/\s*\(.*\)$/, ''))}</td><td><b>${esc(std)}</b></td>${cells}</tr>`;
        }).join('');
        // each town's own name, as the standard reads it and as the town says it
        const names = places.map((p) => {
            const r = readName(p.name, reader);
            const std = r.parts.map((x) => localForm(x.form, lines, [], st).form);
            const local = std.map((f) => localForm(f, lines, p.changes, st).form);
            const s = (fs) => fs.map((f) => spell(f)).join(' ');
            return `<tr><td><span class="dl-dot" style="background:${colour(p)}"></span> ${esc(p.name)}</td><td>${esc(s(std))}</td><td>${s(local) !== s(std) ? `<b>${esc(s(local))}</b>` : esc(s(local))} ${sayButton(local.map((f) => f.map((ph) => ph.ipa).join('')).join(' '))}</td></tr>`;
        }).join('');
        out.innerHTML = `<div class="hint">${esc(lang.name)} across ${esc(state.country)}: ${changes.length} changes it is already making, each heard on one side of its line (numbered on the map); ${groups.size} dialects among ${places.length} towns, each colour one. ★ the capital.</div>
          <div class="dl-top"><div>${map}</div><div><h4 class="ty-head">The changes</h4><ol class="dl-changes">${lines.map((l) => `<li>${esc(l.label)} <span class="hint">(${Math.round(l.share * 100)}% of the basic words)</span></li>`).join('')}</ol></div></div>
          <h4 class="ty-head">Everyday words, town by town</h4>
          <table class="views-table compact"><tr><th></th><th>Standard</th>${cols.map((p) => `<th><span class="dl-dot" style="background:${colour(p)}"></span> ${esc(p.name)}</th>`).join('')}</tr>${rows}</table>
          <h4 class="ty-head">Each town's name, the local way</h4>
          <table class="views-table compact"><tr><th>Canon</th><th>Read in the standard</th><th>Said there</th></tr>${names}</table>`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
