/**
 * Ancient texts (DJ, 19 Dec 2026): a short and a long text such as a pot or a
 * stone would carry, said in a proto-language, then the same text as each
 * living daughter says it today, with what became of each word: kept (and
 * how its sound changed), kept with a shifted meaning, or replaced (by a
 * loan, a compound, or another word that took over). The lines are the
 * translator (js/engine/text/translate.js) on each language as the engine
 * derived it, and the fates are read off the lexicon's stable entry ids
 * (js/engine/text/proto-texts.js). Worked out live; nothing is stored.
 */

import { esc } from '../views.js';
import { projectFor } from '../lang-project.js';
import { translate } from '../engine/text/translate.js';
import { protoTexts } from '../engine/text/proto-texts.js';
import { sayButton } from '../speech.js';

const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const COLOUR = { kept: 'var(--ok, #3d8b4f)', replaced: 'var(--bad, #b5532f)', lost: '#888' };

/** The reconstructed languages with living descendants, and each one's living leaves. */
export function protoChoices(model) {
    const kids = new Map();
    for (const l of model.languages) if (l.parentId) (kids.get(l.parentId) || kids.set(l.parentId, []).get(l.parentId)).push(l);
    const leavesOf = (id) => {
        const out = [];
        const walk = (n) => {
            const k = kids.get(n.id) || [];
            if (!k.length) { if (!n.died && !n.diverged && !n.generated && n.id !== id) out.push(n); } else k.forEach(walk);
        };
        walk(model.byId.get(id));
        return out;
    };
    return model.languages.filter((l) => l.reconstructed && !l.generated && /^proto-/.test(l.id)).map((l) => ({ lang: l, leaves: leavesOf(l.id) }))
        .filter((x) => x.leaves.length).sort((a, b) => a.lang.name.localeCompare(b.lang.name));
}

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    const choices = protoChoices(model);
    state.proto ??= choices.find((c) => c.lang.id === 'proto-arten') ? 'proto-arten' : choices[0]?.lang.id;
    const choice = choices.find((c) => c.lang.id === state.proto);
    el.innerHTML = `<div class="views-controls">
        <label>Proto-language <select id="pt-proto">${choices.map((c) => `<option value="${esc(c.lang.id)}"${c.lang.id === state.proto ? ' selected' : ''}>${esc(c.lang.name)} (${c.leaves.length} living)</option>`).join('')}</select></label>
      </div><div id="pt-out"><div class="hint">Working it out…</div></div>`;
    el.querySelector('#pt-proto').addEventListener('change', (e) => { state.proto = e.target.value; render(el, ctx); });
    if (!choice) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#pt-out');
    try {
        const project = projectFor(model, choice.lang.id, presentYear);
        const pst = project.stateOf(choice.lang.id);
        const leaves = choice.leaves.map((l) => ({ id: l.id, name: l.name, state: project.stateOf(l.id) })).filter((l) => l.state);
        const res = protoTexts(pst, leaves, (st, en) => translate(st, en));
        const sentences = (list) => list.map((x) => `<div><b>${esc(x.spelling)}</b> <span class="ipa">/${esc(x.ipa)}/</span> ${sayButton(x.ipa, 'Hear it', pst)}</div>`).join('');
        const section = (label, t) => {
            if (!t) return `<div class="card"><h4 class="ty-head">${label}</h4><div class="views-empty">${esc(choice.lang.name)} lacks the words for any of these texts.</div></div>`;
            const medium = t.medium === 'pot' ? 'scratched on a pot' : 'cut in a stone';
            const rows = t.daughters.map((d) => `<details><summary><b>${esc(d.name)}</b>: ${esc(d.sentences.map((x) => x.spelling).join(' ') || '(untranslated)')}</summary>
              ${d.sentences.map((x) => `<div class="ipa">/${esc(x.ipa)}/ ${sayButton(x.ipa, 'Hear it', project.stateOf(d.id))}</div>`).join('')}
              <table class="views-table compact"><tr><th>Meaning</th><th>Then</th><th>Now</th><th>What became of it</th></tr>
              ${d.fates.map((f) => `<tr><td>${esc(f.concept)}</td><td class="ipa">${esc(f.proto.spelling)} /${esc(f.proto.ipa)}/</td><td class="ipa">${f.now ? `${esc(f.now.spelling)} /${esc(f.now.ipa)}/` : '–'}</td><td style="color:${COLOUR[f.status]}">${esc(f.text)}</td></tr>`).join('')}</table></details>`).join('');
            const kept = Math.round(t.keptShare * 100);
            return `<div class="card"><h4 class="ty-head">${label}: ${esc(t.title)}, ${medium}</h4>
              <p class="hint">In English: "${esc(t.en)}"</p>
              <div class="hint">${esc(choice.lang.name)}${choice.lang.born != null ? `, from ${yr(choice.lang.born)}` : ''}:</div>${sentences(t.proto.sentences)}
              <p class="hint" style="margin-top:8px">The same text in each living daughter today (${kept}% of the content words survive, summed over all). Open one for its word-by-word fates.</p>${rows}</div>`;
        };
        out.innerHTML = `${section('Short text', res.short)}${section('Long text', res.long)}`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
