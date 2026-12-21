/**
 * Pocket dictionary (DJ, 20 Dec 2026): a printable page per language with its
 * thousand commonest words, in both directions (the language to English, and
 * English to the language), each headword in the language's spelling and in
 * its 1765 script, with its IPA and a ▶, part of speech, meaning, a line on
 * where it came from and, for the words that go their own way, the irregular
 * forms. Made live from the language as it now is, like views/profile.js, so
 * a reroll rewrites the book.
 *
 * Which words are the commonest: the lexicon is drawn in a fixed priority of
 * meanings (lexicon/swadesh.js: Swadesh's lists first, then the everyday
 * concepts, the wider vocabulary last) and every root carries its rank in
 * that order, which is also what sets its zipf weight and so how fast it
 * wears (Pagel et al. 2007, frequency and rate of change). The book takes the
 * first thousand by that rank: the English frequency order the lexicon was
 * built in, not a count made afresh (no frequency table is kept in the repo).
 *
 * The language's own letter order: the letters its spelling uses, a digraph
 * one letter placed after its first letter (Spanish ch after c, Welsh ll
 * after l), an accented letter beside its plain one. See collator().
 */

import { esc } from '../views.js';
import { projectFor, configFor } from '../lang-project.js';
import { spellEntry } from '../engine/phonology/romanise.js';
import { inflect } from '../engine/text/sentence.js';
import { isIrregularClass } from '../engine/morphology/paradigm.js';
import { shownGloss } from '../engine/lexicon/relabel.js';
import { withStress } from '../engine/speech/stress.js';
import { loadScripts, scriptOf, wordSvg, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord } from '../engine/script/write.js';
import { sayButton } from '../speech.js';
import { originOf, POS } from './dictionary.js';

let SCRIPTS = null;
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });

const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const lower = (s) => String(s).normalize('NFC').toLocaleLowerCase();
const base = (c) => c.normalize('NFD').replace(/[\u0300-\u036f]/g, '');

/**
 * The language's letters in the order a dictionary of it would keep, and a
 * function that turns a spelling into a sortable key. The alphabet is read
 * off the spelling scheme (its letters, digraphs among them); the order is
 * the Latin one by the plain letter a letter starts with, a longer letter
 * after the single one it begins with, an accented one after its plain
 * letter, anything else (an apostrophe, a mark) after them all.
 */
export function collator(romanisation) {
    const letters = new Set();
    for (const v of romanisation?.map?.values?.() ?? []) { const l = lower(v); if (l) letters.add(l); }
    const rank = (l) => {
        const b = base(l)[0] ?? l[0];
        const plain = /^[a-z]$/.test(b) ? b.charCodeAt(0) - 96 : 100 + b.charCodeAt(0);
        // a plain single letter, then its accented forms, then the digraphs it begins
        return plain * 1000 + (base(l).length > 1 ? 500 + base(l).length * 10 : 0) + (l.normalize('NFD') !== base(l) ? 5 : 0) + (l.charCodeAt(0) % 5);
    };
    const alphabet = [...letters].sort((a, b) => rank(a) - rank(b) || a.localeCompare(b));
    const index = new Map(alphabet.map((l, i) => [l, i + 1]));
    const longest = Math.max(1, ...alphabet.map((l) => [...l].length));
    /** a spelling's letters, longest match first */
    const split = (spelling) => {
        const cs = [...lower(spelling)];
        const out = [];
        for (let i = 0; i < cs.length;) {
            let took = false;
            for (let n = Math.min(longest, cs.length - i); n >= 1; n--) {
                const piece = cs.slice(i, i + n).join('');
                if (index.has(piece)) { out.push(piece); i += n; took = true; break; }
            }
            if (!took) { out.push(cs[i]); i += 1; }
        }
        return out;
    };
    const keyOf = (spelling) => split(spelling).map((l) => index.get(l) ?? 1000 + (base(l).charCodeAt(0) || 0));
    const compare = (a, b) => {
        const x = keyOf(a), y = keyOf(b);
        for (let i = 0; i < Math.min(x.length, y.length); i++) if (x[i] !== y[i]) return x[i] - y[i];
        return x.length - y.length || a.localeCompare(b);
    };
    /** the letter a word is filed under (the heading in the book) */
    const initial = (spelling) => split(spelling).find((l) => /\p{L}/u.test(l)) ?? split(spelling)[0] ?? '';
    return { alphabet, compare, initial };
}

