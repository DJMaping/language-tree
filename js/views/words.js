/**
 * Word across the tree: one meaning in every language, laid out by lineage and
 * coloured by the word it descends from, so cognates, replacements and loans
 * stand out at a glance. The 207 Swadesh meanings, from data/views.json.
 */

import { esc, keyColor } from '../views.js';
import { shownGloss } from '../engine/lexicon/relabel.js';
import { wordGroups, groupKey, endingNote } from './word-groups.js';

export function render(el, ctx) {
    const { views, model, state } = ctx;
    state.gloss ??= 'water';
    state.fam ??= Object.keys(views.families)[0];
    state.dead ??= false;
    const k = views.glosses.indexOf(state.gloss);
    const famIds = Object.keys(views.families);

    const all = [];
    const rows = [];
    const walk = (id, depth) => {
        const l = model.byId.get(id);
        const L = views.languages[id];
        const living = l.died == null && !l.diverged;
        if (L) {
            const row = { id, depth, name: l.name, born: l.born, form: L.words[k], set: L.ids[k], living, reconstructed: l.reconstructed };
            all.push(row);
            if (living || state.dead || !l.parentId) rows.push(row);
        }
        for (const kid of model.languages.filter((x) => x.parentId === id)) walk(kid.id, depth + 1);
    };
    walk(state.fam, 0);

    const groups = wordGroups(all, state.fam, (id) => model.byId.get(id)?.name);
    const byKey = new Map(groups.map((g) => [g.key, g]));
    if (state.pick && !byKey.has(state.pick)) state.pick = null;
    const colorOf = (g) => (!g || (g.key === 'compound' && g.first.id !== state.fam) ? 'var(--muted)' : keyColor(g.key, 65, 58));
    const living = groups.filter((g) => g.living);
    const n = all.filter((r) => r.living && r.set).length;
    el.innerHTML = `
      <div class="views-controls">
        <label>Meaning <select id="w-gloss">${views.glosses.map((g) => `<option value="${esc(g)}"${g === state.gloss ? ' selected' : ''}>${esc(shownGloss(g))}</option>`).join('')}</select></label>
        <label>Family <select id="w-fam">${famIds.map((f) => `<option value="${f}"${f === state.fam ? ' selected' : ''}>${esc(views.families[f].name)}</option>`).join('')}</select></label>
        <label><input type="checkbox" id="w-dead"${state.dead ? ' checked' : ''}> include older stages</label>
        <span class="hint">${living.length === 1 ? 'Every living language here uses' : `The ${n} living languages here use`} ${living.length === 1 ? 'the same word' : `${living.length} different words`} for “${esc(shownGloss(state.gloss))}”. Press a word below to pick out who has it.</span>
      </div>
      <div class="word-key">${living.map((g) => `<button class="word-group${state.pick === g.key ? ' on' : ''}" data-word-group="${esc(g.key)}">
          <b style="color:${colorOf(g)}">${g.letter}</b><span>${esc(g.text)}</span><span class="hint">${g.living} living</span></button>`).join('')}</div>
      <div class="word-tree">${rows.map((r) => {
        const g = byKey.get(groupKey(r.set));
        return `<div class="word-row${r.living ? '' : ' dead'}${state.pick && g?.key !== state.pick ? ' faded' : ''}" style="padding-left:${r.depth * 16}px">
          <button class="linklike" data-focus-lang="${esc(r.id)}">${esc(r.name)}</button>
          <span class="word-form" style="color:${colorOf(g)}">${r.form ? `${r.reconstructed ? '*' : ''}${esc(r.form)}` : '—'}</span>
          <span class="hint">${g ? `${g.living ? g.letter : ''} ${esc(endingNote(r.set))}` : ''}</span></div>`;
      }).join('')}</div>
      <div class="hint">Forms are in IPA. The same letter and colour means the same original word; a language with another letter from its sisters replaced the word or borrowed one.</div>`;
    el.querySelectorAll('[data-word-group]').forEach((b) => b.addEventListener('click', () => { state.pick = state.pick === b.dataset.wordGroup ? null : b.dataset.wordGroup; render(el, ctx); }));
    el.querySelector('#w-gloss').addEventListener('change', (e) => { state.gloss = e.target.value; state.pick = null; render(el, ctx); });
    el.querySelector('#w-fam').addEventListener('change', (e) => { state.fam = e.target.value; state.pick = null; render(el, ctx); });
    el.querySelector('#w-dead').addEventListener('change', (e) => { state.dead = e.target.checked; render(el, ctx); });
}
