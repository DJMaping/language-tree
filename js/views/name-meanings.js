/**
 * Meanings of canon names (DJ, 31 Oct 2026): each canon town of a country,
 * read in a language's sounds and split into its words where they fit
 * (js/engine/text/name-meanings.js), with a line ready for the wiki. A name
 * that reads well is one the language could have made; one that reads as
 * nothing is an old name or a borrowed one, or a candidate for renaming.
 * Live, so a reroll changes what the names mean.
 *
 * For renaming (DJ, 31 Oct 2026: "All the names of the cities ... I will
 * change depending on the language"), each town can show a name of the
 * language's own beside it: a compound of its place-words as its towns are
 * named (lexicon/names.js generateName), with what it means. Suggestions
 * only, for DJ to take or leave; nothing is written anywhere.
 */

import { esc } from '../views.js';
import { projectFor, configFor } from '../lang-project.js';
import { readerJson, readerFrom, readName } from '../engine/text/places.js';
import { nameMeaning, meaningText } from '../engine/text/name-meanings.js';
import { spellEntry } from '../engine/phonology/romanise.js';
import { loadGazetteer } from './places.js';
import { sayButton } from '../speech.js';
import { generateName } from '../engine/lexicon/names.js';
import { derive } from '../engine/rng.js';

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    const gaz = await loadGazetteer();
    const states = gaz?.states || {};
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu').sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('arten') ? 'arten' : langs[0]?.id;
    state.all ??= false;
    state.own ??= false;
    const lang = model.byId.get(state.lang);
    const countries = Object.keys(states).sort();
    const own = countries.filter((k) => (states[k].official || []).includes(state.lang));
    if (!state.country || !states[state.country]) state.country = own.length > 1 ? '' : own[0] ?? '';
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="nm-lang" list="nm-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="nm-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Towns of <input id="nm-country" list="nm-states" value="${esc(state.country)}" placeholder="${own.length ? 'every country it is official in' : 'a country'}" style="width:14em"></label>
        <datalist id="nm-states">${countries.map((s) => `<option value="${esc(s)}">`).join('')}</datalist>
        <label><input type="checkbox" id="nm-all"${state.all ? ' checked' : ''}> every name, not only those with a meaning</label>
        <label title="A name of the language's own for each town, made of its place-words, to take or leave when renaming"><input type="checkbox" id="nm-own"${state.own ? ' checked' : ''}> suggest a name of its own</label>
        <button class="btn" id="nm-copy">Copy the wiki lines</button>
      </div><div id="nm-out"><div class="hint">Working it out…</div></div>`;
    const again = () => render(el, ctx);
    el.querySelector('#nm-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; state.country = null; again(); } });
    el.querySelector('#nm-country').addEventListener('change', (e) => { const v = e.target.value.trim(); state.country = countries.find((s) => s.toLowerCase() === v.toLowerCase()) ?? ''; again(); });
    el.querySelector('#nm-all').addEventListener('change', (e) => { state.all = e.target.checked; again(); });
    el.querySelector('#nm-own').addEventListener('change', (e) => { state.own = e.target.checked; again(); });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#nm-out');
    try {
        const which = state.country ? [state.country] : own;
        if (!which.length) { out.innerHTML = `<div class="views-empty">${esc(lang.name)} is official in no country of the gazetteer: choose one whose towns to read.</div>`; return; }
        const project = projectFor(model, lang.id, presentYear);
        const st = project.stateOf(lang.id);
        const reader = readerFrom(readerJson(st));
        const rows = which.flatMap((k) => (states[k]?.cities || []).map((c) => {
            const r = readName(c.name, reader);
            const m = nameMeaning(r.parts, st);
            return { name: c.name, country: k, ipa: r.ipa, m, score: m?.score ?? 0 };
        })).sort((a, b) => b.score - a.score || a.name.localeCompare(b.name));
        const strength = (s) => (s >= 0.75 ? 'reads well' : s >= 0.5 ? 'might be' : 'no clear meaning');
        // a clipped word as much of it as the name keeps (alos- of alosane "bull")
        const piecesOf = (m) => m.pieces.filter((x) => x.entry).map((x) => ({ word: x.whole ? spellEntry(st, x.entry) : st.romanisation.spell(x.entry.form.slice(0, x.len)), full: spellEntry(st, x.entry), whole: x.whole, gloss: x.entry.gloss.replace(/\s*\(.*\)$/, '') }));
        // a line for the wiki, in its style (British spelling, no long dashes); <i> for italics, as the languages' apostrophes would read as wiki markup
        const wiki = (row) => {
            const ps = piecesOf(row.m);
            const parts = ps.map((p) => (p.whole ? `<i>${p.word}</i> "${p.gloss}"` : `<i>${p.word}-</i> (from <i>${p.full}</i>) "${p.gloss}"`));
            const list = parts.length > 1 ? `${parts.slice(0, -1).join(', ')} and ${parts[parts.length - 1]}` : parts[0];
            return `The name <i>${row.name}</i> is read in ${lang.name} as ${list}${ps.length > 1 ? `, "${meaningText(row.m, st)}"` : ''}.`;
        };
        const shown = rows.filter((r) => state.all || state.own || r.score >= 0.5);
        // a name of its own for a town: the same one each time for that town, language and roll
        const ownName = (town) => {
            const rng = derive(`${model.byId.get(lang.id)?.uid ?? lang.id}|${lang.reroll ?? 0}|${town}`, 'own-name');
            for (let k = 0; k < 6; k++) { const n = generateName(st, rng, { kind: 'settlement' }); if (n) return n; }
            return null;
        };
        const ownCell = (town) => {
            const n = ownName(town);
            return n ? `<td><b>${esc(n.spelling)}</b> ${sayButton(n.ipa)} <span class="hint">“${esc(n.gloss.replace(/\s*\([^)]*\)/g, ''))}”</span></td>` : '<td></td>';
        };
        const good = rows.filter((r) => r.score >= 0.75).length, maybe = rows.filter((r) => r.score >= 0.5 && r.score < 0.75).length;
        el.querySelector('#nm-copy').onclick = () => {
            const text = rows.filter((r) => r.score >= 0.5).map(wiki).join('\n');
            navigator.clipboard?.writeText(text).then(() => { el.querySelector('#nm-copy').textContent = 'Copied'; }).catch(() => {});
        };
        out.innerHTML = `<div class="hint">${rows.length} canon towns of ${esc(which.join(', '))} read in ${esc(lang.name)}: ${good} read well as its words, ${maybe} might, the rest have no clear meaning in it (old names, borrowed names, or ones to rename). Only the meanings place names are made of on Earth are tried (hill, ford, white, new, oak, holy...); a clipped word is marked with a hyphen, as compounds clip their first word.</div>
          <table class="views-table"><tr><th>Name</th><th>Read</th><th>Made of</th><th>Meaning</th><th></th><th>For the wiki</th>${state.own ? '<th>A name of its own</th>' : ''}</tr>
          ${shown.map((r) => `<tr><td><b>${esc(r.name)}</b>${which.length > 1 ? ` <span class="hint">${esc(r.country)}</span>` : ''}</td><td class="ipa">/${esc(r.ipa)}/ ${sayButton(r.ipa)}</td>
            <td>${r.m ? piecesOf(r.m).map((p) => `<b>${esc(p.word)}${p.whole ? '' : '-'}</b>${p.whole ? '' : ` <span class="hint">(${esc(p.full)})</span>`} ‘${esc(p.gloss)}’`).join(' + ') : ''}</td>
            <td>${r.m && r.score >= 0.5 ? `“${esc(meaningText(r.m, st))}”` : ''}</td><td class="hint">${strength(r.score)}</td>
            <td class="hint nm-wiki">${r.m && r.score >= 0.5 ? esc(wiki(r)) : ''}</td>${state.own ? ownCell(r.name) : ''}</tr>`).join('')}</table>`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
