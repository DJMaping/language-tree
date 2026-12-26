/**
 * Proverbs (DJ, 20 Dec 2026): a few sayings of a language, built on the
 * frames proverbs share across Earth's languages and filled with the
 * language's own world: the land it lives in, the animals and crops its
 * people keep, its faith (js/engine/text/proverbs.js). Each is said by the
 * translator in the language's words and order, with the word-for-word
 * gloss, what it means, its Earth kin, the script and ▶. Worked out live,
 * so a reroll changes it; nothing is stored.
 */

import { esc } from '../views.js';
import { projectFor, configFor, stateAtYear } from '../lang-project.js';
import { translate } from '../engine/text/translate.js';
import { proverbs, TYPES, SOURCES } from '../engine/text/proverbs.js';
import { landSayings, SOURCES as LAND_SOURCES } from '../engine/text/land-sayings.js';
import { loadScripts, scriptOf, writePassage, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { wordSvg } from '../engine/script/write.js';
import { faithOf } from './slang.js';
import { sayButton } from '../speech.js';

let SCRIPTS = null;
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });
let FAITHS, HOMES;
async function faiths() {
    if (FAITHS === undefined) {
        try { FAITHS = (await (await fetch('data/history/script-history.json', { cache: 'no-store' })).json()).faiths || null; } catch { FAITHS = null; }
    }
    return FAITHS;
}
async function lands() {
    if (HOMES === undefined) {
        try { HOMES = (await (await fetch('data/canon/environment.json', { cache: 'no-store' })).json()).languages || {}; } catch { HOMES = {}; }
    }
    return HOMES;
}
/** Where a language lives (data/canon/environment.json): its own land, else its nearest ancestor's. */
export function landsOf(model, L, langId) {
    for (let n = model.byId.get(langId); n; n = n.parentId ? model.byId.get(n.parentId) : null) if (L?.[n.id]) return L[n.id];
    return null;
}

