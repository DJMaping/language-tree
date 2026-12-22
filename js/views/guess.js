/**
 * Guess the language (improvements list, item 14): a few everyday words, heard
 * and read, and either four names to choose from or the map to point at. The
 * words are each living language's own from data/views.json, so a question is
 * instant and nothing is derived; they are written in its 1765 script. The
 * score and the best run are kept in this browser. Changes no language.
 */

import { esc, familyIndex } from '../views.js';
import { countryMap } from './geo.js';
import { makeZoomable } from './zoom.js';
import { mainLanguages, centroids } from './main-lang.js';
import { ASKED, question, kmBetween, placePoints } from './guess-pick.js';
import { loadScripts, scriptOf, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord, wordSvg } from '../engine/script/write.js';
import { parseWord } from '../engine/features.js';
import { shownGloss } from '../engine/lexicon/relabel.js';
import { sayButton } from '../speech.js';

const BEST = 'language-tree-guess-best';
let SCRIPTS = null;
if (typeof window !== 'undefined') window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });

const best = () => { try { return +localStorage.getItem(BEST) || 0; } catch { return 0; } };

export async function render(el, ctx) {
    const { model, doc, views, shapes, state, presentYear } = ctx;
    if (!SCRIPTS) { el.innerHTML = '<div class="hint">Loading the scripts…</div>'; SCRIPTS = await loadScripts(); }
    const mainOf = mainLanguages(ctx, (id) => !!views.languages[id]);
    const familyOf = familyIndex(doc, model);
    const nameOf = (id) => model.byId.get(id)?.name ?? id;
    const speaks = new Map();   // language -> the countries it is the main language of
    for (const [country, m] of mainOf) speaks.set(m.id, [...(speaks.get(m.id) || []), country]);
    const pool = [...speaks.keys()].filter((id) => !model.byId.get(id)?.generated).map((id) => ({ id, family: views.languages[id].family }));
    const at = new Map(views.glosses.map((g, i) => [g, i]));

    state.mode ??= 'names';
    state.level ??= 'easy';
    state.asked ??= 0; state.points ??= 0; state.run ??= 0; state.recent ??= [];
    const ask = () => {
        state.q = question(pool, { hard: state.level === 'hard', recent: state.recent, glosses: ASKED.filter((g) => at.has(g)) });
        state.recent = [...state.recent, state.q.id].slice(-Math.floor(pool.length / 2));
        state.answer = null;
        if (state.zoom) delete state.zoom.guess;
    };
    // (a language the chart no longer has, after an edit)
    if (!state.q || !views.languages[state.q.id] || !model.byId.has(state.q.id)) ask();
    const q = state.q, L = views.languages[q.id], done = state.answer != null;
    const words = q.glosses.map((g) => ({ g, ipa: L.words[at.get(g)] })).filter((w) => w.ipa);
    const sc = scriptOf(SCRIPTS, q.id, presentYear, (x) => model.byId.get(x)?.parentId);
    const drawn = (w) => {
        if (!sc) return '';
        try { const out = writeWord(sc.stage, parseWord(w.ipa), w.g, null); return out.length ? wordSvg(sc.stage, [out], 28) : ''; } catch { return ''; }
    };

    const right = state.mode === 'names' ? state.answer === q.id : state.answer && speaks.get(q.id).includes(state.answer);
    const where = speaks.get(q.id);
    const family = (id) => familyOf(id) ?? nameOf(model.familyRootOf.get(id));
    const told = () => {
        const other = state.mode === 'names' ? state.answer : mainOf.get(state.answer)?.id;
        const O = !right && other && other !== q.id ? views.languages[other] : null;
        const only = (a, b) => (a?.phonemes || []).filter((p) => !(b?.phonemes || []).includes(p)).slice(0, 8);
        const has = O ? only(L, O) : [], lacks = O ? only(O, L) : [];
        return `<p><b>${right ? 'Right.' : `It was ${esc(nameOf(q.id))}.`}</b> ${right ? esc(nameOf(q.id)) : 'It'} is a language of the ${esc(family(q.id))} family, spoken in ${esc(where.slice(0, 4).join(', '))}${where.length > 4 ? ` and ${where.length - 4} more` : ''}.${state.mode === 'map' && !right ? ` You were about ${Math.round(state.off / 10) * 10} km away, for ${state.got} points.` : ''}</p>
          ${O && (has.length || lacks.length) ? `<p class="hint">How to tell it from ${esc(nameOf(other))}: ${has.length ? `it has ${esc(has.join(' '))}` : ''}${has.length && lacks.length ? ', and ' : ''}${lacks.length ? `it lacks ${esc(lacks.join(' '))}` : ''}.</p>` : ''}
          <p><button class="btn btn-accent" id="gu-next">Next</button> <button class="linklike" data-focus-lang="${esc(q.id)}">Show it on the tree</button></p>`;
    };
    const choices = () => `<div class="gu-choices">${q.options.map((id) => `<button class="btn${done && id === q.id ? ' gu-right' : done && id === state.answer ? ' gu-wrong' : ''}" data-guess="${esc(id)}"${done ? ' disabled' : ''}>${esc(nameOf(id))}</button>`).join('')}</div>`;
    const map = () => countryMap(shapes, {
        fill: (c) => (done && where.includes(c) ? 'var(--correct-border)' : done && c === state.answer ? 'var(--wrong-border)' : 'var(--bg-sunken)'),
        title: (c) => c, selected: state.answer,
    });

    el.innerHTML = `<div class="views-controls">
        <label>Answer by <select id="gu-mode"><option value="names">choosing a name</option><option value="map">pointing at the map</option></select></label>
        <label id="gu-level-l">Choices <select id="gu-level"><option value="easy">from different families</option><option value="hard">from the same family</option></select></label>
        <span class="hint">${state.asked ? `${state.points} points from ${state.asked} · ` : ''}${state.run} in a row${best() ? ` · best ${best()}` : ''}</span>
      </div>
      <div class="gu-card">
        <h3>Which language is this?</h3>
        <div class="gu-words">${words.map((w) => `<div class="gu-word"><div class="gu-script">${drawn(w)}</div><div>${sayButton(w.ipa, 'Hear it', { langId: q.id })} <span class="gu-ipa">${esc(w.ipa)}</span></div><div class="hint">${esc(shownGloss(w.g))}</div></div>`).join('')}</div>
        ${sc ? '' : '<div class="hint">It has no script of its own on record.</div>'}
        ${state.mode === 'names' ? choices() : done ? '' : '<p>Click a country where it is spoken.</p>'}
        <div aria-live="polite">${done ? told() : ''}</div>
        ${state.mode === 'map' ? map() : ''}
      </div>`;

    const mark = (ok, points) => {
        state.asked += 1; state.points += points; state.run = ok ? state.run + 1 : 0;
        if (state.run > best()) { try { localStorage.setItem(BEST, state.run); } catch { /* kept for this visit only */ } }
        render(el, ctx);
    };
    const mode = el.querySelector('#gu-mode'), level = el.querySelector('#gu-level');
    mode.value = state.mode; level.value = state.level;
    el.querySelector('#gu-level-l').hidden = state.mode === 'map';
    mode.addEventListener('change', () => { state.mode = mode.value; ask(); render(el, ctx); });
    level.addEventListener('change', () => { state.level = level.value; ask(); render(el, ctx); });
    el.querySelector('#gu-next')?.addEventListener('click', () => { ask(); render(el, ctx); });
    el.querySelectorAll('[data-guess]').forEach((b) => b.addEventListener('click', () => {
        state.answer = b.dataset.guess;
        mark(state.answer === q.id, state.answer === q.id ? 100 : 0);
    }));
    const svg = el.querySelector('.views-map');
    if (svg) {
        svg.addEventListener('click', (e) => {
            const c = e.target.closest('[data-country]')?.getAttribute('data-country');
            if (!c || state.answer != null) return;
            const cen = centroids(shapes);
            const ok = where.includes(c);
            state.off = ok ? 0 : Math.min(...where.filter((x) => cen.has(x)).map((x) => kmBetween(cen.get(c), cen.get(x))));
            state.got = placePoints(state.off);
            state.answer = c;
            mark(ok, state.got);
        });
        makeZoomable(svg, state, 'guess');
    }
}
