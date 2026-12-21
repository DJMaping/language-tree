/**
 * Court and street (Views > One language; DJ, 21 Dec 2026, language ideas 1
 * and 4): how a language's ruler is spoken to and of
 * (js/engine/lexicon/court.js), beside the same language said fast in the
 * street (js/engine/lexicon/register.js colloquialForms). Worked out live from
 * the language's own words, old words and loans; nothing is stored.
 */

import { esc } from '../views.js';
import { projectFor, configFor, stateAtYear } from '../lang-project.js';
import { courtOf, courtSpeech, COURTS } from '../engine/lexicon/court.js';
import { bindCultureMap, cultureMap } from './culture-map.js';
import { colloquialForms } from '../engine/lexicon/register.js';
import { derive } from '../engine/rng.js';
import { sayButton } from '../speech.js';

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu').sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="ct-lang" list="ct-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="ct-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
      </div><div id="ct-out"><div class="hint">Working it out…</div></div>${cultureMap(ctx, 'How each court speaks', COURTS, (seed, id) => courtOf(seed, id).court)}`;
    bindCultureMap(el, ctx, langs, (id) => { state.lang = id; render(el, ctx); });
    el.querySelector('#ct-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; render(el, ctx); } });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#ct-out');
    try {
        const project = projectFor(model, lang.id, presentYear);
        const st = project.stateOf(lang.id) || stateAtYear(project, lang.id, presentYear);
        const year = model.diedOf?.(lang) ?? presentYear;
        const rootId = model.familyRootOf.get(lang.id);
        const seed = configFor(rootId, model)?.seed ?? rootId;
        const c = courtSpeech(st, seed, lang.id, year);
        const said = (w) => (w ? `<b>${esc(w.spelling)}</b> <span class="ipa hint">/${esc(w.ipa)}/</span> ${sayButton(w.ipa, 'Hear it', st)}` : '<span class="hint">no word</span>');
        const street = colloquialForms(st, derive(seed, lang.id, 'street'), { limit: 400 }).slice(0, 14);
        out.innerHTML = `<div class="hint">${esc(lang.name)}: <b>${esc(c.court.name)}</b>${c.own ? ' (a break from its family\u2019s way)' : ''}. Here ${esc(c.court.note)}. On Earth: ${esc(c.court.earth)}.</div>
          <div class="card"><h4 class="ty-head">Before the ruler</h4>
            <table class="views-table compact"><tr><th></th><th>In the street</th><th>At court</th><th>Word for word</th><th>On Earth</th></tr>
            ${c.address.map((a) => `<tr><td>${esc(a.label)}</td><td>${said(a.plain)}</td><td>${said(a.said)}</td><td>${esc(a.literal)}</td><td class="hint">${esc(a.earth)}</td></tr>`).join('') || '<tr><td class="hint" colspan="5">It lacks the words.</td></tr>'}</table></div>
          ${c.words.length ? `<div class="card"><h4 class="ty-head">Words for the ruler\u2019s doings</h4>
            <table class="views-table compact"><tr><th>Meaning</th><th>In the street</th><th>At court</th><th>Where the court got it</th></tr>
            ${c.words.map((w) => `<tr><td>${esc(w.meaning)}</td><td>${said(w.plain)}</td><td>${said(w.court)}</td><td class="hint">${esc(w.how)}${w.from ? ` (from ${esc(model.byId.get(w.from)?.name ?? w.from)})` : ''}${w.earth ? `. ${esc(w.earth)}` : ''}</td></tr>`).join('')}</table></div>` : ''}
          ${street.length ? `<div class="card"><h4 class="ty-head">The same language in a hurry</h4><div class="hint">What the young and the busy make of the commonest words, as English \u201cgonna\u201d and \u201cprob\u2019ly\u201d. Slang words are in Slang & oaths.</div>
            <table class="views-table compact"><tr><th>Meaning</th><th>Said with care</th><th>Said fast</th><th>What happened</th></tr>
            ${street.map((x) => `<tr><td>${esc(x.gloss)}</td><td class="ipa">/${esc(x.careful)}/ ${sayButton(x.careful, 'Hear it', st)}</td><td class="ipa">/${esc(x.casual)}/ ${sayButton(x.casual, 'Hear it', st)}</td><td class="hint">${esc(x.processes.map((p) => p.process).join(', '))}</td></tr>`).join('')}</table></div>` : ''}
          <details class="card"><summary><b>Kinds of court on Earth</b></summary>
            <table class="views-table compact"><tr><th>Kind</th><th>What it does</th><th>On Earth</th></tr>${COURTS.map((k) => `<tr><td>${esc(k.name)}</td><td>${esc(k.note)}</td><td class="hint">${esc(k.earth)}</td></tr>`).join('')}</table>
            <p class="hint">Every court word is the language\u2019s own: a loan with a finer meaning, a word the street has since replaced, or the word as it was said 300 years earlier. Which kind a language has is drawn from its family; one in four goes its own way.</p>
            <p class="hint">Poedjosoedarmo (1968), Javanese speech levels. Brown & Levinson (1987), Politeness. Head (1978), Respect degrees in pronominal reference.</p></details>`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
