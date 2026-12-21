/**
 * Word biography: one word's journey from the proto-language to today (the
 * scope list of 13 Oct 2026: "one word's journey as an animated timeline:
 * each sound change, date and rule, from the proto to today, with its
 * cognates branching off. The derivation data already exists; this makes it
 * watchable").
 *
 * The word's own history (every rule that changed it, with its year,
 * js/engine/lexicon/etymology.js) laid on the line's timeline; drag the year
 * or play, and the word is shown as it was said then, written in whatever
 * script its speakers used that year. Where a sister branch split off the
 * line, the same word in that branch's living languages today.
 */

import { esc } from '../views.js';
import { projectFor, configFor } from '../lang-project.js';
import { shownGloss } from '../engine/lexicon/relabel.js';
import { parseWord } from '../engine/features.js';
import { loadScripts, scriptOf, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { writeWord } from '../engine/script/write.js';
import { writingSvg, playWriting } from './watch-writing.js';
import { spellEntry } from '../engine/phonology/romanise.js';

let SCRIPTS = null;
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);

export function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    const living = model.languages
        .filter((l) => l.died == null && !l.diverged && !l.generated && configFor(model.familyRootOf.get(l.id), model) && !model.languages.some((x) => x.parentId === l.id && x.relation === 'stage'))
        .sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : living[0]?.id;
    state.gloss ??= 'water';
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Language <input id="wb-lang" list="wb-langs" value="${esc(lang?.name ?? '')}"></label>
        <datalist id="wb-langs">${living.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Meaning <input id="wb-gloss" list="wb-glosses" value="${esc(state.gloss)}" style="width:140px"></label>
        <datalist id="wb-glosses"></datalist>
        <span class="hint">One word from the proto-language to today: every sound change on the way, with its year, and the word written as each age wrote it.</span>
      </div>
      <div id="wb-out"><div class="hint">Deriving…</div></div>`;
    el.querySelector('#wb-lang').addEventListener('change', (e) => {
        const l = living.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase());
        if (l) { state.lang = l.id; state.wy = null; render(el, ctx); }
    });
    el.querySelector('#wb-gloss').addEventListener('change', (e) => { state.gloss = e.target.value.trim(); state.wy = null; render(el, ctx); });
    if (!lang) return;
    // the scripts first, so the page is drawn once (a redraw would lose a branch already asked for)
    if (!SCRIPTS) { loadScripts().then((d) => { SCRIPTS = d || { stages: [] }; if (el.isConnected) render(el, ctx); }); return; }
    setTimeout(() => {
        const out = el.querySelector('#wb-out');
        try { biography(out, el, ctx, lang); } catch (err) { out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`; console.error(err); }
    }, 20);
}