const LANDS = { cold: 'a cold land', polar: 'the far north', dry: 'a dry land', tropical: 'a hot, wet land', coast: 'the coast' };

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!SCRIPTS) { el.innerHTML = '<div class="hint">Loading the scripts…</div>'; SCRIPTS = await loadScripts(); }
    const F = await faiths();
    const L = await lands();
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu').sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="pv-lang" list="pv-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="pv-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
      </div><div id="pv-out"><div class="hint">Working it out…</div></div>`;
    el.querySelector('#pv-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; render(el, ctx); } });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#pv-out');
    try {
        const project = projectFor(model, lang.id, presentYear);
        const st = project.stateOf(lang.id) || stateAtYear(project, lang.id, presentYear);
        const year = model.diedOf?.(lang) ?? presentYear;
        const rootId = model.familyRootOf.get(lang.id);
        const seed = configFor(rootId, model)?.seed ?? rootId;
        const faith = faithOf(model, F, lang.id, year);
        const res = proverbs(st, (en) => translate(st, en), `${seed}|${lang.id}`, { faith, lands: landsOf(model, L, lang.id) });
        const sc = SCRIPTS ? scriptOf(SCRIPTS, lang.id, year, (x) => model.byId.get(x)?.parentId, st) : null;
        const script = (sentences) => {
            if (!sc) return '';
            try { const ws = writePassage(sc.stage, st, sentences.flatMap((x) => x.words).filter((w) => w.form?.length)); return ws.length ? wordSvg(sc.stage, ws, 22) : ''; } catch { return ''; }
        };
        const c = res.culture;
        const world = [
            c.env.length ? `lives in ${c.env.map((f) => LANDS[f]).join(' and ')}` : null,
            c.animals.length ? `keeps ${c.animals.slice(0, 4).join(', ')}${c.animals.length > 4 ? ' and more' : ''}` : null,
            c.crops.length ? `grows ${c.crops.slice(0, 4).join(', ')}${c.crops.length > 4 ? ' and more' : ''}` : null,
            c.faith ? `holds the ${c.faith} faith` : null,
        ].filter(Boolean);
        // interlinear: each word over its gloss
        const interlinear = (sentences) => sentences.map((s) => `<div class="pv-gloss">${s.words.filter((w) => w.spelling || w.ipa).map((w) => `<span class="pv-w"><b>${esc(w.spelling || w.ipa)}</b><i>${esc(w.gloss ?? '')}</i></span>`).join('')}</div>`).join('');
        const phrases = landSayings((en) => translate(st, en), `${seed}|${lang.id}`, landsOf(model, L, lang.id));
        const landRows = phrases.map((p) => `<tr><td><b>${esc(p.spelling)}</b> ${sayButton(p.ipa, 'Hear it', st)}<div class="ipa hint">/${esc(p.ipa)}/</div></td><td>${esc(p.meaning)}</td><td><i>${esc(p.english)}</i></td><td class="hint">${p.land ? `${esc(LANDS[p.land])}. ` : ''}${esc(p.earth)}</td></tr>`).join('');
        const cards = res.proverbs.map((p) => `<div class="card pv-card">
            <div class="pv-say"><b class="pv-text">${esc(p.spelling)}</b> ${sayButton(p.ipa, 'Hear it', st)}</div>
            ${sc ? `<div class="pb-script">${script(p.sentences)}</div>` : ''}
            <div class="ipa hint">/${esc(p.ipa)}/</div>
            ${interlinear(p.sentences)}
            <div>Literally: <i>"${esc(p.english)}"</i></div>
            <div>Meaning: <b>${esc(p.meaning)}</b></div>
            <div class="hint">${esc(TYPES[p.type].name)}${p.why ? `; chosen for ${esc(p.why)}` : ''}. On Earth: ${esc(p.earth.join('; '))}.</div>
          </div>`).join('');
        out.innerHTML = `<div class="hint">${esc(lang.name)}${world.length ? `, whose people ${esc(world.join(', '))}` : ''}${sc ? `, written in the ${esc(sc.stage.name)}` : ', not written'}. ${res.proverbs.length} sayings, each built on a frame proverbs share across Earth's languages and filled with the people's own things; the words, endings and order are the language's own.</div>
          ${cards || '<div class="views-empty">The language lacks the words for these sayings.</div>'}
          ${phrases.length ? `<div class="card"><h4 class="ty-head">Set phrases of the land</h4><div class="hint">Everyday phrases that say one thing by another, with the scenery the people live in. Unrelated languages share the thought and change the view.</div>
            <table class="views-table compact"><tr><th>Said</th><th>Meaning</th><th>Word for word</th><th>The land, and its Earth kin</th></tr>${landRows}</table></div>` : ''}
          <details class="card"><summary><b>How proverbs are built on Earth, and how these are made</b></summary>
            <p class="hint">A proverb has a topic and a comment, said as one thing being another or set against another (Dundes). The same few frames recur in unrelated languages, each culture filling them with its own animals, crops and weather (Kuusi's type system): the English bird in the hand is a Spanish bird and a hundred flying, an Italian egg today and a hen tomorrow.</p>
            <table class="views-table compact"><tr><th>Frame</th><th>What it is</th></tr>${Object.values(TYPES).map((t) => `<tr><td>${esc(t.name)}</td><td class="hint">${esc(t.note)}</td></tr>`).join('')}</table>
            <p class="hint">A slot is filled only with a meaning the language has a word for, and the people's world weighs in: a herding people's saying is of its goats, a coastal people's of the sea, a farming people's of its harvest; a frame tied to a land (the calm sea, the dry well, the winter) is offered only to a people that lives in one.</p>
            <ul class="hint">${[...SOURCES, ...LAND_SOURCES].map((s) => `<li>${esc(s)}</li>`).join('')}</ul></details>`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
