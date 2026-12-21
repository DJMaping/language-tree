/**
 * Slang & oaths (DJ, 19 Dec 2026): what a language swears and talks slang
 * with, all in its own words (js/engine/lexicon/slang.js). Its swearing
 * culture is drawn at Earth's rates (not every culture swears by the
 * sacred), then its exclamations, curses, insults, compound epithets and
 * minced oaths in its two leading domains, and slang by clipping, metaphor,
 * reversal, kin terms, borrowing and the intensifier. Each line carries the
 * English it was made from, its word-for-word gloss, and how it was formed.
 * Worked out live, so a reroll changes it; nothing is stored.
 */

import { esc } from '../views.js';
import { projectFor, configFor, stateAtYear } from '../lang-project.js';
import { translate } from '../engine/text/translate.js';
import { swearingCulture, taboosAvoided, swearing, slang, ARCHETYPES, DOMAINS, USES, SOURCES } from '../engine/lexicon/slang.js';
import { sayButton } from '../speech.js';
import { countryMap, legend } from './geo.js';
import { mainLanguages } from './main-lang.js';

let FAITHS;
async function faiths() {
    if (FAITHS === undefined) {
        try { FAITHS = (await (await fetch('data/history/script-history.json', { cache: 'no-store' })).json()).faiths || null; } catch { FAITHS = null; }
    }
    return FAITHS;
}
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);

/** The faith of a language: its own, else its nearest ancestor's, if taken up by the year. */
export function faithOf(model, F, langId, year) {
    for (let n = model.byId.get(langId); n; n = n.parentId ? model.byId.get(n.parentId) : null) {
        const f = F?.[n.id];
        if (f && f.year <= year) return { name: f.faith, year: f.year };
    }
    return null;
}

const CULTURE_HUES = [265, 28, 345, 95, 190, 50, 220, 0];

/**
 * Where insults aim, country by country (DJ, 21 Dec 2026, language idea 15:
 * insults and honour): at a man's family and line where honour is the
 * family's, as round the Mediterranean, elsewhere at his body, his gods, his
 * health or his wits. Drawn from each main language's swearing culture without
 * deriving the language, so the words a language avoids, which can turn its
 * second domain, are left out.
 */
