// Lost languages overlay: the small dead languages the steered simulation
// invented (sim/, data/sim/lost/). They are NOT in data/languages.json, so this
// is a view-only floating list, off by default, remembered in localStorage like
// the collapse state. Nothing here touches the doc.
//
// data/sim/lost/index.json is a compact row list (id, name, family, born, died,
// cause, nearest city, nation, peak km2); data/sim/lost/<id>.json is the full
// record (wordlist, sentence, cause, names left behind). Built by
// `andah-sim lost` (sim/src/lost.rs).

const KEY = 'andah-langtree-lost-v1';
let index = null;        // { rows: [...], labels: {...} }
let panel = null;
let on = false;
let filter = { q: '', cause: '' };

const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const yl = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);

export function isLostOn() {
    try { return localStorage.getItem(KEY) === '1'; } catch { return false; }
}

function persist() {
    try { localStorage.setItem(KEY, on ? '1' : '0'); } catch { /* ignore */ }
}

async function loadIndex() {
    if (index) return index;
    const r = await fetch('data/sim/lost/index.json');
    if (!r.ok) throw new Error('data/sim/lost/index.json not found (run andah-sim lost)');
    index = await r.json();
    return index;
}

function rowsShown() {
    const q = filter.q.trim().toLowerCase();
    return index.rows.filter((r) => (!filter.cause || r[5] === filter.cause) &&
        (!q || `${r[1]} ${r[2]} ${r[6]} ${r[7]}`.toLowerCase().includes(q)));
}

function paintList() {
    const list = panel.querySelector('.lost-list');
    const rows = rowsShown();
    panel.querySelector('.lost-count').textContent = `${rows.length} of ${index.rows.length}`;
    list.innerHTML = rows.slice(0, 300).map((r) =>
        `<button class="lost-row" data-id="${esc(r[0])}"><b>${esc(r[1])}</b>` +
        `<span>${esc(r[2] || 'older people')} · ${yl(r[3])} to ${yl(r[4])} · near ${esc(r[6])}</span></button>`).join('') +
        (rows.length > 300 ? `<p class="lost-more">${rows.length - 300} more: narrow the search.</p>` : '');
}

async function showDetail(id) {
    const box = panel.querySelector('.lost-detail');
    box.hidden = false;
    box.textContent = 'Loading…';
    try {
        const r = await (await fetch(`data/sim/lost/${id}.json`)).json();
        const s = r.sentence;
        const names = r.placeNames.left.map((c) => `<li>${esc(c.city)} (${esc(c.nation)}): now ${esc(c.nameNow)}${c.meaning ? ` (“${esc(c.meaning)}”)` : ''}</li>`).join('');
        box.innerHTML = `<button class="lost-back">‹ list</button><h3>${esc(r.name)}</h3>` +
            `<p class="lost-m">${esc(r.family || 'older people')} · ${yl(r.born)} to ${yl(r.died)} · near ${esc(r.region.nearestCity)} (${esc(r.region.nation)})</p>` +
            `<p>${esc(r.death.detail)}${r.death.endedBy ? ` Taken over by ${esc(r.death.endedBy)}.` : ''}</p>` +
            `<p><b>Sentence</b> (${esc(s.order)}): <i>${esc(s.text)}</i> = ${esc(s.gloss)}<br>“${esc(s.translation)}”</p>` +
            `<p class="lost-m">${esc(r.lexicon.method)}${r.lexicon.relative ? ` (${esc(r.lexicon.relative)})` : ''}</p>` +
            `<div class="lost-words">${r.lexicon.words.map((w) => `<span>${esc(w.gloss)} <b>${esc(w.text)}</b></span>`).join('')}</div>` +
            (names ? `<p><b>Names left behind</b></p><ul>${names}</ul>` : '') +
            `<p class="lost-m"><a href="data/sim/lost/index.html" target="_blank">Open the full page</a></p>`;
        box.querySelector('.lost-back').addEventListener('click', () => { box.hidden = true; });
    } catch (e) {
        box.textContent = `Could not load ${id}: ${e.message}`;
    }
}

function build(host) {
    panel = document.createElement('aside');
    panel.id = 'lost-panel';
    panel.innerHTML = `<header><b>Lost languages</b> <span class="lost-count"></span><button class="lost-close" aria-label="Hide">×</button></header>` +
        `<p class="lost-m">Invented by the simulation; not in the tree's data. Off by default.</p>` +
        `<input class="lost-q" placeholder="name, family, place" autocomplete="off"><select class="lost-cause"><option value="">any cause</option>` +
        Object.entries(index.labels).map(([k, v]) => `<option value="${esc(k)}">${esc(v)}</option>`).join('') + `</select>` +
        `<div class="lost-list"></div><div class="lost-detail" hidden></div>`;
    host.appendChild(panel);
    panel.querySelector('.lost-q').addEventListener('input', (e) => { filter.q = e.target.value; paintList(); });
    panel.querySelector('.lost-cause').addEventListener('change', (e) => { filter.cause = e.target.value; paintList(); });
    panel.querySelector('.lost-list').addEventListener('click', (e) => {
        const b = e.target.closest('.lost-row');
        if (b) showDetail(b.dataset.id);
    });
    panel.querySelector('.lost-close').addEventListener('click', () => setLost(false));
    paintList();
}

async function apply(btn, host) {
    btn?.setAttribute('aria-pressed', on ? 'true' : 'false');
    if (!on) { if (panel) panel.hidden = true; return; }
    try {
        await loadIndex();
        if (!panel) build(host);
        panel.hidden = false;
    } catch (e) {
        on = false; persist();
        btn?.setAttribute('aria-pressed', 'false');
        console.warn('lost languages:', e.message);
    }
}

let ctx = null;
export function setLost(v) { on = !!v; persist(); if (ctx) apply(ctx.btn, ctx.host); }

export function initLost({ button, host }) {
    ctx = { btn: button, host };
    on = isLostOn();
    button?.addEventListener('click', () => setLost(!on));
    apply(button, host);
}
