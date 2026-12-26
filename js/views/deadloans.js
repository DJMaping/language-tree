/**
 * Words from dead languages (Views > Words & names; DJ's language idea 19,
 * 21 Dec 2026): for each language no one speaks any more, the words that
 * living languages still have from it. On Earth: Gaulish left French "chêne"
 * and "charrue", Frankish left it "guerre", Dalmatian left Croatian "jarbol".
 * A language's own ancestors do not count, nor its learned words from them.
 *
 * Data: data/sim/measures/dead-loans.json (engine/src/measures.rs). Changes
 * no word.
 */

import { esc } from '../views.js';

const SHOWN = 60;
const yearLabel = (y) => (y == null ? '' : y < 0 ? `${Math.round(-y)} BFA` : `${Math.round(y)} AFA`);

export function render(el, ctx) {
    const { model, deadloans, state } = ctx;
    const name = (id) => model.byId.get(id)?.name ?? id.replace(/(^|-)(\w)/g, (m, d, c) => (d ? ' ' : '') + c.toUpperCase());
    // lands' names travel far from their first owners (every language of Europe has a word for Greece), so words come first and names apart
    const isName = (g) => /^\p{Lu}/u.test(g);
    const rows = Object.entries(deadloans.from).map(([id, to]) => ({ id, to, words: to.reduce((n, t) => n + t.n, 0), plain: to.reduce((n, t) => n + t.words.filter((w) => !isName(w[0])).length, 0), ended: model.byId.has(id) ? model.diedOf?.(model.byId.get(id)) ?? null : null }))
        .sort((a, b) => b.plain - a.plain || b.words - a.words);
    if (!rows.length) { el.innerHTML = '<div class="views-empty">No living language has words from a dead one.</div>'; return; }
    const pick = rows.find((r) => r.id === state.from) ?? rows[0];
    state.from = pick.id;
    const q = (state.q ?? '').trim().toLowerCase();
    const list = pick.to.flatMap((t) => t.words.map((w) => ({ to: t.to, gloss: w[0], word: w[1], ipa: w[2], donor: w[3], year: w[4] })))
        .filter((w) => !q || w.gloss.toLowerCase().includes(q) || name(w.to).toLowerCase().includes(q));
    // one meaning lent to several languages is one entry of the dictionary
    const entries = new Map();
    for (const w of list) { const k = `${w.gloss}|${w.donor ?? ''}`; if (!entries.has(k)) entries.set(k, { gloss: w.gloss, donor: w.donor, in: [] }); entries.get(k).in.push(w); }
    const all = [...entries.values()].sort((a, b) => b.in.length - a.in.length || a.gloss.localeCompare(b.gloss));
    const dict = all.filter((e) => !isName(e.gloss)), names = all.filter((e) => isName(e.gloss));
    const table = (some) => `<table class="views-table compact"><tr><th>Meaning</th><th>In ${esc(name(pick.id))}</th><th>Living on as</th></tr>${some.slice(0, SHOWN).map((e) => `<tr><td>${esc(e.gloss)}</td><td>${e.donor ? `<span class="ipa">*${esc(e.donor)}</span>` : ''}</td><td>${e.in.slice(0, 8).map((w) => `<b>${esc(w.word)}</b> <span class="hint">${esc(name(w.to))}${w.year != null ? `, ${yearLabel(w.year)}` : ''}</span>`).join('; ')}${e.in.length > 8 ? ` <span class="hint">and ${e.in.length - 8} more</span>` : ''}</td></tr>`).join('')}</table>`;
    el.innerHTML = `<div class="views-controls"><label>Dead language <select id="dw-from">${rows.map((r) => `<option value="${esc(r.id)}"${r.id === pick.id ? ' selected' : ''}>${esc(name(r.id))} (${r.words} words in ${r.to.length})</option>`).join('')}</select></label>
        <label>Find <input id="dw-q" value="${esc(state.q ?? '')}" placeholder="a meaning or a language"></label></div>
      <div class="hint">${rows.length} dead languages left words in living ones. ${esc(name(pick.id))}${pick.ended != null ? `, last spoken around ${yearLabel(pick.ended)},` : ''} is still heard in ${pick.to.length} of them. The commonest dozen words in each are listed.</div>
      ${dict.length ? table(dict) : '<p class="hint">No ordinary words here, only names.</p>'}
      ${dict.length > SHOWN ? `<div class="hint">The first ${SHOWN} of ${dict.length}. Search to find the rest.</div>` : ''}
      ${names.length ? `<h4 class="ty-head">Names of lands and peoples</h4>${table(names)}` : ''}`;
    el.querySelector('#dw-from').addEventListener('change', (e) => { state.from = e.target.value; render(el, ctx); });
    el.querySelector('#dw-q').addEventListener('change', (e) => { state.q = e.target.value; render(el, ctx); });
}
