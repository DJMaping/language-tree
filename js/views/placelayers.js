/**
 * Place-name layers and ghost names (Views > Words and names; DJ's map ideas
 * 19 and "place-name layers", approved 21 Dec 2026). Each canon city on the
 * 1765 map, coloured by where its name came from: the language spoken there
 * now (or an ancestor of it), an older people's chart language that a later
 * people took the name over from (Celtic London under English), or a lost
 * language with no living descendant, a ghost (Algonquian Mississippi). The
 * side panel gives the name's layers, oldest first.
 *
 * Data: data/sim/place-layers.json (`andah-sim placelayers`, from
 * data/sim/city-names.json and data/sim/lost). Changes nothing.
 */

import { esc } from '../views.js';
import { countryMap, legend } from './geo.js';
import { makeZoomable } from './zoom.js';

let DATA = null;

const yearLabel = (y) => (y == null ? '?' : y < 0 ? `${-y} BFA` : `${y} AFA`);
const CLASS = {
    own: { label: 'its own language\u2019s name', color: 'var(--fam-0)', earth: 'Oxford, Cambridge: English names in England' },
    older: { label: 'taken over from an older people', color: 'var(--fam-2)', earth: 'London, Thames: Celtic names English took over' },
    ghost: { label: 'a ghost: from a language now lost', color: 'var(--fam-5)', earth: 'Mississippi, Connecticut: names from languages no one speaks there' },
    none: { label: 'no name history', color: 'var(--muted)', earth: '' },
};
const HOW = { coined: 'named', renamed: 'renamed', borrowed: 'taken over by', worn: 'worn down in' };

