/**
 * Songs (2 Nov 2026, DJ: "make some songs with the languages"): English
 * lyrics, a stanza to a paragraph, translated into a language and sung by the
 * AI voice to a tune composed for the words (tools/voice/sing.py, run by the
 * server: POST /api/sing), over a band made in code. A stanza that comes back
 * is the chorus, sung a little higher and with a choir. Six styles: pop, a
 * ballad, a terrace anthem, a lullaby, a sea shanty, a waltz. Needs the AI voice (tools/voice/setup.ps1).
 */

import { esc } from '../views.js';
import { projectFor, configFor } from '../lang-project.js';
import { translate } from '../engine/text/translate.js';
import { withStress } from '../engine/speech/stress.js';
import { aiVoiceFor, engineChoice } from '../speech.js';

const SAMPLE = `The night is warm and the city sings.
I walk with you beside the river.
The lights of the harbour are bright on the water.
Tonight the whole world is young.

We are one people under one sky.
Sing with me, sing with me.
From the mountains to the sea,
we are one people, you and I.

The trains are full and the streets are bright.
A thousand voices speak one language.
Nobody is a stranger here.
Tonight the whole world is home.

We are one people under one sky.
Sing with me, sing with me.
From the mountains to the sea,
we are one people, you and I.`;

// the styles a man leads (sing.py): the others a woman
const MEN_LEAD = new Set(['ballad', 'anthem', 'shanty']);
const STYLES = [['pop', 'Pop (a woman’s voice, a choir in the chorus)'], ['ballad', 'Ballad (a man’s voice, a plucked string)'], ['anthem', 'Terrace anthem (drums, claps, a big choir)'],
    ['lullaby', 'Lullaby (slow, a woman’s voice, a music box)'], ['shanty', 'Sea shanty (men’s voices, the whole crew in the chorus)'], ['waltz', 'Waltz (three beats to the bar, an accordion)']];
let lastUrl = null;

export async function render(el, ctx) {
    const { model, state } = ctx;
    const langs = model.languages.filter((l) => (configFor(model.familyRootOf.get(l.id), model) || l.id === 'lastnu') && !l.generated).sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('lastnu') ? 'lastnu' : langs[0]?.id;
    state.style ??= 'pop';
    state.lyrics ??= SAMPLE;
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="sg-lang" list="sg-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="sg-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Style <select id="sg-style">${STYLES.map(([k, v]) => `<option value="${k}"${state.style === k ? ' selected' : ''}>${esc(v)}</option>`).join('')}</select></label>
        <button class="btn" id="sg-go">Sing it</button>
      </div>
      <div class="hint">Write the words in English, a blank line between stanzas; a stanza that comes back is the chorus. Plain sentences translate best. A song takes about a minute to make, and the same words in the same language and style are made only once.</div>
      <textarea id="sg-words" rows="12" style="width:100%;box-sizing:border-box;margin:8px 0">${esc(state.lyrics)}</textarea>
      <div id="sg-out"></div>`;
    el.querySelector('#sg-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; render(el, ctx); } });
    el.querySelector('#sg-style').addEventListener('change', (e) => { state.style = e.target.value; });
    el.querySelector('#sg-words').addEventListener('input', (e) => { state.lyrics = e.target.value; });
    el.querySelector('#sg-go').addEventListener('click', () => sing(el, ctx, lang));
}

async function sing(el, ctx, lang) {
    const { model, presentYear, state } = ctx;
    const out = el.querySelector('#sg-out');
    const go = el.querySelector('#sg-go');
    if (!lang) return;
    go.disabled = true;
    out.innerHTML = `<div class="hint">Translating the words into ${esc(lang.name)}…</div>`;
    await new Promise((r) => setTimeout(r, 30));
    try {
        const project = projectFor(model, lang.id, presentYear);
        const st = project.stateOf(lang.id);
        const stanzas = state.lyrics.split(/\n\s*\n/).map((s) => s.split('\n').map((l) => l.trim()).filter(Boolean)).filter((s) => s.length);
        const key = (s) => s.join('\n').toLowerCase();
        const seen = new Map();
        for (const s of stanzas) seen.set(key(s), (seen.get(key(s)) || 0) + 1);
        const memo = new Map();
        const lineOf = (english) => {
            if (!memo.has(english)) {
                const r = translate(st, english);
                memo.set(english, { english, ipa: withStress(st, r.sentences.map((x) => x.ipa).join(' | ')), spelling: r.sentences.map((x) => x.spelling).join(' '), missing: r.missing || [] });
            }
            return memo.get(english);
        };
        const sections = stanzas.map((s) => ({ kind: seen.get(key(s)) > 1 ? 'chorus' : 'verse', lines: s.map(lineOf) }));
        const lost = [...new Set(sections.flatMap((s) => s.lines.flatMap((l) => l.missing)))];
        const title = stanzas[0]?.[0]?.replace(/[.,!?]+$/, '') || 'Song';
        out.innerHTML = `<div class="hint">Singing in ${esc(lang.name)}… (about a minute; the voice may take a little longer the first time)</div>${lyricsTable(sections)}`;
        // sung by the language's own man or woman (as the style wants), unless one voice for all is chosen
        const lead = engineChoice() === 'ai' ? aiVoiceFor(lang.id, MEN_LEAD.has(state.style) ? 'low' : 'high') : null;
        const res = await fetch('/api/sing', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ id: `${lang.id}-${title}`, title, lang: lang.id, style: state.style, sections, lead }) });
        if (!res.ok) { const j = await res.json().catch(() => ({})); throw new Error(j.error || `the server said ${res.status}`); }
        const blob = await res.blob();
        if (lastUrl) URL.revokeObjectURL(lastUrl);
        lastUrl = URL.createObjectURL(blob);
        out.innerHTML = `<audio controls autoplay src="${lastUrl}" style="width:100%"></audio>
          <div style="margin:6px 0"><a class="btn" href="${lastUrl}" download="${esc(`${lang.name} - ${title}.wav`)}">Download</a></div>
          ${lost.length ? `<div class="hint">No word in ${esc(lang.name)} for: ${lost.map(esc).join(', ')} (sung as written)</div>` : ''}${lyricsTable(sections)}`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">The song could not be made: ${esc(err.message)}. Singing needs the AI voice (tools/voice/setup.ps1).</div>`;
    } finally {
        go.disabled = false;
    }
}

function lyricsTable(sections) {
    const seen = new Set();
    let verse = 0;
    return sections.map((s) => {
        const label = s.kind === 'chorus' ? 'Chorus' : `Verse ${++verse}`;
        const k = s.lines.map((l) => l.english).join('\n');
        if (seen.has(k)) return `<h4 style="margin:10px 0 2px">${label}</h4><div class="hint">(as before)</div>`;
        seen.add(k);
        return `<h4 style="margin:10px 0 2px">${label}</h4><table class="views-table">${s.lines.map((l) => `<tr><td><b>${esc(l.spelling)}</b></td><td class="hint">${esc(l.english)}</td></tr>`).join('')}</table>`;
    }).join('');
}
