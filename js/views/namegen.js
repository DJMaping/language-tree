/**
 * Name generator (DJ, 20 Dec 2026): people's and place names for any
 * language and any era, for DJ's writing. A year slider runs along the
 * language's line (its proto-languages and old stages included); the names
 * are made in the stage spoken that year, from its own words and sounds,
 * with what each one means ("son of the smith", "ford of oaks"), a ♀ or ♂
 * where the culture marks it, a ▶ to hear it, its script, and a button that
 * copies the list.
 *
 * It adds no engine of its own: people come from lexicon/people.js (the
 * family's naming customs, lexicon/naming.js customsOf for the language's
 * descent, second names and marriage as they stood that year) and places
 * from lexicon/placenames.js (the towns and rivers as Earth's toponymy
 * names them: head words ranked on the real curve, most modifiers a
 * person's or a river's name, half past reading), the rivers separately.
 * Made live, so a reroll renames everything.
 */

import { esc } from '../views.js';
import { projectFor, configFor, stateAtYear } from '../lang-project.js';
import { loadScripts, scriptOf, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord, wordSvg } from '../engine/script/write.js';
import { namingCustoms, makePeople } from '../engine/lexicon/people.js';
import { customsOf, describeCustoms } from '../engine/lexicon/naming.js';
import { makePlaceNames } from '../engine/lexicon/placenames.js';
import { derive } from '../engine/rng.js';
import { parseWord } from '../engine/features.js';
import { sayButton } from '../speech.js';

let SCRIPTS = null;
let REAL = null;   // data/real-toponymy.json, once loaded
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const KINDS = [['people', 'people'], ['places', 'towns and villages'], ['rivers', 'rivers']];

