/**
 * Specimens: every script Andah prints in 1765 on one page, the same words in
 * each, grouped by the invention it comes from (as a type foundry's specimen
 * book, or a poster of the world's scripts). For judging the faces together:
 * whether sister scripts differ enough, whether a face reads as one set
 * (writing-systems-plan.md, "open for DJ").
 *
 * The words are each script's own language's, from data/views.json (the 207
 * meanings of every language), so nothing is derived here.
 */

import { esc } from '../views.js';
import { writeWord, wordSvg } from '../engine/script/write.js';
import { parseWord } from '../engine/features.js';
import { shownGloss } from '../engine/lexicon/relabel.js';

const WORDS = ['water', 'fire', 'sun', 'moon', 'mountain', 'mother', 'name', 'bird'];
const TYPE = { alphabet: 'alphabet', abjad: 'abjad', abugida: 'abugida', logographic: 'word-signs', logosyllabic: 'word-signs and syllables', hieroglyphic: 'hieroglyphs', syllabary: 'syllabary' };
const DIRECTION = { ltr: 'left to right', rtl: 'right to left', ttb: 'top to bottom', boustrophedon: 'boustrophedon' };
let VIEWS = null;
window.addEventListener('andah:builds-changed', () => { VIEWS = null; });

export async function renderSpecimens(body, { stages, model, state, open }) {
    if (!VIEWS) {
        body.innerHTML = '<div class="hint">Reading the languages\' words…</div>';
        const res = await fetch('data/views.json', { cache: 'no-store' });
        if (!res.ok) { body.innerHTML = '<div class="views-empty">data/views.json is missing: run npm run views.</div>'; return; }
        VIEWS = await res.json();
    }
    const byId = new Map(stages.map((s) => [s.id, s]));
    const rootOf = (s) => { let r = s; while (r.parent && byId.has(r.parent)) r = byId.get(r.parent); return r; };
    const tips = stages.filter((s) => !stages.some((x) => x.parent === s.id) && s.users.some((u) => u.until == null));   // (a script given up, as Nemila, is no face of 1765)
    state.spWords ??= WORDS.join(' ');
    const glosses = state.spWords.split(/[\s,]+/).filter(Boolean);
    const gi = new Map(VIEWS.glosses.map((g, i) => [g, i]));

    // a script's words: its own language's, else a user's that the views know
    const card = (s) => {
        const lang = [s.language, ...(s.users || []).map((u) => u.lang)].find((id) => VIEWS.languages[id]);
        const L = lang && VIEWS.languages[lang];
        const words = L ? glosses.map((g) => ({ g, ipa: gi.has(g) ? L.words[gi.get(g)] : null })).filter((w) => w.ipa) : [];
        let written = [];
        try { written = words.map((w) => writeWord(s, parseWord(w.ipa), w.g, null)).filter((w) => w.length); } catch { written = []; }
        const vertical = s.direction === 'ttb';
        return `<div class="sp-card${vertical ? ' sp-v' : ''}">
          <div class="sp-head"><button class="linklike" data-stage="${esc(s.id)}">${esc(s.name.replace(/ script( in print)?$/, ''))}</button>
            <span class="hint">${esc(TYPE[s.type] ?? s.type)}, ${esc(DIRECTION[s.direction] ?? s.direction)}${lang ? ` · ${esc(model.byId.get(lang)?.name ?? lang)}` : ''}</span></div>
          <div class="sp-text">${written.length ? wordSvg(s, written, vertical ? 26 : 30) : '<span class="hint">no words to write</span>'}</div>
          <div class="hint sp-gloss">${words.map((w) => `${esc(shownGloss(w.g))} /${esc(w.ipa)}/`).join(' · ')}</div></div>`;
    };
    const groups = new Map();
    for (const s of tips) { const r = rootOf(s); if (!groups.has(r.id)) groups.set(r.id, { root: r, tips: [] }); groups.get(r.id).tips.push(s); }

    body.innerHTML = `<div class="hint">Every face Andah prints in 1765, the same meanings in each script's own language, grouped by the invention it comes from. Click a name to open that script.</div>
      <div class="views-controls"><label>Meanings <input id="sp-words" value="${esc(state.spWords)}" style="width:420px" title="any of the 207 core meanings, separated by spaces"></label></div>
      ${[...groups.values()].map((g) => `<h4 class="ty-head">From ${esc(g.root.name)} <span class="hint">${g.tips.length} face${g.tips.length === 1 ? '' : 's'}</span></h4>
        <div class="sp-grid">${g.tips.map(card).join('')}</div>`).join('')}`;
    body.querySelector('#sp-words').addEventListener('change', (e) => { state.spWords = e.target.value; renderSpecimens(body, { stages, model, state, open }); });
    body.querySelectorAll('[data-stage]').forEach((b) => b.addEventListener('click', () => open(b.dataset.stage)));
}
