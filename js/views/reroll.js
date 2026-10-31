/**
 * Reroll preview (31 Oct 2026, for DJ's "I will reroll the language to try
 * and get sounds that sound better to me"): a language as it is beside a few
 * rolls it could have, each derived in the background (js/reroll-worker.js),
 * so the rolls can be heard and compared before one is kept. Each column is
 * the language with that roll: its sounds, the sample sentence and everyday
 * words, a word that differs from the language as it is in bold. "Keep this
 * roll" saves it on the box, as "Reroll its sounds" does (Ctrl+Z on the
 * chart takes it back); nothing else is saved.
 */

import { esc } from '../views.js';
import { configFor } from '../lang-project.js';
import { sayButton, say } from '../speech.js';
import { speak, RATE } from '../engine/speech/synth.js';

const GLOSSES = ['water', 'fire', 'sun', 'moon', 'star', 'man (human)', 'woman', 'child', 'mother', 'father', 'eye', 'hand', 'head', 'heart', 'house', 'tree',
    'stone', 'river', 'mountain', 'one', 'two', 'three', 'eat', 'drink', 'see', 'come', 'good', 'big', 'new', 'name'];
let worker = null;

export function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated && model.familyRootOf.get(l.id) !== 'lastnu').sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    state.count ??= 3;
    const lang = model.byId.get(state.lang);
    const now = lang?.reroll || 0;
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="rr-lang" list="rr-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="rr-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Rolls to try <input id="rr-count" type="number" min="1" max="5" value="${state.count}" style="width:4em"></label>
        <button class="btn" id="rr-go">Roll</button>
        <button class="btn" id="rr-hear" title="The sample sentence in each roll, one after another">Hear them in turn</button>
      </div>
      <div class="hint">${lang ? `${esc(lang.name)} as it is${now ? ` (rolled ${now} time${now > 1 ? 's' : ''})` : ''} beside the next rolls it could have. ${lang.parentId ? 'A roll redraws its own sound changes, and so its descendants\'; nothing else moves.' : 'On a proto-language a roll redraws the whole family.'} Each takes a few seconds to work out, off the page. "Keep this roll" saves it on the box; Ctrl+Z on the chart takes it back.` : ''}</div>
      <div id="rr-out"></div>`;
    el.querySelector('#rr-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; render(el, ctx); } });
    el.querySelector('#rr-count').addEventListener('change', (e) => { state.count = Math.max(1, Math.min(5, Math.round(+e.target.value || 3))); render(el, ctx); });
    el.querySelector('#rr-go').addEventListener('click', () => roll());
    // each roll's sentence in turn, a pause between, to compare by ear
    el.querySelector('#rr-hear').addEventListener('click', async () => {
        for (const r of rolls) {
            const x = results.get(r);
            if (!x?.sentence?.ipa || !el.isConnected) continue;
            say(x.sentence.ipa);
            await new Promise((res) => setTimeout(res, (speak(x.sentence.ipa).length / RATE) * 1000 + 600));
        }
    });
    if (!lang) return;
    const out = el.querySelector('#rr-out');
    const rolls = [now, ...Array.from({ length: state.count }, (_, k) => now + k + 1)];
    const results = new Map();

    const draw = () => {
        const base = results.get(now);
        const head = rolls.map((r) => `<th>${r === now ? 'As it is' : `Roll ${r}`}${r !== now && results.get(r)?.words ? ` <button class="btn rr-keep" data-roll="${r}">Keep this roll</button>` : ''}</th>`).join('');
        const cell = (r, f) => { const x = results.get(r); return x ? (x.error ? `<td class="hint">${esc(x.error)}</td>` : f(x)) : '<td class="hint">working it out…</td>'; };
        const sounds = rolls.map((r) => cell(r, (x) => `<td class="ipa">${x.inventory.consonants.length} consonants, ${x.inventory.vowels.length} vowels<div class="hint">${esc(x.inventory.consonants.join(' '))}<br>${esc(x.inventory.vowels.join(' '))}</div></td>`)).join('');
        // how it sounds, in three numbers over its basic words
        const feel = rolls.map((r) => cell(r, (x) => (x.feel ? `<td class="hint">${x.feel.syllables.toFixed(1)} syllables a word · ${Math.round(x.feel.open * 100)}% end in a vowel · ${Math.round(x.feel.clusters * 100)}% of sounds in a cluster</td>` : '<td></td>'))).join('');
        const sentence = rolls.map((r) => cell(r, (x) => (x.sentence ? `<td><b>${esc(x.sentence.spelling)}</b> ${sayButton(x.sentence.ipa)}<div class="ipa hint">/${esc(x.sentence.ipa)}/</div></td>` : '<td></td>'))).join('');
        const rows = GLOSSES.map((g, i) => `<tr><td class="hint">${esc(g.replace(/\s*\(.*\)$/, ''))}</td>${rolls.map((r) => cell(r, (x) => {
            const w = x.words[i];
            if (!w?.ipa) return '<td class="hint">—</td>';
            const differs = r !== now && base?.words?.[i]?.ipa && base.words[i].ipa !== w.ipa;
            return `<td>${differs ? '<b>' : ''}${esc(w.spelling)}${differs ? '</b>' : ''} ${sayButton(w.ipa)} <span class="ipa hint">/${esc(w.ipa)}/</span></td>`;
        })).join('')}</tr>`).join('');
        const first = SENTENCE_ENGLISH(results);
        out.innerHTML = `<table class="views-table compact rr-table"><tr><th></th>${head}</tr>
          <tr><td class="hint">sounds</td>${sounds}</tr>
          <tr><td class="hint">its words</td>${feel}</tr>
          <tr><td class="hint">${esc(first ?? 'sentence')}</td>${sentence}</tr>${rows}</table>`;
        for (const b of out.querySelectorAll('.rr-keep')) b.addEventListener('click', () => keep(+b.dataset.roll));
    };

    async function keep(r) {
        const doc = structuredClone(ctx.doc);
        const l = doc.languages.find((x) => x.id === lang.id);
        if (!l) return;
        if (r) l.reroll = r; else delete l.reroll;
        const res = await ctx.saveDoc(doc);
        if (!res?.ok) { out.insertAdjacentHTML('afterbegin', `<div class="views-empty">Could not save: ${esc((res?.errors || []).map((x) => x.message).join('; '))}</div>`); return; }
        ctx.doc = doc;
        out.insertAdjacentHTML('afterbegin', `<div class="hint"><b>${esc(lang.name)} now has roll ${r}.</b> The chart works it out again; Ctrl+Z there goes back. The views, scripts and place names catch up with npm run refresh.</div>`);
    }

    function roll() {
        worker?.terminate();
        results.clear();
        draw();
        try {
            worker = new Worker(new URL('../reroll-worker.js', import.meta.url), { type: 'module' });
        } catch (err) {
            out.innerHTML = `<div class="views-empty">The preview needs a worker: ${esc(err.message)}</div>`;
            return;
        }
        worker.onmessage = (e) => {
            const m = e.data;
            // (the view left or the window closed: stop working)
            if (!el.isConnected || el.closest('[hidden]')) { worker?.terminate(); worker = null; return; }
            if (m.id !== lang.id) return;
            if (m.done) { worker.terminate(); worker = null; return; }
            if (m.roll == null) { out.insertAdjacentHTML('afterbegin', `<div class="views-empty">${esc(m.error ?? 'failed')}</div>`); return; }
            results.set(m.roll, m);
            if (el.isConnected) draw();
        };
        const doc = { languages: ctx.doc.languages, borrowings: ctx.doc.borrowings, events: ctx.doc.events, groups: ctx.doc.groups, config: ctx.doc.config };
        worker.postMessage({ doc, id: lang.id, presentYear, rolls, glosses: GLOSSES });
    }
    roll();
}

/** The sample sentence's English, from whichever roll has come back. */
const SENTENCE_ENGLISH = (results) => [...results.values()].find((x) => x.sentence)?.sentence.english ?? null;
