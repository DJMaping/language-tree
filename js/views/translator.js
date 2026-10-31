/**
 * Translator (DJ, 17 Oct 2026: "would it be possible to add a translator? I
 * can add a sentence and get the translated results"). English in, any
 * language of the chart out, as it stands in 1765 or in any earlier year,
 * with the gloss that shows how each word was built, and side by side with
 * its sisters to watch one sentence come apart across a family.
 *
 * The work is js/engine/text/translate.js; this is the window onto it. A
 * word in ⟨angle brackets⟩ is one the language has no word for.
 */

import { esc } from '../views.js';
import { projectFor, configFor, stateAtYear } from '../lang-project.js';
import { translate, analyseEnglish, grammarNotes } from '../engine/text/translate.js';
import { readBack } from '../engine/text/readback.js';
import { readerJson, readerFrom, readName } from '../engine/text/places.js';
import { NEGATION, QUESTION } from '../engine/syntax/parameters.js';
import { loadScripts, scriptOf, writePassage, wordSvg, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { shownGloss } from '../engine/lexicon/relabel.js';
import { sayButton } from '../speech.js';

let scripts = null;   // data/scripts.json, once loaded
const READERS = new WeakMap();   // each language's reading of names, made once
window.addEventListener(SCRIPTS_CHANGED, () => { scripts = null; });

const SAMPLE = 'The old man came to the river at night. He saw a white bird on a stone. The bird said: I know your name. Do you know my name? We will not go to your house tomorrow.';

export function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model)).sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= (model.byId.get('emaran') ? 'emaran' : langs.find((l) => l.died == null && !l.diverged)?.id);
    state.text ??= SAMPLE;
    state.year ??= '';
    state.sisters ??= false;
    state.polite ??= false;
    state.we ??= 'auto';
    state.addressee ??= 'auto';
    state.evidence ??= 'auto';
    // the other way round (text/readback.js): text in the language, read word by word
    state.dir ??= 'to';
    state.back ??= '';
    const back = state.dir === 'from';

    el.innerHTML = `
      <div class="views-controls">
        <label title="Translate English into the language, or read text in the language back into English">Way <select id="t-dir">
          <option value="to"${back ? '' : ' selected'}>English into the language</option>
          <option value="from"${back ? ' selected' : ''}>the language read back</option></select></label>
        <label>Language <input id="t-lang" list="t-langs" value="${esc(model.byId.get(state.lang)?.name ?? '')}"></label>
        <datalist id="t-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label title="Leave empty for the language as it last stood (1765 for a living one)">Year <input id="t-year" type="number" style="width:6em" value="${esc(state.year)}" placeholder="${presentYear}"></label>
        <span style="display:${back ? 'none' : 'contents'}">
        <label><input type="checkbox" id="t-sis" ${state.sisters ? 'checked' : ''}> beside its sisters</label>
        <label title="Use the polite &quot;you&quot; where the language has one (French vous, German Sie)"><input type="checkbox" id="t-pol" ${state.polite ? 'checked' : ''}> polite</label>
        <label title="Where a language has two words for &quot;we&quot;, which one: with the listener (&quot;you and I&quot;) or without">"we" <select id="t-we">
          <option value="auto"${state.we === 'auto' ? ' selected' : ''}>by the sentence</option>
          <option value="inclusive"${state.we === 'inclusive' ? ' selected' : ''}>you and I</option>
          <option value="exclusive"${state.we === 'exclusive' ? ' selected' : ''}>not you</option></select></label>
        <label title="Who a command is said to, where the language tells one from several (Latin canta / cantate)">"you" <select id="t-you">
          <option value="auto"${state.addressee === 'auto' ? ' selected' : ''}>by the sentence</option>
          <option value="one"${state.addressee === 'one' ? ' selected' : ''}>one person</option>
          <option value="several"${state.addressee === 'several' ? ' selected' : ''}>several</option></select></label>
        <label title="Where a language marks how the speaker knows (Quechua -mi, -si), which: English does not say">known by <select id="t-evid">
          <option value="auto"${state.evidence === 'auto' ? ' selected' : ''}>by the sentence</option>
          <option value="seen"${state.evidence === 'seen' ? ' selected' : ''}>seeing it</option>
          <option value="reported"${state.evidence === 'reported' ? ' selected' : ''}>being told</option>
          <option value="inferred"${state.evidence === 'inferred' ? ' selected' : ''}>working it out</option></select></label>
        </span>
        <button class="btn" id="t-go">${back ? 'Read' : 'Translate'}</button>
        <span class="hint"${back ? ' hidden' : ''}>Ctrl+Enter translates. A word in ⟨angle brackets⟩ is one the language has no word for. Small English only: plain sentences, questions, commands ("Don't go!", "Come, all of you!"), "let's", "let him...", "may you...", "would", "they say...", "apparently...", "not", the tenses, "the man who...", "he said that...", "was built by...", months, dates and numbers.</span>
      </div>
      ${back ? '<div class="hint">Text in the language, as its spelling writes it. Each word is read as the word it is and the form it stands in, with the other words it could be on hover; then the sentence word by word in English, in the language\'s own order. A word it cannot read stays as written, one with a capital as a name.</div>' : ''}
      <textarea id="t-text" rows="3" style="width:100%;box-sizing:border-box;font:inherit;padding:6px" placeholder="${back ? 'Text in the language' : 'English'}">${esc(back ? state.back : state.text)}</textarea>
      <div id="t-out" style="margin-top:10px"></div>`;

    const lookup = (name) => langs.find((l) => l.name.toLowerCase() === String(name).trim().toLowerCase());
    el.querySelector('#t-lang').addEventListener('change', (e) => { const l = lookup(e.target.value); if (l) { state.lang = l.id; go(); } });
    el.querySelector('#t-year').addEventListener('change', (e) => { state.year = e.target.value; go(); });
    el.querySelector('#t-sis').addEventListener('change', (e) => { state.sisters = e.target.checked; go(); });
    el.querySelector('#t-pol').addEventListener('change', (e) => { state.polite = e.target.checked; go(); });
    el.querySelector('#t-we').addEventListener('change', (e) => { state.we = e.target.value; go(); });
    el.querySelector('#t-you').addEventListener('change', (e) => { state.addressee = e.target.value; go(); });
    el.querySelector('#t-evid').addEventListener('change', (e) => { state.evidence = e.target.value; go(); });
    el.querySelector('#t-go').addEventListener('click', () => go());
    const ta = el.querySelector('#t-text');
    ta.addEventListener('input', () => { if (state.dir === 'from') state.back = ta.value; else state.text = ta.value; });
    el.querySelector('#t-dir').addEventListener('change', (e) => { state.dir = e.target.value; render(el, ctx); });
    ta.addEventListener('keydown', (e) => { if (e.key === 'Enter' && (e.ctrlKey || e.metaKey)) { e.preventDefault(); go(); } });

    /** The living languages nearest the chosen one in the tree, for comparison. */
    const sistersOf = (id) => {
        const root = model.familyRootOf.get(id);
        const chain = (x) => { const out = []; let c = model.byId.get(x); while (c) { out.push(c.id); c = c.parentId ? model.byId.get(c.parentId) : null; } return out; };
        const mine = chain(id);
        const kids = new Set(model.languages.map((l) => l.parentId));
        return model.languages
            .filter((l) => l.id !== id && model.familyRootOf.get(l.id) === root && l.died == null && !l.diverged && !kids.has(l.id) && !l.generated)
            .map((l) => ({ l, d: chain(l.id).findIndex((a) => mine.includes(a)) }))
            .sort((a, b) => a.d - b.d || a.l.name.localeCompare(b.l.name))
            .slice(0, 5).map((x) => x.l.id);
    };

    /** The passage in the language's own script that year, or its nearest ancestor's (use.js). */
    const written = (id, year, st, sentence) => {
        if (!scripts) return '';
        const sc = scriptOf(scripts, id, year ?? presentYear, (x) => model.byId.get(x)?.parentId);
        if (!sc) return '';
        // a name is written by its sounds, read the language's way (Place names); a word it has none for is left out
        if (!READERS.has(st)) READERS.set(st, readerFrom(readerJson(st)));
        const reader = READERS.get(st);
        const words = writePassage(sc.stage, st, sentence.words.flatMap((w) => (w.proper ? readName(w.spelling, reader).parts.filter((p) => p.form.length).map((p) => ({ ...w, form: p.form }))
            : w.form?.length ? [w] : [])));
        if (!words.length) return '';
        const vertical = sc.stage.direction === 'ttb';
        const who = model.byId.get(sc.via)?.name ?? sc.via;
        const how = sc.reason === 'own' || !sc.reason ? '' : sc.reason === 'family' ? ` (the script of ${esc(who)})` : sc.reason === 'religion' ? ` (with ${esc(who)})`
            : sc.reason === 'rule' ? ` (under ${esc(who)})` : sc.reason === 'colony' ? ` (as its colonisers, ${esc(who)})` : sc.reason === 'state' ? ` (beside ${esc(who)})` : ` (from ${esc(who)})`;
        return `<div class="tr-script" style="margin:4px 0;color:var(--text);${vertical ? 'max-height:420px;overflow:auto' : 'overflow-x:auto'}">${wordSvg(sc.stage, words, vertical ? 26 : 30)}</div>
          <div class="hint">in the ${esc(sc.stage.name)}${sc.since != null ? ` since ${sc.since < 0 ? `${-sc.since} BFA` : `${sc.since} AFA`}` : ''}${how}</div>`;
    };

    const card = (id, year, out) => {
        const node = model.byId.get(id);
        const st = out.state;
        const s = st.syntax || {};
        const notes = [...grammarNotes(st),
            NEGATION[s.negation] ? `"not" by ${NEGATION[s.negation].label}` : null,
            QUESTION[s.polar] ? `yes-no questions by ${QUESTION[s.polar].label}` : null].filter(Boolean);
        return `<div style="border:1px solid var(--border-soft);border-radius:6px;padding:8px 10px;margin-bottom:10px">
          <div><b>${esc(node?.name ?? id)}</b> <span class="hint">${year != null ? `as of ${year}` : node?.died != null ? `as last spoken (${node.died})` : 'in 1765'}</span></div>
          ${out.t.sentences.map((x) => `<div style="margin:6px 0">
            <div style="font-size:16px">${esc(x.spelling)}</div>
            ${written(id, year, st, x)}
            <div class="ipa">/${esc(x.ipa)}/ ${sayButton(x.ipa, 'Hear the sentence')}</div>
            <div class="hint" style="font-family:var(--mono, monospace)">${esc(shownGloss(x.gloss))}</div>
          </div>`).join('')}
          ${out.t.missing.length ? `<div class="hint">No word for: ${out.t.missing.map(esc).join(', ')}</div>` : ''}
          <div class="hint">${esc(notes.join(' · '))}</div>
          <button class="btn tr-back" data-id="${esc(id)}" data-text="${esc(out.t.sentences.map((x) => x.spelling).join(' '))}" title="Read this translation back into English, word by word">Read it back</button>
          <button class="btn tr-wiki" data-text="${esc(out.t.sentences.map((x) => `In ${node?.name ?? id}: <i>${x.spelling}</i> (/${x.ipa.replace(/ \| /g, ' ')}/), "${x.english}"`).join('\n'))}" title="Copy each sentence as a line of wikitext: the language in italics (as &lt;i&gt;, since its apostrophes would read as wiki italics), its IPA, and the English">Copy for the wiki</button>
        </div>`;
    };

    /** Text in the language read back: each word over what it is, and the sentence word by word in English. */
    const readCard = (id, year, st, r) => {
        const node = model.byId.get(id);
        const unread = r.sentences.flatMap((x) => x.words.filter((w) => !w.readings.length && !w.name).map((w) => w.word));
        return `<div style="border:1px solid var(--border-soft);border-radius:6px;padding:8px 10px;margin-bottom:10px">
          <div><b>${esc(node?.name ?? id)}</b> <span class="hint">read back${year != null ? `, as of ${year}` : ''}</span></div>
          ${r.sentences.map((x) => `<div style="margin:8px 0">
            <div class="rb-line">${x.words.map((w) => {
                const top = w.readings[0];
                const others = w.readings.slice(1, 8).map((o) => o.gloss);
                return `<span class="rb-word${top ? '' : ' rb-unread'}"${others.length ? ` title="${esc(`could also be: ${others.join(', ')}`)}"` : ''}><span class="rb-form">${esc(w.word)}</span><span class="rb-gloss">${esc(top ? shownGloss(top.gloss) : w.name ? 'a name' : '?')}${others.length ? ' …' : ''}</span></span>`;
            }).join('')}</div>
            <div>“${esc(x.english)}”</div>
          </div>`).join('')}
          ${unread.length ? `<div class="hint">Not words of ${esc(node?.name ?? id)} as it stands: ${unread.map(esc).join(', ')} (a word the translator made on the spot, from another year, or misspelt)</div>` : ''}
        </div>`;
    };

    if (!scripts) loadScripts().then((d) => { if (d) { scripts = d; if (el.isConnected) go(); } });
    const go = () => {
        const out = el.querySelector('#t-out');
        out.innerHTML = `<div class="hint">${state.dir === 'from' ? 'Reading…' : 'Translating…'}</div>`;
        setTimeout(() => {
            if (state.dir === 'from') {
                try {
                    const year = state.year === '' ? null : Number(state.year);
                    const project = projectFor(model, state.lang, presentYear);
                    const st = project && (year != null ? stateAtYear(project, state.lang, year) : project.stateOf(state.lang));
                    out.innerHTML = !st ? '<div class="views-empty">No language to read.</div>'
                        : !state.back.trim() ? '<div class="views-empty">Type or paste text in the language, or translate English and press "Read it back".</div>'
                            : readCard(state.lang, year, st, readBack(st, state.back));
                } catch (err) {
                    out.innerHTML = `<div class="views-empty">Could not read it: ${esc(err.message)}</div>`;
                }
                return;
            }
            try {
                const analysis = analyseEnglish(state.text);
                const year = state.year === '' ? null : Number(state.year);
                const ids = [state.lang, ...(state.sisters ? sistersOf(state.lang) : [])];
                const html = [];
                for (const id of ids) {
                    const project = projectFor(model, id, presentYear);
                    if (!project) continue;
                    const st = year != null ? stateAtYear(project, id, year) : project.stateOf(id);
                    if (!st) continue;
                    html.push(card(id, year, { state: st, t: translate(st, analysis, { polite: state.polite, we: state.we, addressee: state.addressee, evidence: state.evidence }) }));
                }
                const english = analysis.missing.length
                    ? `<div class="hint">English words the translator does not know: ${analysis.missing.map(esc).join(', ')}</div>` : '';
                out.innerHTML = english + (html.join('') || '<div class="views-empty">No language to translate into.</div>');
                for (const b of out.querySelectorAll('.tr-back')) b.addEventListener('click', () => { state.dir = 'from'; state.lang = b.dataset.id; state.back = b.dataset.text; render(el, ctx); });
                for (const b of out.querySelectorAll('.tr-wiki')) b.addEventListener('click', () => { navigator.clipboard?.writeText(b.dataset.text).then(() => { b.textContent = 'Copied'; }).catch(() => {}); });
            } catch (err) {
                out.innerHTML = `<div class="views-empty">Could not translate: ${esc(err.message)}</div>`;
            }
        }, 30);
    };
    go();
}