function biography(out, el, ctx, lang) {
    const { model, presentYear, state } = ctx;
    const project = projectFor(model, lang.id, presentYear);
    const st = project.stateOf(lang.id);
    const live = st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
    el.querySelector('#wb-glosses').innerHTML = [...new Set(live.filter((e) => e.core).map((e) => e.gloss))].sort().map((g) => `<option value="${esc(g)}">`).join('');
    const entry = live.find((e) => e.gloss === state.gloss && e.core) || live.find((e) => e.gloss === state.gloss);
    if (!entry) { out.innerHTML = `<div class="views-empty">${esc(lang.name)} has no word for "${esc(state.gloss)}".</div>`; return; }
    const history = st.histories.get(entry.id);

    // the line, oldest first, and where in it the word began (a loan or a new word begins later)
    const line = [];
    for (let n = lang; n; n = n.parentId ? model.byId.get(n.parentId) : null) line.unshift(n);
    const startNode = model.byId.get(history?.protoStage) ?? line[0];
    // to the language's end: 1765 for a living one, the year an older stage handed over or died
    const t0 = entry.loan?.year ?? startNode.born ?? line[0].born, t1 = Math.min(presentYear ?? 1765, model.diedOf?.(lang) ?? model.languages.find((x) => x.parentId === lang.id && x.relation === 'stage')?.born ?? presentYear ?? 1765);
    const steps = (history?.steps || []).filter((s) => s.applied).map((s) => ({ ...s, year: s.year ?? t0 }));
    const formAt = (y) => { let f = history?.protoForm ?? entry.ipa; for (const s of steps) if (s.year <= y) f = s.to; return f; };
    const nodeAt = (y) => [...line].reverse().find((n) => (n.born ?? -Infinity) <= y) ?? line[0];

    // the sister branches that split off the line, and the same word in their living languages today
    const onLine = new Set(line.map((n) => n.id));
    const leaves = (id) => {
        const kids = model.languages.filter((x) => x.parentId === id && !x.generated);
        if (!kids.length) { const n = model.byId.get(id); return n && n.died == null && !n.diverged ? [n] : []; }
        return kids.flatMap((k) => leaves(k.id));
    };
    // (only the splits here: each branch's languages are derived when asked for, a few seconds each)
    const branches = [];
    // only from where the word began: a branch off an older stage never had it
    for (const n of line.slice(Math.max(0, line.indexOf(startNode)))) {
        for (const k of model.languages.filter((x) => x.parentId === n.id && !onLine.has(x.id) && !x.generated)) {
            // (an older stage's own successor is the language going on, and a branch after its end is not on its timeline)
            if ((k.born ?? 0) < t0 || (k.born ?? 0) > t1 || (n.id === lang.id && k.relation === 'stage')) continue;
            const ls = leaves(k.id);
            if (ls.length) branches.push({ year: k.born, from: n, branch: k, leaves: ls });
        }
    }
    branches.sort((a, b) => a.year - b.year);
    const cognatesOf = (b) => b.leaves.slice(0, 6).map((leaf) => {
        let s; try { s = project.stateOf(leaf.id); } catch { return null; }
        const e = s?.entries.find((x) => x.id === entry.id && !x.retired);
        return e ? { leaf, ipa: e.ipa, spelling: spellEntry(s, e), gloss: e.gloss } : { leaf, lost: true };
    }).filter(Boolean);
    const cognateHtml = (cs) => cs.map((c) => (c.lost ? `<span class="hint">${esc(c.leaf.name)}: lost the word</span>` : `<span><b>${esc(c.spelling)}</b> <span class="ipa">/${esc(c.ipa)}/</span> <small class="hint">${esc(c.leaf.name)}${c.gloss !== entry.gloss ? `, now “${esc(shownGloss(c.gloss))}”` : ''}</small></span>`)).join(' · ');

    // the word as written in the year: the script the language of the time used (use.js), the word as then said
    const writtenAt = (y) => {
        if (!SCRIPTS?.stages?.length) return '';
        const n = nodeAt(y);
        let sc = null;
        // the script as that age's language had fitted it to its sounds (adapt.js)
        let nst = null; try { nst = project.stateOf(n.id); } catch { nst = null; }
        try { sc = scriptOf(SCRIPTS, n.id, y, (x) => model.byId.get(x)?.parentId, nst); } catch { sc = null; }
        if (!sc) return '<div class="hint">not yet written</div>';
        try {
            const w = writeWord(sc.stage, parseWord(formAt(y)), entry.gloss, st.phonotactics, { domain: entry.domain });
            return w.length ? `<div class="wb-script" title="click to watch it written">${writingSvg(sc.stage, w, 56)}</div><div class="hint">${esc(sc.stage.name)} · click the word to watch it written</div>` : '';
        } catch { return ''; }
    };

    if (state.wfor !== `${lang.id}|${entry.id}`) { state.wy = t0; state.wfor = `${lang.id}|${entry.id}`; }
    state.wy = Math.max(t0, Math.min(t1, state.wy ?? t0));
    const W = 980, X = (y) => 20 + ((y - t0) / Math.max(1, t1 - t0)) * (W - 40);
    const bands = line.filter((n, i) => (line[i + 1]?.born ?? t1) > t0).map((n, i, arr) => {
        const a = Math.max(t0, n.born ?? t0), b = Math.min(t1, line[line.indexOf(n) + 1]?.born ?? t1);
        return `<rect x="${X(a).toFixed(1)}" y="60" width="${Math.max(1, X(b) - X(a)).toFixed(1)}" height="16" class="sn-stage${i % 2 ? ' alt' : ''}"><title>${esc(`${n.name}: ${yr(a)} to ${yr(b)}`)}</title></rect>${X(b) - X(a) > 70 ? `<text x="${((X(a) + X(b)) / 2).toFixed(1)}" y="72" class="sn-stage-t" text-anchor="middle">${esc(n.name)}</text>` : ''}`;
    }).join('');
    const ticks = steps.map((s, i) => `<circle cx="${X(s.year).toFixed(1)}" cy="${48 - (i % 3) * 12}" r="4" class="wb-tick" data-y="${s.year}"><title>${esc(`c. ${yr(s.year)}: ${s.from} › ${s.to}, ${s.label}`)}</title></circle>`).join('');
    const splits = branches.map((b) => `<line x1="${X(b.year).toFixed(1)}" x2="${X(b.year).toFixed(1)}" y1="78" y2="92" class="wb-split"><title>${esc(`${b.branch.name} splits off, ${yr(b.year)}`)}</title></line>`).join('');

    out.innerHTML = `<div class="wb-head"><b>${esc(spellEntry(st, entry))}</b> <span class="ipa">/${esc(entry.ipa)}/</span> “${esc(shownGloss(entry.gloss))}” in ${esc(lang.name)}
        <span class="hint">${steps.length} change${steps.length === 1 ? '' : 's'} since *${esc(history?.protoForm ?? entry.ipa)} (${esc(startNode.name)}, ${yr(t0)})${entry.loan ? `; borrowed from ${esc(model.byId.get(entry.loan.from)?.name ?? entry.loan.from)}` : ''}</span></div>
      <div class="views-controls"><button class="btn" id="wb-play">Play</button>
        <input type="range" id="wb-slider" min="${t0}" max="${t1}" step="1" value="${state.wy}" style="width:520px"><span id="wb-year"></span></div>
      <div class="wb-now"><div id="wb-written"></div><div><div class="wb-form"><span id="wb-form"></span> <button type="button" class="say" id="wb-say" data-say="" title="Hear it as it was then said">▶</button></div><div id="wb-said" class="hint"></div></div></div>
      <svg class="sn-time wb-time" viewBox="0 0 ${W} 100">${bands}${ticks}${splits}<line id="wb-cursor" x1="0" x2="0" y1="22" y2="92" class="wb-cursor"/>
        <text x="20" y="98" class="axis">${yr(t0)}</text><text x="${W - 20}" y="98" class="axis" text-anchor="end">${yr(t1)}</text></svg>
      <div class="wb-cols"><div><h4 class="ty-head">Every change</h4><ol class="etym-steps" id="wb-steps">${steps.map((s, i) => `<li data-i="${i}"><span class="etym-form">${esc(s.from)} › ${esc(s.to)}</span> <span class="etym-rule">${esc(s.label)}</span> <span class="hint">c. ${yr(s.year)}, ${esc(nodeAt(s.year).name)}</span></li>`).join('') || '<li class="hint">No sound change has touched it.</li>'}</ol></div>
        <div><h4 class="ty-head">Where the branches went</h4>${branches.length ? branches.map((b, i) => `<div class="wb-branch"><span class="hint">${yr(b.year)}: ${esc(b.branch.name)} splits off ${esc(b.from.name)} (${b.leaves.length} living)</span><br><span data-cog="${i}"><button class="linklike" data-find="${i}">the word in ${b.leaves.length === 1 ? esc(b.leaves[0].name) : `its languages${b.leaves.length > 6 ? ' (six of them)' : ''}`}</button></span></div>`).join('') : '<div class="hint">No branch split off the line while the word was in it.</div>'}</div></div>`;

    const slider = out.querySelector('#wb-slider');
    let last = null;
    const frame = () => {
        const y = Math.round(state.wy);
        out.querySelector('#wb-year').textContent = `${yr(y)} · ${nodeAt(y).name}`;
        out.querySelector('#wb-cursor').setAttribute('x1', X(y).toFixed(1));
        out.querySelector('#wb-cursor').setAttribute('x2', X(y).toFixed(1));
        const f = formAt(y);
        if (f === last) return;
        last = f;
        out.querySelector('#wb-form').textContent = `/${f}/`;
        out.querySelector('#wb-say').setAttribute('data-say', f);
        const done = steps.filter((s) => s.year <= y);
        out.querySelector('#wb-said').textContent = done.length ? `after ${done.at(-1).label}, c. ${yr(done.at(-1).year)}` : 'as first said';
        out.querySelector('#wb-written').innerHTML = writtenAt(y);
        out.querySelectorAll('#wb-steps li[data-i]').forEach((li) => li.classList.toggle('on', +li.dataset.i < done.length));
    };
    slider.addEventListener('input', () => { state.wy = +slider.value; frame(); });
    // the word in the script of the year, written stroke by stroke when clicked
    out.querySelector('#wb-written').addEventListener('click', (e) => { const svg = e.currentTarget.querySelector('svg.ws'); if (svg) playWriting(svg); });
    out.querySelectorAll('[data-find]').forEach((btn) => btn.addEventListener('click', () => {
        const slot = out.querySelector(`[data-cog="${btn.dataset.find}"]`);
        slot.innerHTML = '<span class="hint">Deriving…</span>';
        setTimeout(() => { try { slot.innerHTML = cognateHtml(cognatesOf(branches[+btn.dataset.find])) || '<span class="hint">none</span>'; } catch (err) { slot.textContent = err.message; } }, 20);
    }));
    out.querySelector('.wb-time').addEventListener('click', (e) => { const c = e.target.closest('[data-y]'); if (c) { state.wy = +c.dataset.y; slider.value = state.wy; frame(); } });
    let raf = null, playing = false;
    out.querySelector('#wb-play').addEventListener('click', (e) => {
        playing = !playing;
        e.target.textContent = playing ? 'Pause' : 'Play';
        if (!playing) { if (raf) cancelAnimationFrame(raf); return; }
        const began = performance.now(), from = state.wy >= t1 ? t0 : state.wy;
        const step = (now) => {
            if (!playing || !out.isConnected) return;
            state.wy = Math.min(t1, from + ((now - began) / 14000) * (t1 - t0));
            slider.value = state.wy;
            frame();
            if (state.wy >= t1) { playing = false; e.target.textContent = 'Play'; return; }
            raf = requestAnimationFrame(step);
        };
        raf = requestAnimationFrame(step);
    });
    frame();
}