export async function render(el, ctx) {
    const { state, shapes } = ctx;
    if (!DATA) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        DATA = await fetch('data/sim/place-layers.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => null);
    }
    if (!DATA?.cities) { el.innerHTML = '<div class="hint">No place-name layers yet: run <code>andah-sim placelayers</code> (writes data/sim/place-layers.json).</div>'; return; }
    state.show ??= 'all';
    const cities = DATA.cities.filter((c) => c.lat != null);
    const shown = cities.filter((c) => state.show === 'all' || c.class === state.show);
    const dots = shown.map((c, i) => ({
        lon: c.lon, lat: c.lat, key: c.city, color: CLASS[c.class].color,
        title: `${c.city} (${c.nation}): ${c.now?.name ?? '?'}, ${CLASS[c.class].label}${c.ghost != null ? ` (${DATA.lost[c.ghost].name})` : ''}`,
    }));
    const map = countryMap(shapes, { fill: () => 'var(--bg-sunken)', title: (n) => n, dots, selectedDot: state.sel });

    // which lost languages left the most names, and which countries hold the most ghosts
    const byLost = new Map();
    const byNation = new Map();
    for (const c of cities) {
        const n = byNation.get(c.nation) || { all: 0, ghost: 0, older: 0 };
        n.all++; if (c.class === 'ghost') n.ghost++; if (c.class === 'older') n.older++;
        byNation.set(c.nation, n);
        if (c.ghost != null) byLost.set(c.ghost, [...(byLost.get(c.ghost) || []), c.city]);
    }
    const lostRows = [...byLost].sort((a, b) => b[1].length - a[1].length).slice(0, 12).map(([k, cs]) => {
        const l = DATA.lost[k];
        return `<tr><td>${esc(l.name)}</td><td>${esc(l.family ?? 'older peoples')}</td><td>${yearLabel(l.born)} to ${yearLabel(l.died)}</td><td>${cs.map(esc).join(', ')}</td></tr>`;
    }).join('');
    const nationRows = [...byNation].filter(([, n]) => n.all >= 3).sort((a, b) => b[1].ghost / b[1].all - a[1].ghost / a[1].all).slice(0, 10)
        .map(([nat, n]) => `<tr><td>${esc(nat)}</td><td>${n.all}</td><td>${Math.round(n.ghost / n.all * 100)}%</td><td>${Math.round(n.older / n.all * 100)}%</td></tr>`).join('');
    const counts = Object.fromEntries(Object.keys(CLASS).map((k) => [k, cities.filter((c) => c.class === k).length]));

    const sel = state.sel && cities.find((c) => c.city === state.sel);
    const side = sel ? `<h3>${esc(sel.city)} <span class="hint">${esc(sel.nation)}</span></h3>
        <p>In 1765: <b>${esc(sel.now?.name ?? '?')}</b> <span class="hint">/${esc(sel.now?.ipa ?? '')}/</span>, ${esc(CLASS[sel.class].label)}${sel.ghost != null ? `: <b>${esc(DATA.lost[sel.ghost].name)}</b> (${esc(DATA.lost[sel.ghost].family ?? 'older peoples')}, died ${yearLabel(DATA.lost[sel.ghost].died)})` : ''}.</p>
        <ol class="pl-layers">${sel.layers.map((l) => `<li><span class="hint">${yearLabel(l.century)}</span> ${esc(HOW[l.how] ?? l.how)} ${l.ghost != null ? `<b>${esc(DATA.lost[l.ghost].name)}</b> <span class="hint">(lost; written as its chart relative ${esc(l.languageName)})</span>` : esc(l.languageName)}: <b>${esc(l.name)}</b> <span class="hint">/${esc(l.ipa ?? '')}/</span>${l.meaning ? ` \u201c${esc(l.meaning)}\u201d` : ''}</li>`).join('')}</ol>
        ${sel.earlierNames ? `<p class="hint">The place had ${sel.earlierNames} earlier name${sel.earlierNames > 1 ? 's' : ''} before this one, now forgotten.</p>` : ''}
        ${CLASS[sel.class].earth ? `<p class="hint">On Earth: ${esc(CLASS[sel.class].earth)}.</p>` : ''}`
        : '<div class="hint">Click a town for its name\u2019s layers, oldest first.</div>';

    el.innerHTML = `
      <style>.pl-layers{padding-left:1.2em}.pl-layers li{margin:2px 0}</style>
      <div class="views-controls">
        <label>Show <select id="pl-show">${['all', 'own', 'older', 'ghost'].map((k) => `<option value="${k}"${state.show === k ? ' selected' : ''}>${k === 'all' ? 'every town' : esc(CLASS[k].label)}</option>`).join('')}</select></label>
        <span class="hint">Every canon town\u2019s 1765 name and where it came from: names outlive the languages that gave them.</span>
      </div>
      <div class="views-split">
        <div class="views-main">${map}${legend(Object.entries(CLASS).map(([k, c]) => ({ label: c.label, color: c.color, count: counts[k] })))}
          <h4>Lost languages that left the most names</h4>
          <table class="kv-table"><tr><th>Language</th><th>Family</th><th>Spoken</th><th>Towns</th></tr>${lostRows || '<tr><td colspan="4" class="hint">none</td></tr>'}</table>
          <h4>Countries with the most ghost names</h4>
          <table class="kv-table"><tr><th>Country</th><th>Towns</th><th>Ghost</th><th>Older people\u2019s</th></tr>${nationRows}</table>
          <p class="hint">A newcomer people often keeps a place\u2019s old name in its own sounds rather than coin one, so maps are layered: Celtic river names under English (Coates &amp; Breeze 2000), Norse -by names in the Danelaw, river names older than any known language in Europe (Krahe 1964). Names come from the steered history run (data/sim/city-names.json); a lost language\u2019s names are written from its nearest chart relative.</p>
        </div>
        <div class="views-side">${side}</div>
      </div>`;
    el.querySelector('#pl-show').addEventListener('change', (e) => { state.show = e.target.value; render(el, ctx); });
    makeZoomable(el.querySelector('.views-map'), state, 'placelayers');
    el.querySelector('.views-map')?.addEventListener('click', (e) => {
        const d = e.target.closest('[data-dot]');
        if (d) { state.sel = d.getAttribute('data-dot'); render(el, ctx); }
    });
}