/** The meanings that can lead an English entry: the gloss without a bracketed sense. */
const englishHead = (gloss) => shownGloss(gloss);

/**
 * The one line on where a word came from, as the book gives it: a loan from a
 * language in a year, a compound, or "from Proto-X *form" for what was
 * inherited. (views/dictionary.js originOf says the rest.)
 */
function etymology(e, st, model) {
    const o = originOf(e, st, model);
    const h = st.histories?.get(e.id);
    if (/^inherited, from \*/.test(o) && h?.protoStage) {
        const stage = model.byId.get(h.protoStage)?.name;
        if (stage) return `inherited from ${stage} *${h.protoForm}`;
    }
    return o;
}

/** The forms of a word that goes its own way (morphology/irregular.js: went, children), as the paradigm gives them. */
function irregularForms(e, st) {
    if (!isIrregularClass(e.class) && !e.suppletive) return [];
    const cls = st.paradigm?.classes?.[e.class];
    if (!cls?.cells) return [];
    const seen = new Set([spellEntry(st, e)]);
    const out = [];
    // one cell for each slot (a tense, a case, the number), the third person where there is one: the forms that show the word's own way
    const slots = new Set();
    const cells = Object.keys(cls.cells).sort((a, b) => (/3SG/.test(b) ? 1 : 0) - (/3SG/.test(a) ? 1 : 0));
    for (const cell of cells) {
        const slot = String(cell).split('.')[0];
        if (slots.has(slot)) continue;
        let f;
        try { f = inflect(e, cell, st); } catch { continue; }
        if (!f?.length) continue;
        const sp = st.romanisation.spell(f);
        if (seen.has(sp)) continue;
        seen.add(sp);
        slots.add(slot);
        out.push({ cell, spelling: sp });
        if (out.length >= 6) break;
    }
    return out;
}

/** A cell as a reader wants it: PST.3SG becomes "past, 3sg". */
const CELL = { PST: 'past', PRS: 'present', FUT: 'future', IMP: 'imperative', PL: 'plural', SG: 'singular', NOM: 'nominative', ACC: 'accusative', GEN: 'genitive', DAT: 'dative', ABS: 'absolutive', ERG: 'ergative', INF: 'infinitive', PTCP: 'participle' };
const cellName = (c) => String(c).split('.').map((p) => CELL[p] ?? p.toLowerCase()).join(' ');

/**
 * The entries of a language's book: its commonest N, each with everything the
 * page prints. `st` is the language's state, `script` its script that year.
 */
export function bookEntries(model, st, count = 1000) {
    const words = st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length && e.pos !== 'name' && !/^(mood|evid|para):/.test(String(e.id)));
    words.sort((a, b) => (a.rank ?? 1e9) - (b.rank ?? 1e9) || String(a.id).localeCompare(String(b.id)));
    // one entry per spelling and meaning
    const seen = new Set();
    const picked = [];
    for (const e of words) {
        const k = `${e.gloss}|${e.pos}`;
        if (seen.has(k)) continue;
        seen.add(k);
        picked.push(e);
        if (picked.length >= count) break;
    }
    return picked.map((e) => ({
        entry: e,
        spelling: spellEntry(st, e) || e.ipa,
        ipa: e.ipa,
        said: withStress(st, e.ipa),
        gloss: englishHead(e.gloss),
        pos: POS[e.pos] || e.pos || '',
        origin: etymology(e, st, model),
        irregular: irregularForms(e, st).map((f) => ({ ...f, label: cellName(f.cell) })),
        rank: e.rank,
    }));
}

