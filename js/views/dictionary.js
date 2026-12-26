/**
 * Dictionary: a searchable dictionary of any language in the chart, with each
 * word's spelling, pronunciation, part of speech, origin and register, and a
 * CSV download or a printable page. Derived live for the language picked.
 */

import { esc } from '../views.js';
import { projectFor, configFor } from '../lang-project.js';
import { spellEntry } from '../engine/phonology/romanise.js';
import { GENDER_LABELS } from '../engine/morphology/gender.js';
import { classifierOf, classifierWord, CLASSIFIER_CLASSES } from '../engine/morphology/classifiers.js';
import { loadScripts, scriptOf, wordSvg, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord } from '../engine/script/write.js';
import { shownGloss } from '../engine/lexicon/relabel.js';
import { withStress } from '../engine/speech/stress.js';
import { sayButton } from '../speech.js';
import { DERIVATIONS } from '../engine/lexicon/derivation.js';

let SCRIPTS = null;   // data/scripts.json, once loaded
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });

const PAGE = 120;
export const POS = { n: 'noun', v: 'verb', adj: 'adjective', adv: 'adverb', pron: 'pronoun', num: 'numeral', dem: 'demonstrative', interrog: 'interrogative', quant: 'quantifier', prep: 'adposition', adp: 'adposition', conj: 'conjunction', part: 'particle', clf: 'classifier', art: 'article' };

/** A year as the chart writes it: 850 BFA, 1397 AFA. */
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);

/** What kind of word each ending makes (lexicon/derivation.js). */
const AFFIX = Object.fromEntries(DERIVATIONS.map((d) => [d.key, d.label]));

export function originOf(e, state, model) {
    // Words for modern things (js/engine/lexicon/modern.js) say how they were made.
    // "don't", "let" and the articles: the words they were made from
    if ((e.mood || e.article || e.evidential) && e.grammaticalisedFrom) return `from “${e.grammaticalisedFrom.gloss}”${e.grammaticalisedFrom.year != null ? `, c. ${yr(e.grammaticalisedFrom.year)}` : ', inherited'}`;
    // a numeral classifier: the noun it grew from (morphology/classifiers.js)
    if (e.classifier && e.grammaticalisedFrom) return `the word “${e.grammaticalisedFrom.gloss}”, a counting word for ${CLASSIFIER_CLASSES[e.classifier]?.label ?? e.classifier}${e.grammaticalisedFrom.year != null ? ` since c. ${yr(e.grammaticalisedFrom.year)}` : ''}`;
    // Lastnu's own words (scripts/build-lastnu.js): the source each root came from, or the road a modern word took
    if (e.originText) return e.originText;
    const m = e.modern;
    const firstHere = m?.birthplace ? '; first said here, and Lastnu and the world took it from this language' : '';
    if (m?.strategy === 'calque') return `calque: “${shownGloss(e.compoundOf.modifierGloss)}” + “${shownGloss(e.compoundOf.headGloss)}”, coined c. ${m.year}${firstHere}`;
    if (m?.strategy === 'extension') return `the word for “${m.fromGloss}”, given this sense c. ${m.year}${firstHere}`;
    if (m?.strategy === 'internationalism') return `loan from Lastnu c. ${m.year}, beside the native word`;
    if (m?.strategy === 'loan') return `loan from Lastnu, the world language, c. ${m.year}${m.born ? `; Lastnu had it from ${model.byId.get(m.born)?.name ?? m.born}` : ''}`;
    // a faith's word from its sacred language, a tamed species' word, a word of the land (lexicon/faith.js, species.js, environment.js)
    if (e.faith) return `from ${model.byId.get(e.faith.sacred)?.name ?? e.faith.sacred}, the language of the ${e.faith.name} scriptures, c. ${yr(e.faith.year)}`;
    if (e.species && !e.loan) return e.species.how === 'native' ? `native: the ${e.species.kind} was first tamed by its speakers c. ${yr(e.species.year)}` : e.species.how === 'named' ? `named on its arrival c. ${yr(e.species.year)}` : `an old loan, from before the proto (the ${e.species.kind} reached it c. ${yr(e.species.year)})`;
    if (e.species && e.loan) return `loan from ${model.byId.get(e.loan.from)?.name ?? e.loan.from}, with the ${e.species.kind} itself${e.loan.year != null ? `, c. ${yr(e.loan.year)}` : ''}`;
    if (e.environment && !e.loan) return `a word of the land (${e.environment === 'dry' ? 'desert' : e.environment === 'coast' ? 'the sea coast' : e.environment === 'polar' ? 'the polar north' : e.environment})`;
    if (e.loan) return `loan from ${model.byId.get(e.loan.from)?.name ?? e.loan.from}${e.loan.learned ? ' (learned)' : ''}`;
    if (e.compoundOf?.incorporated) return `“${e.compoundOf.modifierGloss}” built into “${e.compoundOf.headGloss}” (noun incorporation)`;
    if (e.compoundOf?.numeral) return `built of its numbers: “${e.compoundOf.numeral}”${/twenty/.test(e.compoundOf.numeral) ? ', counting by twenties' : ''}`;
    if (e.compoundOf) return `compound of “${shownGloss(e.compoundOf.modifierGloss)}” + “${shownGloss(e.compoundOf.headGloss)}”`;
    if (e.derivedFrom) {
        // the base is an entry id (r0192, cmp:r0055+r0081): say the meaning it had, or that it is gone
        const base = state.entries?.find((x) => x.id === e.derivedFrom.base);
        return `made from ${base ? `“${shownGloss(base.gloss)}”` : 'an older word'} (${AFFIX[e.derivedFrom.affix] ?? 'with an ending added'})`;
    }
    const h = state.histories?.get(e.id);
    return h?.protoForm ? `inherited, from *${h.protoForm}` : 'inherited';
}

