/**
 * Liturgical languages (Views > Maps; DJ, 21 Dec 2026, map idea 7). Each
 * country in 1765 by the holy language of its main faith, against the
 * language its people speak: a holy language that is the people's own old
 * tongue (as Classical Arabic for Arabic speakers, Sanskrit for Hindi), the
 * old tongue of a related people (Church Slavonic for Russians and Serbs,
 * Latin for Italians and Spaniards), or a foreign one (Latin over Hungarian
 * and the Germanic languages, Arabic over Persian and Turkish, Pali over
 * Thai). That relation is what decides diglossia's depth: Ferguson
 * ("Diglossia", Word 15, 1959) and the holy-language loans each faith brought
 * (lexicon/faith.js).
 *
 * Faiths per country: DJ's religion map (data/canon/religion-map.json, the
 * denominations by js/engine/faiths.js). Holy languages: lexicon/faith.js
 * SACRED (DJ, 19-20 Dec 2026). When each language took its faith: the script
 * history (data/history/script-history.json `faiths`). Changes nothing.
 */

import { esc } from '../views.js';
import { countryMap, legend } from './geo.js';
import { makeZoomable } from './zoom.js';
import { mainLanguages } from './main-lang.js';
import { faithsOf, FAITH_COLOUR } from '../engine/faiths.js';
import { SACRED } from '../engine/lexicon/faith.js';

let RELIGION = null;
let HISTORY = null;

const yearLabel = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const RELATION = {
    own: { label: 'its own old tongue', color: 'var(--fam-0)', earth: 'Classical Arabic in Egypt, Sanskrit in India' },
    sister: { label: 'a related people\u2019s old tongue', color: 'var(--fam-2)', earth: 'Church Slavonic in Russia, Latin in Spain' },
    foreign: { label: 'a foreign tongue', color: 'var(--fam-5)', earth: 'Latin in Hungary, Arabic in Persia, Pali in Thailand' },
};

/** The root of a language's tree (its family's proto). */
function rootOf(model, id) {
    let cur = model.byId.get(id);
    const seen = new Set();
    while (cur?.parentId != null && model.byId.has(cur.parentId) && !seen.has(cur.id)) { seen.add(cur.id); cur = model.byId.get(cur.parentId); }
    return cur?.id ?? null;
}

/** Whether `anc` is `id` or one of its ancestors by the main line (parentId). */
function isAncestor(model, anc, id) {
    let cur = model.byId.get(id);
    const seen = new Set();
    while (cur && !seen.has(cur.id)) {
        if (cur.id === anc) return true;
        seen.add(cur.id);
        cur = cur.parentId != null ? model.byId.get(cur.parentId) : null;
    }
    return false;
}