export function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated).sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= (model.byId.get('ukhdari') ? 'ukhdari' : langs.find((l) => l.died == null && !l.diverged)?.id);
    state.dir ??= 'both';
    state.count ??= 1000;
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="wb-lang" list="wb-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="wb-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Way <select id="wb-dir">${[['both', 'both ways'], ['from', 'language to English'], ['to', 'English to language']].map(([v, t]) => `<option value="${v}"${v === state.dir ? ' selected' : ''}>${t}</option>`).join('')}</select></label>
        <label>Words <input id="wb-count" type="number" min="50" max="3000" step="50" value="${state.count}" style="width:6em"></label>
        <button class="btn" id="wb-print">Print</button>
        <span class="hint">The commonest words of a language as a small dictionary, both ways, in its own letter order, ready to print.</span>
      </div><div id="wb-sheet" class="wb-sheet"><div class="hint">Deriving…</div></div>`;
    const again = () => render(el, ctx);
    el.querySelector('#wb-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; again(); } });
    el.querySelector('#wb-dir').addEventListener('change', (e) => { state.dir = e.target.value; again(); });
    el.querySelector('#wb-count').addEventListener('change', (e) => { state.count = Math.max(50, Math.min(3000, Math.round(+e.target.value) || 1000)); again(); });
    el.querySelector('#wb-print').addEventListener('click', () => printBook(el.querySelector('#wb-sheet'), lang?.name ?? 'dictionary'));
    if (!lang) return;
    if (!SCRIPTS) { loadScripts().then((d) => { if (d) { SCRIPTS = d; if (el.isConnected) render(el, ctx); } }); return; }
    setTimeout(() => {
        const sheet = el.querySelector('#wb-sheet');
        try { sheet.innerHTML = bookHtml(lang, model, presentYear, state); } catch (err) { sheet.innerHTML = `<div class="views-empty">Could not derive this language: ${esc(err.message)}</div>`; console.error(err); }
    }, 20);
}

function bookHtml(lang, model, presentYear, state) {
    const project = projectFor(model, lang.id, presentYear);
    const st = project.stateOf(lang.id);
    const year = Math.min(presentYear ?? 1765, model.diedOf?.(lang) ?? lang.died ?? presentYear ?? 1765);
    let script = null;
    try { script = SCRIPTS ? scriptOf(SCRIPTS, lang.id, year, (x) => model.byId.get(x)?.parentId, st) : null; } catch { script = null; }
    const written = (r) => {
        if (!script) return '';
        try {
            const w = writeWord(script.stage, r.entry.form, r.entry.gloss, st.phonotactics, { domain: r.entry.domain });
            if (!w.length) return '';
            const vertical = script.stage.direction === 'ttb';
            return `<span class="wb-sc">${wordSvg(script.stage, w, vertical ? 14 : 16)}</span>`;
        } catch { return ''; }
    };
    const rows = bookEntries(model, st, state.count);
    const col = collator(st.romanisation);
    const dir = state.dir;
    const sections = [];
    if (dir !== 'to') {
        const sorted = [...rows].sort((a, b) => col.compare(a.spelling, b.spelling));
        let cur = null;
        const body = sorted.map((r) => {
            const h = col.initial(r.spelling);
            const head = h !== cur ? (cur = h, `<h4 class="wb-letter">${esc(h.toLocaleUpperCase())} ${esc(h)}</h4>`) : '';
            return `${head}<div class="wb-e"><b class="wb-h">${esc(r.spelling)}</b> ${written(r)} <span class="ipa">/${esc(r.ipa)}/</span> ${sayButton(r.said, 'Hear it', st)} <i>${esc(r.pos)}</i> ${esc(r.gloss)}
              <div class="wb-o">${esc(r.origin)}</div>${r.irregular.length ? `<div class="wb-irr">Irregular: ${r.irregular.map((f) => `${esc(f.label)} <b>${esc(f.spelling)}</b>`).join('; ')}</div>` : ''}</div>`;
        }).join('');
        sections.push(`<h3>${esc(lang.name)} to English</h3><div class="wb-cols">${body}</div>`);
    }
    if (dir !== 'from') {
        const sorted = [...rows].sort((a, b) => a.gloss.localeCompare(b.gloss, 'en') || a.pos.localeCompare(b.pos));
        let cur = null;
        const body = sorted.map((r) => {
            const h = (base(r.gloss)[0] ?? '#').toUpperCase();
            const head = h !== cur ? (cur = h, `<h4 class="wb-letter">${esc(h)}</h4>`) : '';
            return `${head}<div class="wb-e"><b>${esc(r.gloss)}</b> <i>${esc(r.pos)}</i> <b class="wb-h">${esc(r.spelling)}</b> ${written(r)} <span class="ipa">/${esc(r.ipa)}/</span> ${sayButton(r.said, 'Hear it', st)}</div>`;
        }).join('');
        sections.push(`<h3>English to ${esc(lang.name)}</h3><div class="wb-cols">${body}</div>`);
    }
    return `<style>
        .wb-sheet h2{margin:4px 0}.wb-sheet h3{border-bottom:1px solid var(--border);margin:14px 0 6px}
        .wb-cols{column-count:2;column-gap:28px}.wb-e{break-inside:avoid;margin:0 0 5px;font-size:12px;line-height:1.35}
        .wb-letter{break-after:avoid;margin:10px 0 3px;font-size:15px;border-bottom:1px solid var(--bg-sunken)}
        .wb-o{color:var(--muted);font-size:10.5px}.wb-irr{font-size:11px}.wb-sc{display:inline-block;vertical-align:middle;max-width:140px;overflow:hidden;color:var(--text)}
        .wb-sheet i{color:var(--muted)}
      </style>
      <h2>${esc(lang.name)}: a pocket dictionary</h2>
      <div class="hint">The ${rows.length} commonest words, in the order of the language's own letters (${esc(col.alphabet.join(' ')).toUpperCase()}). ${script ? `Written in the ${esc(script.stage.name)}, as in ${yr(year)}.` : ''} Each meaning is given as the lexicon names it; the rank is the lexicon's own frequency order.</div>
      ${sections.join('')}`;
}

function printBook(sheet, name) {
    const w = window.open('', '_blank');
    if (!w) return;
    w.document.write(`<!doctype html><meta charset="utf-8"><title>${esc(name)}: pocket dictionary</title>
      <style>
        @page{size:A4;margin:14mm 12mm}
        body{font:11px Georgia,serif;margin:0;color:#111}h2{font-size:22px;margin:0 0 2px}h3{font-size:15px;margin:14px 0 6px;border-bottom:1.5px solid #111;break-before:page}
        h3:first-of-type{break-before:auto}
        .hint,.wb-o{color:#666;font-family:sans-serif;font-size:9px}.ipa{font-family:'Charis SIL','Doulos SIL',serif;color:#444}
        .wb-cols{column-count:2;column-gap:10mm;column-rule:1px solid #ddd}.wb-e{break-inside:avoid;margin:0 0 4px;line-height:1.3}
        .wb-letter{break-after:avoid;margin:8px 0 3px;font-size:13px;border-bottom:1px solid #bbb;font-family:sans-serif}
        .wb-irr{font-size:10px}.wb-sc{display:inline-block;vertical-align:middle;max-width:120px;overflow:hidden}
        i{color:#555}svg{color:#111;fill:currentColor}button,.say{display:none}
      </style>${sheet.innerHTML.replace(/<style>[\s\S]*?<\/style>/, '')}`);
    w.document.close();
    w.focus();
    w.print();
}
