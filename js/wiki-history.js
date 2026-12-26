/**
 * The wiki's dated history beside the languages it touched (improvements
 * list, item 12): conquests, occupations, settlements and the years colonies
 * became independent, as marks on the tree and a section in the panel. Read
 * from data/history/wiki-events.json; the engine never reads it, so it
 * changes no word. The marks can be turned off ("Wiki history").
 */

const KEY = 'language-tree-wiki-history';
let data = null;
let on = (() => { try { return localStorage.getItem(KEY) !== '0'; } catch { return true; } })();
const cache = new WeakMap();   // model -> Map(language id -> marks)

const esc = (s) => String(s).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);
const yearLabel = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);

/** Who of a language's line was spoken in a year: itself, or the ancestor it still was. */
export function aliveInLine(model, id, year) {
    let l = model.byId.get(id);
    for (let n = 0; l && l.born > year && l.parentId && n < 60; n++) l = model.byId.get(l.parentId);
    return l && l.born <= year ? l.id : null;
}

/** Every language's marks, oldest first: { id, label, year, endYear?, when, kind, role, others, page? }. */
export function marksOf(model, source = data) {
    if (!source) return new Map();
    if (source === data && cache.has(model)) return cache.get(model);
    const out = new Map();
    const put = (langId, year, mark) => {
        const id = aliveInLine(model, langId, year);
        if (!id) return;
        const list = out.get(id) || out.set(id, []).get(id);
        // two of one mother's daughters share her mark
        if (!list.some((m) => m.id === mark.id && m.role === mark.role)) list.push(mark);
    };
    for (const e of source.events) {
        const { from, to, ...rest } = e;
        for (const id of to) put(id, e.year, { ...rest, role: 'to', others: from });
        for (const id of from) put(id, e.year, { ...rest, role: 'from', others: to });
    }
    for (const c of source.colonies) {
        const mark = { id: `free-${c.colony}`, label: `${c.colony} becomes independent of ${c.power}`, year: c.year, endYear: c.endYear, when: c.endYear ? `${c.year} to ${c.endYear} AFA` : yearLabel(c.year), kind: 'independence', note: c.note };
        for (const id of c.to) put(id, c.year, { ...mark, role: 'to', others: c.from });
        for (const id of c.from) put(id, c.year, { ...mark, role: 'from', others: c.to });
    }
    for (const list of out.values()) list.sort((a, b) => a.year - b.year);
    if (source === data) cache.set(model, out);
    return out;
}

/** What the tree draws: marks on the languages things were done to, or nothing when turned off. */
export const treeMarks = (model) => (on && data ? marksOf(model) : null);

const SHAPE = { conquest: 'M0,-6 6,0 0,6 -6,0Z', settlement: 'M-5,-5H5V5H-5Z', other: 'M0,-5A5,5 0 1 1 0,5A5,5 0 1 1 0,-5Z', independence: 'M0,-6 6,5 -6,5Z' };

/** One language's marks down its line, for view.js: `top` is where its box ends, `bottom` where its line does. */
export function marksSvg(marks, { x, boxRight, top, bottom, screenY, height, scale, selected, langId }) {
    let svg = '', lastLabel = -Infinity;
    const groups = new Map();   // marks a few pixels apart become one, with its number
    for (const m of marks) {
        if (m.role !== 'to') continue;
        const y = Math.round(screenY(m.year));
        if (y < -20 || y > height + 20) continue;
        const near = [...groups.keys()].find((k) => Math.abs(k - y) < 9 * scale);
        if (near != null) groups.get(near).push(m); else groups.set(y, [m]);
    }
    for (const [y, list] of groups) {
        const m = list[0];
        // beside the box while its year falls within it, on the language's line below it
        const mx = y < top ? boxRight : x;
        const end = m.endYear != null ? Math.min(bottom, screenY(m.endYear)) : y;
        const span = end - y > 8 && mx === x ? `<line class="wk-span" x1="${x}" x2="${x}" y1="${y}" y2="${end}"/>` : '';
        const label = selected && y - lastLabel > 13 ? `<text class="wk-label" x="${mx + 10}" y="${y + 3.5}">${esc(m.when)}: ${esc(m.label)}${list.length > 1 ? ` (+${list.length - 1})` : ''}</text>` : '';
        if (label) lastLabel = y;
        svg += `<g class="wk wk-${m.kind}" data-wiki="${esc(langId)}">${span}<path transform="translate(${mx} ${y}) scale(${Math.max(0.55, scale)})" d="${SHAPE[m.kind] ?? SHAPE.other}"/>${label}`
            + `<title>${esc(list.map((e) => `${e.when}: ${e.label}`).join('\n'))}</title></g>`;
    }
    return svg;
}

/** The panel's section for a language, or nothing. */
export function historyHtml(model, id) {
    const marks = marksOf(model).get(id);
    if (!marks?.length) return '';
    const names = (ids) => ids.map((o) => model.byId.get(o)).filter(Boolean).map((l) => `<button class="linklike" data-select="${esc(l.id)}">${esc(l.name)}</button>`).join(', ');
    const row = (m) => `<div class="kv">${esc(m.when)}: ${esc(m.label)}${m.others.length ? ` <span class="hint">${m.role === 'to' ? 'from speakers of' : 'to speakers of'}</span> ${names(m.others)}` : ''}${m.page ? ` <span class="hint">(wiki: ${esc(m.page)})</span>` : ''}</div>`;
    const done = marks.filter((m) => m.role === 'to'), did = marks.filter((m) => m.role === 'from');
    const SHOWN = 8;
    const list = (l) => l.slice(0, SHOWN).map(row).join('') + (l.length > SHOWN ? `<details><summary>${l.length - SHOWN} more</summary>${l.slice(SHOWN).map(row).join('')}</details>` : '');
    return `<div class="panel-section"><h3>What happened to its speakers</h3>${list(done) || '<div class="hint">Nothing dated on the wiki.</div>'}${did.length ? `<h3>What its speakers did elsewhere</h3>${list(did)}` : ''}</div>`;
}

export async function initWikiHistory({ button, changed }) {
    const show = () => button?.setAttribute('aria-pressed', on ? 'true' : 'false');
    show();
    button?.addEventListener('click', () => {
        on = !on;
        try { localStorage.setItem(KEY, on ? '1' : '0'); } catch { /* kept for this visit only */ }
        show();
        changed();
    });
    try {
        const r = await fetch('data/history/wiki-events.json', { cache: 'no-store' });
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        data = await r.json();
        changed();
    } catch (e) {
        console.error('The wiki history could not be read:', e);
        if (button) { button.disabled = true; button.title = 'data/history/wiki-events.json could not be read'; }
    }
}
