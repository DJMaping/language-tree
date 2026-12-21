/**
 * Famous mistranslations (Views > Texts & writing; DJ, 21 Dec 2026): treaties
 * and slogans that turned on one word with two meanings. The words are read
 * from the languages as they stood in the year (lexicon/academy.js
 * oneWordFor), so a reroll changes them; when a language no longer has the
 * double meaning, the story is marked as not holding. The stories:
 * data/history/misreadings.json. Changes no word.
 */

import { esc } from '../views.js';
import { projectFor, stateAtYear } from '../lang-project.js';
import { oneWordFor } from '../engine/lexicon/academy.js';
import { spellEntry } from '../engine/phonology/romanise.js';
import { sayButton } from '../speech.js';

let DATA = null;

export async function render(el, ctx) {
    const { model, presentYear } = ctx;
    if (!DATA) { el.innerHTML = '<div class="hint">Loading…</div>'; DATA = await (await fetch('data/history/misreadings.json', { cache: 'no-store' })).json(); }
    const bodies = DATA.stories.map(() => '<div class="hint">Working it out…</div>');
    const page = () => { el.innerHTML = `<div class="hint">Each turns on a real word of the language in that year. The stories are told around the words.</div>${DATA.stories.map((s, i) => `<div class="card"><h3>${esc(s.title)}</h3><div class="hint">${esc(s.event)}, ${s.year}</div>${bodies[i]}</div>`).join('')}`; };
    page();
    const at = (id, year) => {
        const project = projectFor(model, id, presentYear);
        const st = stateAtYear(project, id, year);
        if (!st) throw new Error(`${model.byId.get(id)?.name ?? id} was not spoken in ${year}`);
        return st;
    };
    const quote = (gs) => gs.map((g) => `"${g}"`).join(gs.length > 2 ? ', ' : ' and ');
    for (const [i, s] of DATA.stories.entries()) {
        await new Promise((r) => setTimeout(r, 20));
        if (el.isConnected === false) return;   // another view was opened meanwhile
        try {
            const lines = [];
            let holds = true;
            for (const id of s.double.langs) {
                const st = at(id, s.year);
                const w = oneWordFor(st, s.double.glosses);
                const name = model.byId.get(id).name;
                if (!w) { holds = false; lines.push(`<div>${esc(name)} no longer has one word for ${esc(quote(s.double.glosses))}, so this story does not hold after the last reroll.</div>`); continue; }
                const by = new Map(w.entries.map((e) => [e.gloss, spellEntry(st, e)]));
                lines.push(`<div>${esc(name)}: <b>${esc([...new Set(by.values())].join(', '))}</b> ${sayButton(w.ipa, 'Hear it', st)} <span class="ipa hint">/${esc(w.ipa)}/</span> is ${esc(quote(s.double.glosses))}.</div>`);
                if (s.slogan) lines.push(`<div class="pv-say"><b class="pv-text">${esc(s.slogan.map((g) => by.get(g)).join(' '))}!</b></div>`);
            }
            if (s.plain) {
                const st = at(s.plain.lang, s.year);
                const words = s.plain.glosses.map((g) => { const e = st.entries.find((x) => x.gloss === g && !x.loan && !x.retired && !x.paradigm); return e ? `<b>${esc(spellEntry(st, e))}</b> ${sayButton(e.ipa, 'Hear it', st)} "${esc(g)}"` : null; });
                if (words.every(Boolean)) lines.push(`<div>${esc(model.byId.get(s.plain.lang).name)}: ${words.join(', ')}.</div>`);
            }
            bodies[i] = `${lines.join('')}${holds ? `<p>${esc(s.story)}</p>` : ''}<div class="hint">On Earth: ${esc(s.earth)}</div>`;
        } catch (err) {
            bodies[i] = `<div class="views-empty">${esc(err.message)}</div>`;
            console.error(err);
        }
        page();
    }
}