/** The line of a language from its oldest ancestor down, and the years it spans. */
function lineOf(model, lang) {
    const line = [];
    for (let n = lang; n; n = n.parentId ? model.byId.get(n.parentId) : null) line.unshift(n);
    return line;
}

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!SCRIPTS) { el.innerHTML = '<div class="hint">Loading the scripts…</div>'; SCRIPTS = await loadScripts(); }
    if (!REAL) { try { REAL = await (await fetch('data/real-toponymy.json')).json(); } catch { REAL = null; } }
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu').sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    state.kind ??= 'people';
    state.sex ??= 'mixed';
    state.count ??= 20;
    state.batch ??= 1;
    const lang = model.byId.get(state.lang);
    const line = lang ? lineOf(model, lang) : [];
    const first = Math.round(line[0]?.born ?? -1000);
    const last = Math.round(Math.min(presentYear, model.diedOf?.(lang) ?? presentYear));
    state.year = Math.max(first, Math.min(last, Math.round(state.year ?? last)));
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="ng-lang" list="ng-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="ng-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Names of <select id="ng-kind">${KINDS.map(([v, t]) => `<option value="${v}"${v === state.kind ? ' selected' : ''}>${t}</option>`).join('')}</select></label>
        ${state.kind === 'people' ? `<label><select id="ng-sex">${[['mixed', 'men and women'], ['men', 'men'], ['women', 'women']].map(([v, t]) => `<option value="${v}"${v === state.sex ? ' selected' : ''}>${t}</option>`).join('')}</select></label>` : ''}
        <label>How many <input id="ng-count" type="number" min="1" max="200" value="${state.count}" style="width:5em"></label>
        <label>Year <input id="ng-year-n" type="number" value="${state.year}" style="width:6.5em"></label>
        <input id="ng-year" type="range" min="${first}" max="${last}" value="${state.year}" style="min-width:220px" aria-label="Year along the language's line">
        <button class="btn" id="ng-more">Make more</button>
        <button class="btn" id="ng-copy">Copy the list</button>
      </div><div id="ng-out"><div class="hint">Working it out…</div></div>`;
    const again = () => render(el, ctx);
    el.querySelector('#ng-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; state.year = undefined; state.batch = 1; again(); } });
    el.querySelector('#ng-kind').addEventListener('change', (e) => { state.kind = e.target.value; again(); });
    el.querySelector('#ng-sex')?.addEventListener('change', (e) => { state.sex = e.target.value; again(); });
    el.querySelector('#ng-count').addEventListener('change', (e) => { state.count = Math.max(1, Math.min(200, Math.round(+e.target.value) || 20)); again(); });
    el.querySelector('#ng-year').addEventListener('change', (e) => { state.year = +e.target.value; again(); });
    el.querySelector('#ng-year-n').addEventListener('change', (e) => { state.year = Math.round(+e.target.value || last); again(); });
    el.querySelector('#ng-more').addEventListener('click', () => { state.batch += 1; again(); });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#ng-out');
    try {
        // the stage of the line spoken that year
        const node = [...line].reverse().find((n) => (n.born ?? -Infinity) <= state.year) ?? line[0];
        const project = projectFor(model, node.id, presentYear);
        const st = stateAtYear(project, node.id, state.year) || project.stateOf(node.id);
        const rootId = model.familyRootOf.get(node.id);
        const familySeed = configFor(rootId, model)?.seed ?? rootId;
        const seedOf = (id) => { const r = model.familyRootOf.get(id); return configFor(r, model)?.seed ?? r; };
        const own = customsOf(model, node.id, state.year, { seedOf, possessorFirst: (id) => { try { return project.stateOf(id)?.syntax?.genitive === 'GenN'; } catch { return false; } } });
        const customs = { ...namingCustoms(familySeed, model.byId.get(node.id)?.uid ?? node.id, st), ...own };
        const sc = scriptOf(SCRIPTS, node.id, state.year, (x) => model.byId.get(x)?.parentId, st);
        const writtenWords = (parts, name) => {
            if (!sc) return '';
            try {
                const w = parts.map((x, i) => writeWord(sc.stage, x, null, st.phonotactics, { capital: !!sc.stage.bicameral, name: !!name })).filter((x) => x.length);
                return w.length ? `<span style="display:inline-block;max-width:260px;overflow:hidden;color:var(--text)">${wordSvg(sc.stage, w, 20)}</span>` : '';
            } catch (e) { console.warn('namegen script', e); return ''; }
        };
        const rows = [];   // { name, ipa, meaning, sex?, note?, written }
        let head = '';
        if (state.kind === 'people') {
            const people = makePeople(st, customs, { count: state.count, sex: state.sex, year: state.year, seed: `${node.id}|${state.year}|${state.batch}|${state.sex}` });
            for (const p of people) rows.push({ name: p.full, ipa: p.ipa, sex: p.sex, meaning: `“${p.given.meaning}”${p.family ? `, ${p.family.meaning}` : ''}`, written: writtenWords(p.parts.map((x) => x.form)) });
            head = `${esc(node.name)} in ${yr(state.year)}: ${esc(describeCustoms(customs))}.`;
        } else {
            if (!REAL) throw new Error('data/real-toponymy.json could not be loaded');
            const foundersAt = (s) => makePeople(s, customs, { count: 120, seed: `founders:${node.id}:${s.langId}` })
                .map((p) => ({ form: p.given?.form, spelling: p.given?.spelling, family: p.family ? { spelling: p.family.spelling, ipa: p.family.ipa } : null }))
                .filter((p) => p.form?.length);
            const made = makePlaceNames(project, node.id, derive('namegen', node.id, String(state.batch)), { count: Math.max(60, state.count * 3), real: REAL, taken: new Map(), country: node.id, foundersAt });
            const list = state.kind === 'rivers' ? made.rivers : made.names;
            for (const n of list.slice(0, state.count)) {
                rows.push({ name: n.name, ipa: n.ipa, meaning: `“${n.meaning}”`, note: n.coinedIn ? `coined in ${n.coinedIn}${n.worn ? ', worn since' : ''}` : '', written: n.ipa ? writtenWords(n.ipa.split(' ').map((w) => parseWord(w)), true) : '' });
            }
            head = `${esc(node.name)}: the ${state.kind === 'rivers' ? 'rivers, the oldest names a land has' : 'towns and villages'} the language names, from the stage spoken ${yr(Math.min(state.year, presentYear))} back to older stages it coins in.`;
        }
        out.innerHTML = `<div class="hint">${head}${sc ? ` Written in the ${esc(sc.stage.name)}.` : ''}</div>
          <table class="views-table"><tr><th>Name</th><th>Written</th><th>Said</th><th>What it means</th></tr>
          ${rows.map((r) => `<tr><td><b>${esc(r.name)}</b>${r.sex ? ` <span class="hint" title="${r.sex === 'f' ? 'a woman' : 'a man'}">${r.sex === 'f' ? '♀' : '♂'}</span>` : ''}</td><td>${r.written}</td>
            <td class="ipa">/${esc(r.ipa)}/ ${sayButton(r.ipa, 'Hear it', st)}</td><td class="hint">${esc(r.meaning)}${r.note ? `<div>${esc(r.note)}</div>` : ''}</td></tr>`).join('')}</table>`;
        el.querySelector('#ng-copy').addEventListener('click', (e) => {
            const text = rows.map((r) => `${r.name}${r.sex ? ` (${r.sex === 'f' ? 'f' : 'm'})` : ''}\t/${r.ipa}/\t${r.meaning.replace(/[“”]/g, '"')}`).join('\n');
            navigator.clipboard?.writeText(text).then(() => { e.target.textContent = 'Copied'; setTimeout(() => { e.target.textContent = 'Copy the list'; }, 1500); }).catch(() => { e.target.textContent = 'Could not copy'; });
        });
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
