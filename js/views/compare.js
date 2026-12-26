/**
 * Compare two: any two languages side by side. How they are related and when
 * they parted, how many of the 207 basic meanings they still say with one
 * root, their grammar and sounds, and the words themselves to hear. All from
 * data/views.json, so it is instant and changes nothing.
 */

import { esc } from '../views.js';
import { compare } from './drift-measure.js';
import { shownGloss } from '../engine/lexicon/relabel.js';
import { sayButton } from '../speech.js';

/** The grammar rows: [key in views.json features, label]. */
const GRAMMAR = [['order', 'Word order'], ['cases', 'Cases'], ['genders', 'Genders'], ['toneLevels', 'Tone levels'],
    ['consonants', 'Consonants'], ['vowels', 'Vowels'], ['classifiers', 'Classifiers'], ['definiteArticle', '“The”'],
    ['pastTense', 'Past tense'], ['futureTense', 'Future tense'], ['evidentials', 'Marking how you know'],
    ['clusivity', 'Two kinds of “we”'], ['polite', 'Polite “you”']];

const shown = (v) => (v === true ? 'yes' : v === false ? 'no' : v == null || v === '' ? '–' : String(v));

/** A language and its ancestors, nearest first. */
function line(model, id) {
    const out = [];
    for (let l = model.byId.get(id); l && out.length < 80; l = model.byId.get(l.parentId)) out.push(l);
    return out;
}

/** How two languages stand to each other, in a sentence. */
function relation(model, a, b, year) {
    const A = line(model, a), B = line(model, b);
    const at = A.findIndex((l) => B.some((m) => m.id === l.id));
    if (at < 0) return 'No known common ancestor: any likeness is chance or borrowing.';
    const common = A[at];
    const bt = B.findIndex((l) => l.id === common.id);
    if (at === 0) return `${common.name} is an ancestor of ${B[0].name}.`;
    if (bt === 0) return `${common.name} is an ancestor of ${A[0].name}.`;
    // they parted when the first of the two lines left the common language
    const split = Math.min(A[at - 1].born, B[bt - 1].born);
    const when = split < 0 ? `${-split} BFA` : `${split} AFA`;
    return `Both come from ${common.name}. They parted around ${when}, ${year - split} years before ${year}.`;
}

