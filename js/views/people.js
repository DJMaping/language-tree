/**
 * People's names (DJ, 31 Oct 2026): given names, family names and names by a
 * parent, by each family's customs (js/engine/lexicon/people.js), in the
 * language as it stood in any year, each with what it means, how it is said
 * and how it is written; or a whole football squad for a country's team.
 * Made live from the language as it now is, so a reroll renames everyone.
 */

import { esc } from '../views.js';
import { projectFor, configFor, stateAtYear } from '../lang-project.js';
import { loadScripts, scriptOf, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord, wordSvg } from '../engine/script/write.js';
import { namingCustoms, makePeople } from '../engine/lexicon/people.js';
import { customsOf, describeCustoms } from '../engine/lexicon/naming.js';
import { sayButton } from '../speech.js';

let SCRIPTS = null;
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);

/** One change of naming custom (lexicon/naming.js), as a sentence. */
function customSaid(custom, to) {
    if (custom === 'familyFirst') return to ? 'the family name moved in front of the given name' : 'the given name moved in front of the family name';
    if (custom === 'byname') return to ? 'bynames came into use' : 'bynames fell out of use';
    if (custom === 'descent') return `descent came to be reckoned ${{ patrilineal: 'through the father', matrilineal: 'through the mother', bilateral: 'through both parents', double: 'in two separate lines' }[to] ?? to}`;
    if (custom === 'second') return { none: 'second names were dropped', parent: 'people came to be named after a parent', clan: 'clan names came in', inherited: 'family names came in' }[to] ?? `second names: ${to}`;
    if (custom === 'marriage') return { keep: 'wives came to keep their own names', husband: 'wives came to take their husband’s name', both: 'wives came to join their husband’s name to their own', wife: 'husbands came to take their wife’s name' }[to] ?? `marriage names: ${to}`;
    return `${custom}: ${to}`;
}
const SQUAD = [...Array(3).fill('goalkeeper'), ...Array(8).fill('defender'), ...Array(8).fill('midfielder'), ...Array(4).fill('forward')];

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!SCRIPTS) { el.innerHTML = '<div class="hint">Loading the scripts…</div>'; SCRIPTS = await loadScripts(); }
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu').sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    state.year ??= presentYear;
    state.mode ??= 'names';
    state.sex ??= 'mixed';
    state.batch ??= 1;
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="pp-lang" list="pp-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="pp-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Year <input id="pp-year" type="number" value="${state.year}" style="width:7em"></label>
        <label><select id="pp-mode"><option value="names"${state.mode === 'names' ? ' selected' : ''}>twenty names</option><option value="squad"${state.mode === 'squad' ? ' selected' : ''}>a football squad</option></select></label>
        <label><select id="pp-sex">${['mixed', 'men', 'women'].map((s) => `<option${s === state.sex ? ' selected' : ''}>${s}</option>`).join('')}</select></label>
        <button class="btn" id="pp-more">More</button>
      </div><div id="pp-out"><div class="hint">Working it out…</div></div>`;
    const again = () => render(el, ctx);
    el.querySelector('#pp-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; state.batch = 1; again(); } });
    el.querySelector('#pp-year').addEventListener('change', (e) => { state.year = Math.round(+e.target.value || presentYear); again(); });
    el.querySelector('#pp-mode').addEventListener('change', (e) => { state.mode = e.target.value; again(); });
    el.querySelector('#pp-sex').addEventListener('change', (e) => { state.sex = e.target.value; again(); });
    el.querySelector('#pp-more').addEventListener('click', () => { state.batch += 1; again(); });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#pp-out');
    try {
        // the stage of the line spoken that year
        const line = [];
        for (let n = lang; n; n = n.parentId ? model.byId.get(n.parentId) : null) line.unshift(n);
        const year = Math.min(state.year, presentYear);
        const node = [...line].reverse().find((n) => (n.born ?? -Infinity) <= year) ?? line[0];
        const project = projectFor(model, node.id, presentYear);
        const st = stateAtYear(project, node.id, year) || project.stateOf(node.id);
        const rootId = model.familyRootOf.get(node.id);
        const familySeed = configFor(rootId, model)?.seed ?? rootId;
        // the given names by the family's custom (lexicon/people.js); the rest by the language's own customs, inherited and spread by contact (lexicon/naming.js)
        const seedOf = (id) => { const r = model.familyRootOf.get(id); return configFor(r, model)?.seed ?? r; };
        const own = customsOf(model, node.id, year, { seedOf, possessorFirst: (id) => { try { return project.stateOf(id)?.syntax?.genitive === 'GenN'; } catch { return false; } } });
        const customs = { ...namingCustoms(familySeed, model.byId.get(node.id)?.uid ?? node.id, st), ...own };
        const squad = state.mode === 'squad';
        const people = makePeople(st, customs, { count: squad ? SQUAD.length : 20, sex: squad ? (state.sex === 'women' ? 'women' : 'men') : state.sex, year, seed: `${node.id}|${year}|${state.batch}|${state.sex}` });
        const sc = scriptOf(SCRIPTS, node.id, year, (x) => model.byId.get(x)?.parentId, st);
        const written = (p) => {
            if (!sc) return '';
            try { const w = p.parts.map((x) => writeWord(sc.stage, x.form, null, st.phonotactics, { capital: !!sc.stage.bicameral })).filter((x) => x.length); return w.length ? `<span class="pp-w">${wordSvg(sc.stage, w, 20)}</span>` : ''; } catch { return ''; }
        };
        const changed = own.history.filter((h) => h.custom !== 'all').map((h) => `${yr(h.year)}: ${customSaid(h.custom, h.to)}${h.why === 'drift' || h.why === 'family names came in' ? '' : ` (${h.why})`}`);
        out.innerHTML = `<div class="hint">${esc(node.name)} in ${yr(year)}: ${esc(describeCustoms(customs))}.${sc ? ` Written in the ${esc(sc.stage.name)}.` : ''}</div>
          ${changed.length ? `<div class="hint">How the customs came to be, down the line: ${esc(changed.join('; '))}.</div>` : ''}
          <table class="views-table">${squad ? '<tr><th>No.</th><th>Position</th><th>Name</th>' : '<tr><th>Name</th>'}<th>Written</th><th>Said</th><th>What it means</th></tr>
          ${people.map((p, i) => `<tr>${squad ? `<td>${i + 1}</td><td class="hint">${SQUAD[i]}</td>` : ''}<td><b>${esc(p.full)}</b>${squad ? '' : ` <span class="hint">${p.sex === 'f' ? '♀' : '♂'}</span>`}</td><td>${written(p)}</td>
            <td class="ipa">/${esc(p.ipa)}/ ${sayButton(p.ipa, 'Hear it', st)}</td><td class="hint">“${esc(p.given.meaning)}”${p.family ? `, ${esc(p.family.meaning)}` : ''}</td></tr>`).join('')}</table>`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