export async function render(el, ctx) {
    const { state, model, shapes } = ctx;
    if (!RELIGION || !HISTORY) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        [RELIGION, HISTORY] = await Promise.all([
            fetch('data/canon/religion-map.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => null),
            fetch('data/history/script-history.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => null),
        ]);
    }
    if (!RELIGION?.states) { el.innerHTML = '<div class="hint">No religion map: data/canon/religion-map.json is missing (scripts/build-script-history.js keeps it where andah-atlas is).</div>'; return; }
    state.by ??= 'faith';

    const living = (id) => model.byId.get(id)?.died == null;
    const mainOf = mainLanguages(ctx, living);
    const rows = new Map();
    for (const country of Object.keys(shapes.shapes)) {
        const fs = faithsOf(RELIGION.states[country]?.people);
        const faith = Object.keys(fs)[0] ?? null;
        const holy = faith ? SACRED[faith] : null;
        const main = mainOf.get(country)?.id ?? null;
        let relation = null;
        if (holy && main && model.byId.has(holy.lang)) {
            relation = isAncestor(model, holy.lang, main) ? 'own' : rootOf(model, holy.lang) === rootOf(model, main) ? 'sister' : 'foreign';
        }
        rows.set(country, { country, faith, share: faith ? fs[faith] : 0, holy, main, relation });
    }
    const nameOf = (id) => model.byId.get(id)?.name ?? id;
    const fill = (c) => {
        const r = rows.get(c);
        if (!r?.faith) return 'var(--bg-sunken)';
        return state.by === 'faith' ? FAITH_COLOUR[r.faith] : r.relation ? RELATION[r.relation].color : 'var(--bg-sunken)';
    };
    const title = (c) => {
        const r = rows.get(c);
        if (!r?.faith) return `${c}: no faith on the map`;
        return `${c}: ${r.faith} (${Math.round(r.share * 100)}%), holy language ${r.holy ? nameOf(r.holy.lang) : 'none named'}; people speak ${r.main ? nameOf(r.main) : 'no living language'}${r.relation ? `: ${RELATION[r.relation].label}` : ''}`;
    };
    const map = countryMap(shapes, { fill, title, selected: state.sel });

    // per holy language: how many countries hold it as their own, a related, or a foreign tongue
    const byFaith = new Map();
    for (const r of rows.values()) {
        if (!r.faith) continue;
        const e = byFaith.get(r.faith) || { own: 0, sister: 0, foreign: 0, none: 0 };
        e[r.relation || 'none']++;
        byFaith.set(r.faith, e);
    }
    const faithRows = [...byFaith].sort((a, b) => Object.values(b[1]).reduce((x, y) => x + y) - Object.values(a[1]).reduce((x, y) => x + y)).map(([f, e]) => {
        const h = SACRED[f];
        return `<tr><td><i class="lt-sw" style="background:${FAITH_COLOUR[f]}"></i>${esc(f)}</td><td>${h ? `${esc(nameOf(h.lang))} <span class="hint">as of ${yearLabel(h.year)}</span>` : '<span class="hint">none named</span>'}</td><td>${e.own}</td><td>${e.sister}</td><td>${e.foreign}</td></tr>`;
    }).join('');

    // the selected country: its faiths, and when its people's language came under the holy language
    const sel = state.sel && rows.get(state.sel);
    const took = sel?.main ? HISTORY?.faiths?.[sel.main] : null;
    const side = sel ? `<h3>${esc(sel.country)}</h3>
        <div>${Object.entries(faithsOf(RELIGION.states[sel.country]?.people)).map(([f, x]) => `<span style="white-space:nowrap;margin-right:8px"><i class="lt-sw" style="background:${FAITH_COLOUR[f]}"></i>${esc(f)} ${Math.round(x * 100)}%</span>`).join('') || '<span class="hint">no faith on the map</span>'}</div>
        ${sel.holy ? `<p>Worship in <b>${esc(nameOf(sel.holy.lang))}</b>; the people speak <b>${sel.main ? esc(nameOf(sel.main)) : 'no living language'}</b>${sel.relation ? `, so the holy language is ${esc(RELATION[sel.relation].label)} (on Earth: ${esc(RELATION[sel.relation].earth)})` : ''}.</p>` : ''}
        ${took ? `<p class="hint">${esc(nameOf(sel.main))}'s line took up ${esc(took.faith)} in ${yearLabel(took.year)}${took.carrier ? `, brought by ${esc(nameOf(took.carrier))} speakers` : ''}${took.homeland ? ', in the faith\u2019s homeland' : ''} (script history).</p>` : ''}
        ${sel.main ? `<button class="btn" data-focus-lang="${esc(sel.main)}">Show ${esc(nameOf(sel.main))} in the tree</button>` : ''}`
        : '<div class="hint">Click a country for its faiths and holy language.</div>';

    const lg = state.by === 'faith'
        ? Object.entries(FAITH_COLOUR).map(([f, c]) => ({ label: `${f}: ${SACRED[f] ? nameOf(SACRED[f].lang) : 'no holy language named'}`, color: c }))
        : Object.values(RELATION).map((r) => ({ label: r.label, color: r.color }));
    el.innerHTML = `
      <style>.lt-sw{display:inline-block;width:11px;height:11px;border-radius:2px;margin-right:4px;vertical-align:-1px}</style>
      <div class="views-controls">
        <label>Colour by <select id="lt-by"><option value="faith"${state.by === 'faith' ? ' selected' : ''}>faith and its holy language</option><option value="relation"${state.by === 'relation' ? ' selected' : ''}>the holy language against the people's own</option></select></label>
        <span class="hint">1765, from your religion map: each country's largest faith, the language it worships in, and how far that is from what the people speak.</span>
      </div>
      <div class="views-split">
        <div class="views-main">${map}${legend([...lg, { label: 'no faith on the map', color: 'var(--bg-sunken)' }])}
          <h4>Holy languages and the peoples who pray in them</h4>
          <table class="kv-table"><tr><th>Faith</th><th>Holy language</th><th title="The people's own language descends from it">Own old tongue</th><th title="Same family, another branch">Related</th><th title="Another family">Foreign</th></tr>${faithRows}</table>
          <p class="hint">The further the holy language is from the people's speech, the sharper the split between the language of worship and of daily life (Ferguson 1959), and the more its words arrive as learned loans rather than inherited ones. Kallimethra, like Christianity, travelled in many scripts; its holy language is still the one its first carriers spoke.</p>
        </div>
        <div class="views-side">${side}</div>
      </div>`;
    el.querySelector('#lt-by').addEventListener('change', (e) => { state.by = e.target.value; render(el, ctx); });
    makeZoomable(el.querySelector('.views-map'), state, 'liturgical');
    el.querySelector('.views-map')?.addEventListener('click', (e) => {
        const c = e.target.closest('[data-country]');
        if (c) { state.sel = c.getAttribute('data-country'); render(el, ctx); }
    });
}