export function render(el, ctx) {
    const { model, views, state, presentYear } = ctx;
    const ids = Object.keys(views.languages).filter((id) => model.byId.has(id));
    const name = (id) => model.byId.get(id).name;
    const byName = new Map(ids.map((id) => [name(id).toLowerCase(), id]));
    // "Compare" on a language's panel arrives as lang
    if (state.lang) { if (views.languages[state.lang]) { if (state.lang === state.b) state.b = state.a; state.a = state.lang; } state.lang = null; }
    const living = ids.filter((id) => model.byId.get(id).died == null).sort((x, y) => (model.byId.get(y).speakers?.l1 ?? 0) - (model.byId.get(x).speakers?.l1 ?? 0));
    if (!ids.includes(state.a)) state.a = living[0];
    if (!ids.includes(state.b) || state.b === state.a) state.b = living.find((id) => id !== state.a);
    const { a, b } = state;
    const A = views.languages[a], B = views.languages[b];
    const r = compare(A, B, views.glosses);
    const same = r.kept, pct = r.both ? Math.round((100 * same) / r.both) : null;

    const pa = new Set(A.phonemes), pb = new Set(B.phonemes);
    const sounds = (list) => (list.length ? list.map((p) => `<span class="cmp-ph">${esc(p)}</span>`).join('') : '<span class="hint">none</span>');

    const words = views.glosses.map((g, i) => ({ g, x: A.words[i], y: B.words[i], same: A.ids[i] && A.ids[i] === B.ids[i] && A.ids[i] !== 'compound' }))
        .filter((w) => w.x && w.y && (state.only === 'same' ? w.same : state.only === 'different' ? !w.same : true));

    const pick = (key, id) => `<input data-cmp="${key}" list="cmp-names" value="${esc(name(id))}" style="width:170px">`;
    el.innerHTML = `
      <div class="views-controls">
        <label>Compare ${pick('a', a)}</label><label>with ${pick('b', b)}</label>
        <button type="button" class="btn" id="cmp-swap">Swap</button>
        <button type="button" class="btn btn-accent" id="cmp-random">Surprise me</button>
        <datalist id="cmp-names">${ids.map((id) => `<option value="${esc(name(id))}">`).join('')}</datalist>
      </div>
      <p class="cmp-rel">${esc(relation(model, a, b, presentYear))}</p>
      ${pct == null ? '' : `<p><b class="cmp-pct">${pct}%</b> of ${r.both} basic meanings are still said with the same root${r.sound == null ? '' : `, and those words sound ${Math.round(100 * (1 - r.sound))}% alike`}.</p>`}
      <div class="views-cols">
        <div><h4>Grammar <span class="hint">differences in bold</span></h4>
          <table class="views-table compact"><tr><th></th><th>${esc(name(a))}</th><th>${esc(name(b))}</th></tr>
          ${GRAMMAR.map(([k, label]) => { const x = shown(A.features[k]), y = shown(B.features[k]); return `<tr><td class="hint">${label}</td><td>${x === y ? esc(x) : `<b>${esc(x)}</b>`}</td><td>${x === y ? esc(y) : `<b>${esc(y)}</b>`}</td></tr>`; }).join('')}</table>
          <h4>Sounds</h4>
          <div class="kv"><b>Both:</b> ${sounds([...pa].filter((p) => pb.has(p)))}</div>
          <div class="kv"><b>Only ${esc(name(a))}:</b> ${sounds([...pa].filter((p) => !pb.has(p)))}</div>
          <div class="kv"><b>Only ${esc(name(b))}:</b> ${sounds([...pb].filter((p) => !pa.has(p)))}</div>
        </div>
        <div><h4>Words <select id="cmp-only" aria-label="Which words">${[['all', 'all of them'], ['same', 'same root'], ['different', 'different roots']].map(([v, t]) => `<option value="${v}"${(state.only ?? 'all') === v ? ' selected' : ''}>${t}</option>`).join('')}</select></h4>
          <table class="views-table compact"><tr><th></th><th>${esc(name(a))}</th><th>${esc(name(b))}</th></tr>
          ${words.map((w) => `<tr${w.same ? ' class="cmp-same"' : ''}><td class="hint">${esc(shownGloss(w.g))}</td><td class="ipa">${esc(w.x)} ${sayButton(w.x)}</td><td class="ipa">${esc(w.y)} ${sayButton(w.y)}</td></tr>`).join('')}</table>
        </div>
      </div>`;

    const redraw = () => render(el, ctx);
    el.querySelectorAll('[data-cmp]').forEach((i) => i.addEventListener('change', () => {
        const hit = byName.get(i.value.trim().toLowerCase());
        if (hit) state[i.dataset.cmp] = hit;
        redraw();
    }));
    el.querySelector('#cmp-swap').addEventListener('click', () => { [state.a, state.b] = [state.b, state.a]; redraw(); });
    el.querySelector('#cmp-only').addEventListener('change', (e) => { state.only = e.target.value; redraw(); });
    el.querySelector('#cmp-random').addEventListener('click', () => {
        // a living pair of one family: strangers share nothing worth reading
        const fams = new Map();
        for (const id of living) fams.set(views.languages[id].family, [...(fams.get(views.languages[id].family) ?? []), id]);
        const pool = [...fams.values()].filter((f) => f.length > 1).flatMap((f) => f.map((id) => [id, f]));
        const [x, fam] = pool[Math.floor(Math.random() * pool.length)];
        const rest = fam.filter((id) => id !== x);
        state.a = x; state.b = rest[Math.floor(Math.random() * rest.length)];
        redraw();
    });
}
