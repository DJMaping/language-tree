/**
 * Lessons (Views > Texts & writing; DJ, 21 Dec 2026, language idea 21): learn
 * a language in eight short lessons made from it as it stands, each with its
 * rules, words, sentences and questions (js/engine/text/lessons.js). Answers
 * are kept for the visit only.
 */

import { esc } from '../views.js';
import { projectFor, configFor, stateAtYear } from '../lang-project.js';
import { translate } from '../engine/text/translate.js';
import { lessons } from '../engine/text/lessons.js';
import { sayButton } from '../speech.js';

const made = new Map();

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu').sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    state.lesson ??= 0;
    state.answers ??= {};
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="ls-lang" list="ls-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="ls-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
      </div><div id="ls-out"><div class="hint">Writing the lessons…</div></div>`;
    el.querySelector('#ls-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; state.lesson = 0; render(el, ctx); } });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#ls-out');
    try {
        const project = projectFor(model, lang.id, presentYear);
        const st = project.stateOf(lang.id) || stateAtYear(project, lang.id, presentYear);
        // the same lessons until the language itself changes (a reroll makes a new state)
        if (made.get(lang.id)?.st !== st) made.set(lang.id, { st, list: lessons(st, (en) => translate(st, en), lang.id) });
        const list = made.get(lang.id).list;
        const k = Math.min(state.lesson, list.length - 1), l = list[k];
        const key = (i) => `${lang.id}|${l.id}|${i}`;
        const right = (x) => x.quiz.filter((q, i) => state.answers[`${lang.id}|${x.id}|${i}`] === q.right).length;
        const gloss = (ws) => `<div class="pv-gloss">${ws.filter((w) => w.spelling || w.ipa).map((w) => `<span class="pv-w"><b>${esc(w.spelling || w.ipa)}</b><i>${esc(w.gloss ?? '')}</i></span>`).join('')}</div>`;
        const newSounds = l.sounds?.filter((x) => !x.known) ?? [], vowels = l.sounds?.filter((x) => x.vowel && x.known) ?? [], easy = l.sounds?.filter((x) => !x.vowel && x.known) ?? [];
        const soundRows = (xs) => xs.map((x) => `<tr><td class="ipa">/${esc(x.ipa)}/</td><td>${esc(x.note ?? 'listen')}</td><td><b>${esc(x.example.spelling)}</b> ${sayButton(x.example.ipa, 'Hear it', st)}</td><td class="hint">${esc(x.example.english)}</td></tr>`).join('');
        out.innerHTML = `
          <div class="views-controls">${list.map((x, i) => `<button style="white-space:nowrap" class="${i === k ? 'btn on' : 'btn'}" data-lesson="${i}">${i + 1}. ${esc(x.title)}${right(x) === x.quiz.length && x.quiz.length ? ' \u2713' : ''}</button>`).join(' ')}</div>
          <h3>${esc(lang.name)}, lesson ${k + 1}: ${esc(l.title)}</h3>
          ${l.rules.length ? `<ul>${l.rules.map((r) => `<li>${esc(r)}</li>`).join('')}</ul>` : ''}
          ${l.sounds ? `<div class="card">${newSounds.length ? `<h4 class="ty-head">Sounds English lacks</h4><table class="views-table compact">${soundRows(newSounds)}</table>` : ''}
            <h4 class="ty-head">Vowels you know</h4><table class="views-table compact">${soundRows(vowels)}</table>
            <p class="hint">Said much as in English: ${easy.map((x) => `/${esc(x.ipa)}/`).join(' ')}</p></div>` : ''}
          ${l.words.length ? `<div class="card"><h4 class="ty-head">Words</h4><table class="views-table compact">${l.words.map((w) => `<tr><td><b>${esc(w.spelling)}</b> ${sayButton(w.ipa, 'Hear it', st)}</td><td class="ipa hint">/${esc(w.ipa)}/</td><td>${esc(w.english)}</td></tr>`).join('')}</table></div>` : ''}
          ${l.said.length ? `<div class="card"><h4 class="ty-head">Sentences</h4>${l.said.map((x) => `<div style="margin:0 0 10px"><b>${esc(x.spelling)}</b> ${sayButton(x.ipa, 'Hear it', st)} <span>${esc(x.english)}</span>${gloss(x.words)}</div>`).join('')}</div>` : ''}
          ${l.quiz.length ? `<div class="card"><h4 class="ty-head">Try it</h4>${l.quiz.map((q, i) => {
            const got = state.answers[key(i)];
            return `<div style="margin:0 0 10px"><div>${esc(q.ask)} ${q.ipa ? sayButton(q.ipa, 'Hear it', st) : ''}</div>${q.answers.map((a, j) => {
                const mark = got == null ? '' : j === q.right ? ' \u2713' : j === got ? ' \u2717' : '';
                return `<button class="btn" data-q="${i}" data-a="${j}"${got != null ? ' disabled' : ''}>${esc(a)}${mark}</button>`;
            }).join(' ')}</div>`;
        }).join('')}
            ${l.quiz.every((q, i) => state.answers[key(i)] != null) ? `<div>${right(l)} of ${l.quiz.length} right. <button class="linklike" id="ls-again">Again</button>${k < list.length - 1 ? ` <button class="linklike" data-lesson="${k + 1}">Next: ${esc(list[k + 1].title)}</button>` : ''}</div>` : ''}</div>` : ''}`;
        // the page is redrawn in place, so the reader stays where they were
        const redraw = () => render(el, ctx);
        out.querySelectorAll('[data-lesson]').forEach((b) => b.addEventListener('click', () => { state.lesson = +b.dataset.lesson; redraw(); }));
        out.querySelectorAll('[data-q]').forEach((b) => b.addEventListener('click', () => { state.answers[key(+b.dataset.q)] = +b.dataset.a; redraw(); }));
        out.querySelector('#ls-again')?.addEventListener('click', () => { l.quiz.forEach((q, i) => delete state.answers[key(i)]); redraw(); });
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
