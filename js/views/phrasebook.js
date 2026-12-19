/**
 * A phrasebook (31 Oct 2026): a traveller's book of a language as it stands,
 * section by section (js/engine/text/phrasebook.js): each phrase in English,
 * in the language's own letters (▶ to hear it), in its script, and in IPA;
 * then conversations, two speakers in two voices (2 Nov 2026); then the
 * numbers, in words and in the script's numerals. The names in it
 * are the language's own country and that country's largest city, read in
 * its sounds. Printable. Worked out live, so a reroll changes it.
 */

import { esc } from '../views.js';
import { projectFor, configFor, stateAtYear } from '../lang-project.js';
import { loadScripts, scriptOf, writePassage, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord, wordSvg } from '../engine/script/write.js';
import { parseWord } from '../engine/features.js';
import { numberWords, monthNames, weekdayNames, calendarCustoms } from '../engine/lexicon/calendar.js';
import { PHRASEBOOK, PHRASEBOOK_NUMBERS, CONVERSATIONS } from '../engine/text/phrasebook.js';
import { loadGazetteer } from './places.js';
import { namesFor, setterFor } from './texts.js';
import { sayButton, sayInTurn, voice } from '../speech.js';

let SCRIPTS = null;
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!SCRIPTS) { el.innerHTML = '<div class="hint">Loading the scripts…</div>'; SCRIPTS = await loadScripts(); }
    const gaz = await loadGazetteer();
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated).sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="pb-lang" list="pb-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="pb-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <button class="btn" id="pb-print">Print</button>
      </div><div id="pb-out"><div class="hint">Setting the book…</div></div>`;
    el.querySelector('#pb-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; render(el, ctx); } });
    el.querySelector('#pb-print').addEventListener('click', () => {
        const book = el.querySelector('#pb-out')?.innerHTML;
        const w = book && window.open('', '_blank');
        if (!w) return;
        w.document.write(`<!doctype html><meta charset="utf-8"><title>${esc(lang?.name ?? '')} phrasebook</title><style>body{font-family:Georgia,serif;margin:24px;color:#111}
          table{border-collapse:collapse;width:100%}td{padding:4px 8px;border-bottom:1px solid #ddd;vertical-align:middle}h3{margin:18px 0 6px}.hint{color:#555}button{display:none}svg{fill:#111}</style>${book}`);
        w.document.close();
        w.focus();
        setTimeout(() => w.print(), 300);
    });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#pb-out');
    try {
        const project = projectFor(model, lang.id, presentYear);
        const st = project.stateOf(lang.id) || stateAtYear(project, lang.id, presentYear);
        const sc = scriptOf(SCRIPTS, lang.id, presentYear, (x) => model.byId.get(x)?.parentId, st);
        const names = namesFor(gaz, model, lang.id, null);
        const set = setterFor(st, [names.country, names.city]);
        const fill = (s) => s.replace('{country}', names.country ?? '').replace('{city}', names.city ?? '');
        const script = (words) => {
            if (!sc) return '';
            try {
                const ws = writePassage(sc.stage, st, words.filter((w) => w.form?.length));
                return ws.length ? wordSvg(sc.stage, ws, 22) : '';
            } catch { return ''; }
        };
        const missing = new Set();
        const sections = PHRASEBOOK.map((sec) => {
            const rows = sec.phrases.filter((p) => !/\{(country|city)\}/.test(p) || (names.country && names.city)).map((p) => {
                const english = fill(p);
                const r = set(english);
                for (const m of r.missing) missing.add(m);
                const spelling = r.sentences.map((x) => x.spelling).join(' ');
                const ipa = r.sentences.map((x) => x.ipa).join(' ‖ ');
                // (a question said rising)
                const said = r.sentences.map((x) => `${x.ipa}${x.spelling.endsWith('?') ? '?' : ''}`).join(' ‖ ');
                // to a stranger, where the language has a polite "you" (French vous, German Sie) and the phrase says "you"
                let polite = '';
                if (/\byou(r|rs)?\b/i.test(english) && st.paradigm?.categories?.pronouns?.polite) {
                    const p = set(english, { polite: true });
                    const ps = p.sentences.map((x) => x.spelling).join(' ');
                    if (ps !== spelling) polite = `<div class="hint">to a stranger: <b>${esc(ps)}</b> ${sayButton(p.sentences.map((x) => `${x.ipa}${x.spelling.endsWith('?') ? '?' : ''}`).join(' ‖ '), 'Hear it', st)}</div>`;
                }
                return `<tr><td>${esc(english)}</td><td><b>${esc(spelling)}</b> ${sayButton(said, 'Hear it', st)}<div class="pb-script">${script(r.sentences.flatMap((x) => x.words))}</div><div class="ipa hint">/${esc(ipa)}/</div>${polite}</td></tr>`;
            }).join('');
            return `<h3>${esc(sec.title)}</h3><table class="views-table compact pb-table">${rows}</table>`;
        });
        // conversations: their two speakers in two voices, the first in the voice chosen (▶ beside the title says it all)
        const talks = CONVERSATIONS.map((c, ci) => {
            const rows = c.lines.map(([who, en], k) => {
                const english = fill(en);
                const r = set(english);
                for (const m of r.missing) missing.add(m);
                const said = r.sentences.map((x) => `${x.ipa}${x.spelling.endsWith('?') ? '?' : ''}`).join(' ‖ ');
                return `<tr data-line="${k}" data-who="${who}"><td><span class="pb-who">${esc(c.who[who])}</span><br>${esc(english)}</td><td><b>${esc(r.sentences.map((x) => x.spelling).join(' '))}</b> ${sayButton(said, 'Hear it', st)}<div class="pb-script">${script(r.sentences.flatMap((x) => x.words))}</div><div class="ipa hint">/${esc(r.sentences.map((x) => x.ipa).join(' ‖ '))}/</div></td></tr>`;
            }).join('');
            return `<h4 class="pb-talk-title">${esc(c.title)} <button type="button" class="btn pb-talk" data-talk="${ci}" title="The conversation said by its two speakers in turn">Hear the conversation</button></h4><table class="views-table compact pb-table" data-talk="${ci}">${rows}</table>`;
        });
        // the numbers, in words and (where the script has them) its numerals
        const numerals = (n) => {
            const by = new Map((sc?.stage.numerals || []).map((x) => [x.value, x]));
            if (!by.size) return '';
            const signs = [];
            for (const v of [1000, 100, 10]) while (by.has(v) && n >= v) { signs.push(by.get(v)); n -= v; }
            if (by.has(5) && n >= 5) { signs.push(by.get(5)); n -= 5; }
            while (n > 0) { const one = by.get(Math.min(n, 4)) || by.get(1); signs.push(one); n -= one.value; }
            const size = 20, k = size / 100;
            let x = 0;
            const parts = signs.map((s) => { const b = s.box || { x0: 0.2, x1: 0.8 }; const g = `<g transform="translate(${(x - b.x0 * size).toFixed(1)},0) scale(${k})"><path d="${s.path}"/></g>`; x += Math.max(0.08, b.x1 - b.x0) * size + size * 0.12; return g; });
            return `<svg viewBox="0 0 ${Math.max(1, x).toFixed(0)} ${size}" width="${Math.max(1, x).toFixed(0)}" height="${size}" fill="currentColor">${parts.join('')}</svg>`;
        };
        // a word of the calendar (lexicon/calendar.js): a word-sign script writes each part by its meaning, the others by sound
        const calendarRow = (label, w, extra = '', meaning = '') => {
            if (!w || w.missing) return `<tr><td>${esc(label)}</td><td class="hint">no word</td></tr>`;
            let inScript = '';
            if (sc) {
                try {
                    const ws = sc.stage.logographic && w.signs ? [w.signs.flatMap((x) => writeWord(sc.stage, x.form, x.concept, st.phonotactics))]
                        : w.ipa.split(' ').map((x) => writeWord(sc.stage, parseWord(x), null, st.phonotactics));
                    inScript = ws.filter((x) => x.length).length ? wordSvg(sc.stage, ws.filter((x) => x.length), 20) : '';
                } catch { inScript = ''; }
            }
            return `<tr><td>${esc(label)}${meaning ? ` <span class="hint">(${esc(meaning)})</span>` : ''}</td><td><b>${esc(w.spelling)}</b> ${sayButton(w.ipa, 'Hear it', st)}<div class="pb-script">${inScript} ${extra}</div><div class="ipa hint">/${esc(w.ipa)}/</div></td></tr>`;
        };
        const numberRows = PHRASEBOOK_NUMBERS.map((n) => calendarRow(String(n), numberWords(st, n), numerals(n))).join('');
        // the days, by the family's custom (for the sun, the moon and the elements, or numbered, from Sunday as both count), and the months
        const rootId = model.familyRootOf.get(lang.id);
        const customs = calendarCustoms(configFor(rootId, model)?.seed ?? rootId);
        const DAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
        const dayRows = weekdayNames(st, customs).map((d, i) => calendarRow(DAYS[i], d, '', d.meaning)).join('');
        const monthRows = monthNames(st).map((m) => calendarRow(m.english, m, '', m.meaning)).join('');
        const where = names.country ? ` The names in it are ${esc(names.country)}${names.city ? ` and its largest city, ${esc(names.city)}` : ''}, read in its sounds.` : '';
        out.innerHTML = `<h2 class="pb-title">${esc(lang.name)} phrasebook</h2>
          <div class="hint">${esc(lang.name)} as it is spoken in ${presentYear} AFA${sc ? `, written in the ${esc(sc.stage.name)}` : ', not yet written'}.${where} ▶ says each phrase.</div>
          ${sections.join('')}
          <h3>Conversations</h3><div class="hint">Two people talking, each in a voice of their own.</div>${talks.join('')}
          <h3>Numbers</h3><table class="views-table compact pb-table">${numberRows}</table>
          <h3>Days of the week</h3><table class="views-table compact pb-table">${dayRows}</table>
          <h3>Months</h3><table class="views-table compact pb-table">${monthRows}</table>
          ${missing.size ? `<div class="hint">No word yet for: ${esc([...missing].join(', '))} (left in English, in angle brackets).</div>` : ''}`;
        const first = voice(), other = first === 'low' ? 'high' : 'low';
        for (const b of out.querySelectorAll('.pb-talk')) {
            b.addEventListener('click', () => {
                const rows = [...out.querySelectorAll(`table[data-talk="${b.dataset.talk}"] tr[data-line]`)];
                const lines = rows.map((tr) => ({ ipa: tr.querySelector('[data-say]')?.getAttribute('data-say'), who: tr.dataset.who === '0' ? first : other, lang: lang.id }));
                sayInTurn(lines, (k) => rows.forEach((tr, i) => tr.classList.toggle('pb-now', i === k)));
            });
        }
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