export function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model)).sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= langs.find((l) => l.died == null && !l.diverged)?.id;
    state.q ??= '';
    state.page ??= 0;

    el.innerHTML = `
      <div class="views-controls">
        <label>Language <input id="d-lang" list="d-langs" value="${esc(model.byId.get(state.lang)?.name ?? '')}"></label>
        <datalist id="d-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Search <input id="d-q" value="${esc(state.q)}" placeholder="meaning, spelling or IPA"></label>
        <button class="btn" id="d-csv">Download CSV</button>
        <button class="btn" id="d-print">Printable page</button>
      </div>
      <div id="d-out"><div class="hint">Deriving…</div></div>`;
    const lookup = (name) => langs.find((l) => l.name.toLowerCase() === String(name).trim().toLowerCase());
    el.querySelector('#d-lang').addEventListener('change', (e) => { const l = lookup(e.target.value); if (l) { state.lang = l.id; state.page = 0; render(el, ctx); } });
    el.querySelector('#d-q').addEventListener('input', (e) => { state.q = e.target.value; state.page = 0; fill(); });

    let rows = [];
    let script = null;   // the script the language wrote that year (use.js scriptOf), and its state
    let wstate = null;
    // a word in the script, drawn as the page shows it (write.js)
    const written = (r) => {
        try {
            const w = writeWord(script.stage, r.entry.form, r.entry.gloss, wstate.phonotactics, { domain: r.entry.domain });
            if (!w.length) return '';
            const vertical = script.stage.direction === 'ttb';
            return `<span style="display:inline-block;${vertical ? 'max-height:90px;overflow:hidden' : 'max-width:220px;overflow:hidden'}">${wordSvg(script.stage, w, vertical ? 16 : 20)}</span>`;
        } catch { return ''; }
    };
    const fill = () => {
        const out = el.querySelector('#d-out');
        const q = state.q.trim().toLowerCase();
        const hits = q ? rows.filter((r) => r.gloss.toLowerCase().includes(q) || r.spelling.toLowerCase().includes(q) || r.ipa.includes(q)) : rows;
        const pages = Math.max(1, Math.ceil(hits.length / PAGE));
        state.page = Math.min(state.page, pages - 1);
        const slice = hits.slice(state.page * PAGE, state.page * PAGE + PAGE);
        out.innerHTML = `<div class="hint">${hits.length} of ${rows.length} words${pages > 1 ? ` · page ${state.page + 1} of ${pages} <button class="linklike" id="d-prev">‹</button> <button class="linklike" id="d-next">›</button>` : ''}</div>
          <table class="views-table dict-table"><thead><tr><th>Word</th>${script ? `<th>${esc(script.stage.name.replace(/ script( in print)?$/, ''))}</th>` : ''}<th>IPA</th><th>Meaning</th><th>Part of speech</th><th>Origin</th></tr></thead><tbody>
          ${slice.map((r) => `<tr><td class="dc-w"><b>${esc(r.spelling)}</b></td>${script ? `<td class="dc-sc" style="color:var(--text)">${written(r)}</td>` : ''}<td class="ipa dc-ipa">/${esc(r.ipa)}/ ${sayButton(r.said ?? r.ipa)}</td><td class="dc-m">${esc(r.gloss)}${r.register ? ` <span class="hint">(${esc(r.register)})</span>` : ''}</td><td class="dc-pos">${esc(r.pos)}</td><td class="hint dc-or">${esc(r.origin)}</td></tr>`).join('')}
          </tbody></table>`;
        out.querySelector('#d-prev')?.addEventListener('click', () => { state.page = Math.max(0, state.page - 1); fill(); });
        out.querySelector('#d-next')?.addEventListener('click', () => { state.page += 1; fill(); });
    };

    setTimeout(() => {
        try {
            const project = projectFor(model, state.lang, presentYear);
            const st = project.stateOf(state.lang);
            const sys = st.paradigm?.categories?.classifiers;
            const byId = new Map(st.entries.map((e) => [e.id, e]));
            // the classifier a noun is counted with, where the language has them
            const counted = (e) => {
                const c = sys && e.pos === 'n' ? classifierOf(e, sys, byId) : null;
                if (c === 'SELF') return ', counted bare';
                const w = c ? classifierWord(st.entries, c) : null;
                return w ? `, counted with ${spellEntry(st, w) || w.ipa}` : '';
            };
            wstate = st;
            if (SCRIPTS) {
                const l = model.byId.get(state.lang);
                const year = Math.min(presentYear ?? 1765, model.diedOf?.(l) ?? presentYear ?? 1765);
                script = scriptOf(SCRIPTS, state.lang, year, (x) => model.byId.get(x)?.parentId, st);
            } else loadScripts().then((d) => { if (d && !SCRIPTS) { SCRIPTS = d; if (el.isConnected) render(el, ctx); } });
            rows = st.entries.filter((e) => !e.retired && (!e.paradigm || e.classifier || e.article || e.mood || e.evidential) && e.form?.length).map((e) => ({
                entry: e,
                spelling: spellEntry(st, e) || e.ipa,
                ipa: e.ipa,
                said: withStress(st, e.ipa),
                gloss: shownGloss(e.gloss),
                // a noun's gender, where agreement still shows it
                pos: `${POS[e.pos] || e.pos || ''}${e.gender && (st.paradigm?.categories?.genders || []).includes(e.gender) ? ` (${GENDER_LABELS[e.gender] ?? e.gender})` : ''}${counted(e)}`,
                register: e.register && e.register !== 'neutral' ? e.register : '',
                origin: originOf(e, st, model),
            })).sort((a, b) => a.gloss.localeCompare(b.gloss));
            fill();
        } catch (err) {
            el.querySelector('#d-out').innerHTML = `<div class="views-empty">Could not derive this language: ${esc(err.message)}</div>`;
        }
    }, 30);

    const name = () => model.byId.get(state.lang)?.name ?? 'language';
    /**
     * A word as text in the script's font (data/fonts, scripts/build-fonts.js):
     * each sign's code point, its capital's, its vowel mark's, so a CSV opened
     * where the font is installed shows the words in the script. The joined
     * forms come from the font itself (its init, medi and fina). Only the
     * modern faces have fonts.
     */
    const fontText = async () => {
        if (!script) return null;
        let index;
        try { index = await (await fetch('data/fonts/index.json', { cache: 'no-store' })).json(); } catch { return null; }
        const f = index.fonts.find((x) => x.stage === script.stage.id && !x.hand);
        if (!f) return null;
        const cps = new Map();
        for (const m of f.map) {
            const k = /^(sign|cap)_.*_(\d+)$/.exec(m.name);
            if (k) cps.set(`${k[1]}:${k[2]}`, m.cp);
            else if (m.kind === 'mark' && m.value?.mark) cps.set(`mark:${m.value.mark}`, m.cp);
        }
        const at = new Map(script.stage.signs.map((x, i) => [x, i]));
        return {
            family: f.family,
            of: (r) => {
                let w = [];
                try { w = writeWord(script.stage, r.entry.form, r.entry.gloss, wstate.phonotactics, { domain: r.entry.domain }); } catch { return ''; }
                return w.map((x) => {
                    const cp = cps.get(`${x.capital ? 'cap' : 'sign'}:${at.get(x.sign)}`) ?? cps.get(`sign:${at.get(x.sign)}`);
                    const mk = x.mark ? cps.get(`mark:${x.mark}`) : null;
                    return `${cp ? String.fromCodePoint(cp) : ''}${mk ? String.fromCodePoint(mk) : ''}`;
                }).join('');
            },
        };
    };
    el.querySelector('#d-csv').addEventListener('click', async () => {
        const q = (s) => `"${String(s).replace(/"/g, '""')}"`;
        const ft = await fontText();
        const head = `word,${ft ? `${q(`in script (font: ${ft.family})`)},` : ''}ipa,meaning,part of speech,register,origin`;
        const csv = [head, ...rows.map((r) => [r.spelling, ...(ft ? [ft.of(r)] : []), r.ipa, r.gloss, r.pos, r.register, r.origin].map(q).join(','))].join('\n');
        const a = document.createElement('a');
        a.href = URL.createObjectURL(new Blob([`﻿${csv}`], { type: 'text/csv;charset=utf-8' }));
        a.download = `${name().replace(/[^\p{L}\p{N}]+/gu, '-')}-dictionary.csv`;
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 2000);
    });
    el.querySelector('#d-print').addEventListener('click', () => {
        const w = window.open('', '_blank');
        if (!w) return;
        // every word in the script too, as the table on screen has it (the page is printed on white, so the signs are black)
        const sc = script ? `<th>${esc(script.stage.name.replace(/ script( in print)?$/, ''))}</th>` : '';
        w.document.write(`<!doctype html><meta charset="utf-8"><title>${esc(name())} dictionary</title>
          <style>body{font:12px Georgia,serif;margin:2em;color:#111}h1{font-size:20px}table{border-collapse:collapse;width:100%}td,th{border-bottom:1px solid #ccc;padding:2px 6px;text-align:left;vertical-align:top}.i{font-family:sans-serif;color:#555}td span{color:#111 !important}svg{fill:currentColor}</style>
          <h1>${esc(name())}: dictionary</h1>${script ? `<p class="i">Written in the ${esc(script.stage.name)}.</p>` : ''}<table><tr><th>Word</th>${sc}<th>IPA</th><th>Meaning</th><th>Part of speech</th><th>Origin</th></tr>
          ${rows.map((r) => `<tr><td><b>${esc(r.spelling)}</b></td>${script ? `<td>${written(r)}</td>` : ''}<td class="i">/${esc(r.ipa)}/</td><td>${esc(r.gloss)}</td><td>${esc(r.pos)}</td><td class="i">${esc(r.origin)}</td></tr>`).join('')}</table>`);
        w.document.close();
        w.focus();
        w.print();
    });
}
