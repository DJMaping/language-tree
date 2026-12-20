/**
 * Old poems (DJ, 20 Dec 2026): a short verse in an old language (a
 * proto-language, or a stage spoken before 1000 AFA), made with the device
 * its own sounds give it as Earth's do: tone-patterned lines where pitch
 * tells words apart, heavy and light syllables where length does,
 * alliteration where the stress is on the first syllable, counted syllables
 * where stress is fixed, beats where it moves, rhyme only where endings vary,
 * or parallel couplets (js/engine/text/poetry.js). Each line with its
 * scansion, its gloss, its English, the script of its day and ▶. Worked out
 * live, so a reroll changes it; nothing is stored.
 */

import { esc } from '../views.js';
import { projectFor, configFor } from '../lang-project.js';
import { translate } from '../engine/text/translate.js';
import { poem, DEVICES, SOURCES } from '../engine/text/poetry.js';
import { loadScripts, scriptOf, writePassage, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { wordSvg } from '../engine/script/write.js';
import { sayButton } from '../speech.js';

let SCRIPTS = null;
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);

/** The old languages: the protos, and the stages and branches spoken before 1000 AFA that have since ended or split. */
export function oldLanguages(model) {
    return model.languages.filter((l) => !l.generated && configFor(model.familyRootOf.get(l.id), model) && model.familyRootOf.get(l.id) !== 'lastnu'
        && ((l.reconstructed && /^proto-/.test(l.id)) || (l.born < 1000 && (l.died != null || l.diverged))))
        .sort((a, b) => a.name.localeCompare(b.name));
}

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!SCRIPTS) { el.innerHTML = '<div class="hint">Loading the scripts…</div>'; SCRIPTS = await loadScripts(); }
    const langs = oldLanguages(model);
    state.lang ??= model.byId.get('proto-arten') ? 'proto-arten' : langs[0]?.id;
    if (!langs.some((l) => l.id === state.lang)) state.lang = langs[0]?.id;
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Old language <input id="po-lang" list="po-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="po-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Form <select id="po-dev"><option value="">its own</option></select></label>
      </div><div id="po-out"><div class="hint">Composing…</div></div>`;
    el.querySelector('#po-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; state.device = null; render(el, ctx); } });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#po-out');
    try {
        const project = projectFor(model, lang.id, presentYear);
        const st = project.stateOf(lang.id);
        if (!st) { out.innerHTML = '<div class="views-empty">This language is not derived.</div>'; return; }
        const end = model.diedOf?.(lang) ?? lang.died ?? lang.born;
        const rootId = model.familyRootOf.get(lang.id);
        const seed = configFor(rootId, model)?.seed ?? rootId;
        const p = poem(st, (en) => translate(st, en), `${seed}|${lang.id}`, state.device || null);
        const sel = el.querySelector('#po-dev');
        sel.innerHTML = `<option value="">its own (${esc(DEVICES[p.chosen].name.toLowerCase())})</option>${p.eligible.filter((d) => d !== p.chosen).map((d) => `<option value="${d}"${d === state.device ? ' selected' : ''}>${esc(DEVICES[d].name)}</option>`).join('')}`;
        sel.addEventListener('change', (e) => { state.device = e.target.value || null; render(el, ctx); });
        const sc = SCRIPTS ? scriptOf(SCRIPTS, lang.id, end, (x) => model.byId.get(x)?.parentId, st) : null;
        const script = (sentences) => {
            if (!sc) return '';
            try { const ws = writePassage(sc.stage, st, sentences.flatMap((x) => x.words).filter((w) => w.form?.length)); return ws.length ? wordSvg(sc.stage, ws, 20) : ''; } catch { return ''; }
        };
        const scan = (l) => {
            const cells = [];
            l.syllables.forEach((s, i) => {
                if (l.breaks.includes(i)) cells.push(`<span class="po-break">${p.device === 'alliterative' ? '‖' : '|'}</span>`);
                cells.push(`<span class="po-syl${l.staves.includes(i) ? ' po-stave' : ''}"><span class="po-mark">${esc(l.marks[i])}</span><span>${esc(s)}</span></span>`);
            });
            const tally = p.device === 'accentual' ? `${l.beats} beats` : p.device === 'alliterative' ? `${l.staves.length} staves alliterate` : `${l.count} syllables`;
            return `<div class="po-scan">${cells.join('')}<span class="po-break">${esc(tally)}${l.scheme ? ', rhymes on -' + esc(l.rhyme) : ''}</span></div>`;
        };
        const lines = p.lines.map((l, k) => `<div class="po-line">
            ${p.device === 'parallel' && k % 2 === 0 && k ? '<hr style="opacity:.2">' : ''}
            <div><b class="po-text">${esc(l.spelling)}</b> ${sayButton(l.sentences.map((x) => x.ipa).join(' ‖ '), 'Hear the line', st)}${l.fits ? '' : ' <span class="po-miss">(the nearest line the language offers: it breaks the form)</span>'}</div>
            ${sc ? `<div class="pb-script">${script(l.sentences)}</div>` : ''}
            ${p.device === 'parallel' ? `<div class="hint">paired word: <b>${esc(l.pair)}</b></div>` : scan(l)}
            <div class="hint"><i>${esc(l.gloss)}</i></div>
            <div>${esc(l.english)}</div></div>`).join('');
        const all = p.lines.map((l) => l.sentences.map((x) => x.ipa).join(' ‖ ')).join(' ‖ ');
        const m = p.measures;
        out.innerHTML = `<div class="card"><h4 class="ty-head">${esc(p.title)}: ${esc(p.name.toLowerCase())} in ${esc(lang.name)} ${sayButton(all, 'Hear the poem', st)}</h4>
            <div class="hint">${esc(lang.name)}, ${yr(lang.born)} to ${yr(end)}${sc ? `, written in the ${esc(sc.stage.name)}` : ', never written: a poem said aloud'}. The form: ${esc(p.form)}. On Earth: ${esc(p.earth)}. ${p.kept} of ${p.lines.length} lines keep the form. Marks: ${esc(p.mark)}.</div>
            ${lines}
            <p style="margin-top:10px">${p.lines.map((l) => esc(l.english)).join('<br>')}</p></div>
          <div class="card"><h4 class="ty-head">Why this form</h4><ul>${p.why.map((w) => `<li>${esc(w.charAt(0).toUpperCase() + w.slice(1))}.</li>`).join('')}</ul>
            <div class="hint">Measured on its ${m.words} nouns, verbs and adjectives: ${Math.round(m.tone * 100)}% carry a tone, ${Math.round(m.long * 100)}% a long vowel; stress ${esc(m.rule)}; ${m.distinct} endings from the last stressed vowel, the commonest on ${Math.round(m.top * 100)}%.</div></div>
          <details class="card"><summary><b>How Earth's old verse fits its languages</b></summary>
            <p class="hint">A metre counts or patterns what a language's sounds make distinctive (Hanson and Kiparsky): pitch in Chinese regulated verse, vowel length in Greek, Latin, Sanskrit and Arabic verse, the stressed first syllable in Germanic alliterative verse, the syllable where stress tells nothing (French, Polish, Japanese), the beat where stress moves (English). Rhyme marks verse only where words end in many ways. Parallel couplets, the same thing said twice with paired words, are found in oral verse everywhere (Jakobson; Fox).</p>
            <table class="views-table compact"><tr><th>Form</th><th>On Earth</th></tr>${Object.values(DEVICES).map((d) => `<tr><td>${esc(d.name)}</td><td class="hint">${esc(d.earth)}</td></tr>`).join('')}</table>
            <ul class="hint">${SOURCES.map((s) => `<li>${esc(s)}</li>`).join('')}</ul></details>`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