function insultMap(ctx, F) {
    const { model, shapes, presentYear } = ctx;
    const mainOf = mainLanguages(ctx, (id) => !!configFor(model.familyRootOf.get(id), model));
    const of = new Map();
    for (const [c, m] of mainOf) {
        const root = model.familyRootOf.get(m.id);
        of.set(c, swearingCulture(configFor(root, model)?.seed ?? root, m.id, { faith: faithOf(model, F, m.id, presentYear) }).archetype);
    }
    const colour = (a) => `hsl(${CULTURE_HUES[ARCHETYPES.indexOf(a) % CULTURE_HUES.length]} 50% 52%)`;
    const seen = ARCHETYPES.filter((a) => [...of.values()].includes(a));
    return `<div class="card"><h4 class="ty-head">Where insults aim <span class="hint">each country by its main language in ${presentYear}; click one to read it</span></h4>
      ${countryMap(shapes, { fill: (c) => (of.get(c) ? colour(of.get(c)) : 'var(--bg-sunken)'), title: (c) => `${c}: ${of.get(c)?.name ?? 'no data'}${mainOf.get(c) ? ` (${model.byId.get(mainOf.get(c).id)?.name})` : ''}`, cls: 'sl-map' })}
      ${legend(seen.map((a) => ({ label: a.name, color: colour(a), count: [...of.values()].filter((x) => x === a).length })))}</div>`;
}

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    const F = await faiths();
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu').sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="sl-lang" list="sl-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="sl-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
      </div><div id="sl-out"><div class="hint">Working it out…</div></div>${insultMap(ctx, F)}`;
    el.querySelectorAll('.sl-map [data-country]').forEach((p) => p.addEventListener('click', () => { const m = mainLanguages(ctx, (id) => langs.some((l) => l.id === id)).get(p.dataset.country); if (m) { state.lang = m.id; render(el, ctx); } }));
    el.querySelector('#sl-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; render(el, ctx); } });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#sl-out');
    try {
        const project = projectFor(model, lang.id, presentYear);
        const st = project.stateOf(lang.id) || stateAtYear(project, lang.id, presentYear);
        const rootId = model.familyRootOf.get(lang.id);
        const seed = configFor(rootId, model)?.seed ?? rootId;
        const faith = faithOf(model, F, lang.id, presentYear);
        const tabooed = taboosAvoided(st);
        const culture = swearingCulture(seed, lang.id, { faith, tabooed });
        const sw = swearing(st, culture, (en) => translate(st, en), `${seed}|${lang.id}`);
        const words = slang(st, `${seed}|${lang.id}`);
        const line = (x) => `<tr><td><b>${esc(x.spelling)}</b></td><td class="ipa">/${esc(x.ipa)}/ ${sayButton(x.ipa, 'Hear it', st)}</td><td class="hint">${esc(x.english)}</td><td class="hint"><i>${esc(x.gloss)}</i></td></tr>`;
        const block = (title, rows) => rows.length ? `<h5 class="ty-head">${title}</h5><table class="views-table compact">${rows.map(line).join('')}</table>` : '';
        const dom = sw.domains.map((d) => `<div class="card"><h4 class="ty-head">${d.rank ? 'Second' : 'Leading'} domain: ${esc(d.name)}</h4>
          <div class="hint">On Earth: ${esc(d.earth)}.</div>
          ${block('Exclamations (cathartic)', d.exclamations)}${block('Oaths and curses (emphatic, abusive)', d.curses)}${block('Insults (abusive)', d.insults)}
          ${d.words.length ? `<h5 class="ty-head">Epithets (new compounds of its own words)</h5><table class="views-table compact">${d.words.map((w) => `<tr><td><b>${esc(w.spelling)}</b></td><td class="ipa">/${esc(w.ipa)}/ ${sayButton(w.ipa, 'Hear it', st)}</td><td class="hint">literally "${esc(w.literal)}"</td><td class="hint">${esc(w.how)}</td></tr>`).join('')}</table>` : ''}
          ${d.minced.length ? `<h5 class="ty-head">Minced oaths (the strong word softened)</h5><table class="views-table compact">${d.minced.map((m) => `<tr><td><s>${esc(m.original.spelling)}</s> &rarr; <b>${esc(m.spelling)}</b></td><td class="ipa">/${esc(m.original.ipa)}/ &rarr; /${esc(m.ipa)}/ ${sayButton(m.ipa, 'Hear it', st)}</td><td class="hint">"${esc(m.gloss)}": ${esc(m.method)}</td><td class="hint">${esc(m.note)}</td></tr>`).join('')}</table>` : ''}
          ${!d.exclamations.length && !d.curses.length && !d.insults.length ? '<div class="hint">The language lacks a word these lines need.</div>' : ''}</div>`).join('');
        out.innerHTML = `<div class="hint">${esc(lang.name)}${faith ? `, whose people hold the ${esc(faith.name)} faith since ${yr(faith.year)}` : ', with no faith yet reached'}: <b>${esc(culture.archetype.name)}</b>, leading with <b>${esc(DOMAINS[culture.domains[0]].name.toLowerCase())}</b> and then <b>${esc(DOMAINS[culture.domains[1]].name.toLowerCase())}</b>${culture.own ? ' (a break from its family\u2019s way)' : ''}. ${esc(culture.why)}.</div>
          ${dom}
          <div class="card"><h4 class="ty-head">Slang</h4>
          ${words.length ? `<table class="views-table compact"><tr><th>Word</th><th></th><th>Means</th><th>Formed by</th><th>Earth parallel</th></tr>${words.map((w) => `<tr><td><b>${esc(w.spelling)}</b></td><td class="ipa">/${esc(w.ipa)}/ ${sayButton(w.ipa, 'Hear it', st)}</td><td>${esc(w.sense)}</td><td class="hint">${esc(w.how)} (from "${esc(w.literal)}")</td><td class="hint">${esc(w.example)}</td></tr>`).join('')}</table>` : '<div class="hint">No slang words could be made.</div>'}</div>
          <details class="card"><summary><b>How swearing works on Earth, and how each language is placed</b></summary>
            <p class="hint">Pinker names five uses; this view makes the last four of the list below, never the first.</p>
            <ul>${USES.map(([k, v]) => `<li><b>${k}</b>: ${esc(v)}</li>`).join('')}</ul>
            <p class="hint">Languages lead with different domains, and not every culture swears by the sacred. Each family draws a swearing culture at these rough Earth shares (estimates, not a count); a language goes its own way one time in four, likelier to swear by its faith if it has one.</p>
            <table class="views-table compact"><tr><th>Culture</th><th>Share</th><th>Leads with</th><th>On Earth</th></tr>${ARCHETYPES.map((a) => `<tr><td>${esc(a.name)}</td><td>${Math.round(a.share * 100)}%</td><td>${esc(a.domains.map((d) => DOMAINS[d].name).join('; '))}</td><td class="hint">${esc(a.earth)}</td></tr>`).join('')}</table>
            <p class="hint">Minced oaths soften a strong word by a changed vowel, a clip, or a harmless word that begins alike. Slang forms by clipping, metaphor, reversal, kin terms, borrowing and the intensifier. Every example is made from the language\u2019s own words; none is an English word turned into theirs, and none is aimed at a real group.</p>
            <ul class="hint">${SOURCES.map((s) => `<li>${esc(s)}</li>`).join('')}</ul></details>`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
