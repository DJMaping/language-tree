/**
 * Sounds: a language's consonants and vowels laid out as the IPA charts lay
 * them out, side by side with a second language if wanted; the line's
 * sound changes on a timeline from the proto-language down, each with words
 * before and after; and its vowels moving on the chart through time, so a
 * chain shift is seen as one (the roadmap's vowel-space animation).
 */

import { esc } from '../views.js';
import { projectFor, stateAtYear } from '../lang-project.js';
import { applyRule } from '../engine/soundchange/rule.js';

const PLACES = ['bilabial', 'labiodental', 'dental', 'alveolar', 'postalveolar', 'retroflex', 'alveolopalatal', 'palatal', 'velar', 'labiovelar', 'uvular', 'pharyngeal', 'glottal'];
const PLACE_LABEL = { alveolopalatal: 'alveolo-palatal', labiovelar: 'labial-velar' };
const MANNERS = [['stop', 'Plosive'], ['affricate', 'Affricate'], ['nasal', 'Nasal'], ['trill', 'Trill'], ['tap', 'Tap or flap'], ['fricative', 'Fricative'], ['lfricative', 'Lateral fricative'], ['approximant', 'Approximant'], ['lapproximant', 'Lateral approximant']];
const HEIGHTS = ['Close', 'Close-mid', 'Mid', 'Open-mid', 'Open'];
const lab = (y) => (y >= 0 ? `${y} AFA` : `${-y} BFA`);

function derive(ctx, id) {
    const project = projectFor(ctx.model, id, ctx.presentYear);
    if (!project) throw new Error(`${ctx.model.byId.get(id)?.name ?? id}: this family has no engine configuration.`);
    return { project, state: project.stateOf(id) };
}

export async function render(el, ctx) {
    const { model, state } = ctx;
    state.a ??= model.languages.find((l) => l.name === 'Ukhdari')?.id ?? model.languages[0].id;
    state.tab ??= 'charts';
    // a name alone, its id added only where two languages share the name
    const shared = new Set(model.languages.map((l) => l.name).filter((n, i, a) => a.indexOf(n) !== i));
    const shown = (l) => (shared.has(l.name) ? `${l.name} (${l.id})` : l.name);
    const names = model.languages.map(shown);
    const val = (id) => (id && model.byId.get(id) ? shown(model.byId.get(id)) : '');
    el.innerHTML = `
      <div class="views-controls">
        <label>Language <input list="sn-langs" id="sn-a" value="${esc(val(state.a))}" style="width:230px"></label>
        <label>compare with <input list="sn-langs" id="sn-b" value="${esc(val(state.b))}" placeholder="(optional)" style="width:230px"></label>
        <datalist id="sn-langs">${names.map((n) => `<option value="${esc(n)}">`).join('')}</datalist>
        <button class="views-tab${state.tab === 'charts' ? ' on' : ''}" data-tab="charts">IPA charts</button>
        <button class="views-tab${state.tab === 'changes' ? ' on' : ''}" data-tab="changes">Sound changes through time</button>
        <button class="views-tab${state.tab === 'vowels' ? ' on' : ''}" data-tab="vowels">Vowels through time</button>
      </div>
      <div id="sn-body"><div class="hint">Working out the sounds…</div></div>`;
    const pickId = (v) => model.languages.find((l) => shown(l) === v.trim())?.id ?? null;
    el.querySelector('#sn-a').addEventListener('change', (e) => { const id = pickId(e.target.value); if (id) { state.a = id; render(el, ctx); } });
    el.querySelector('#sn-b').addEventListener('change', (e) => { state.b = pickId(e.target.value); render(el, ctx); });
    el.querySelectorAll('[data-tab]').forEach((b) => b.addEventListener('click', () => { state.tab = b.dataset.tab; render(el, ctx); }));
    await new Promise((r) => setTimeout(r, 20));
    const body = el.querySelector('#sn-body');
    try {
        if (state.tab === 'charts') charts(body, ctx);
        else if (state.tab === 'vowels') vowels(body, ctx);
        else changes(body, ctx);
    } catch (e) {
        body.innerHTML = `<div class="views-empty">${esc(e.message)}</div>`;
        console.error(e);
    }
}

/**
 * The marginal consonants: in fewer than 1 word in 200 and at most two of the
 * basic ones, mostly from loans and learned words. A grammar brackets these
 * and leaves them out of its count, as English grammars treat the x of "loch".
 */
function marginalSounds(st) {
    const words = st.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
    const seen = new Map();
    for (const e of words) {
        for (const ipa of new Set(e.form.map((p) => p.ipa))) {
            const n = seen.get(ipa) ?? { all: 0, core: 0 };
            n.all += 1;
            if (e.core) n.core += 1;
            seen.set(ipa, n);
        }
    }
    return new Set(st.inventory.consonants.map((c) => c.ipa).filter((ipa) => {
        const n = seen.get(ipa) ?? { all: 0, core: 0 };
        return n.all < words.length * 0.005 && n.core <= 2;
    }));
}

// --- the IPA charts ------------------------------------------------------------------

function charts(body, ctx) {
    const { model, state } = ctx;
    const A = derive(ctx, state.a).state;
    const B = state.b ? derive(ctx, state.b).state : null;
    const nameA = model.byId.get(state.a)?.name, nameB = B ? model.byId.get(state.b)?.name : null;
    const inB = new Set(B ? [...B.inventory.consonants, ...B.inventory.vowels].map((s) => s.ipa) : []);
    const inA = new Set([...A.inventory.consonants, ...A.inventory.vowels].map((s) => s.ipa));
    const cls = (ipa, owner) => (!B ? '' : owner === 'a' ? (inB.has(ipa) ? 'both' : 'onlya') : (inA.has(ipa) ? 'both' : 'onlyb'));

    const cons = [];
    for (const s of A.inventory.consonants) cons.push({ s, owner: 'a' });
    if (B) for (const s of B.inventory.consonants) if (!inA.has(s.ipa)) cons.push({ s, owner: 'b' });
    const mannerOf = (f) => (f.lateral && f.manner === 'fricative' ? 'lfricative' : f.lateral && f.manner === 'approximant' ? 'lapproximant' : f.manner);
    const usedPlaces = PLACES.filter((p) => cons.some(({ s }) => s.f.place === p));
    const usedManners = MANNERS.filter(([m]) => cons.some(({ s }) => mannerOf(s.f) === m));
    const rare = { a: marginalSounds(A), b: B ? marginalSounds(B) : new Set() };
    const shown = (s, owner) => (rare[owner].has(s.ipa) ? `(${esc(s.ipa)})` : esc(s.ipa));
    const cell = (place, manner, voiced) => cons
        .filter(({ s }) => s.f.place === place && mannerOf(s.f) === manner && !!s.f.voice === voiced)
        .map(({ s, owner }) => `<span class="ph ${cls(s.ipa, owner)}" title="${esc(describe(s))}${rare[owner].has(s.ipa) ? ', marginal: in very few words' : ''}">${shown(s, owner)}</span>`).join(' ');
    const consTable = `<table class="ipa-c"><tr><th></th>${usedPlaces.map((p) => `<th colspan="2">${esc(PLACE_LABEL[p] ?? p)}</th>`).join('')}</tr>
      ${usedManners.map(([m, label]) => `<tr><th>${label}</th>${usedPlaces.map((p) => `<td class="vl">${cell(p, m, false)}</td><td class="vd">${cell(p, m, true)}</td>`).join('')}</tr>`).join('')}</table>`;

    // vowels on the trapezoid
    const vow = [];
    for (const s of A.inventory.vowels) vow.push({ s, owner: 'a' });
    if (B) for (const s of B.inventory.vowels) if (!inA.has(s.ipa)) vow.push({ s, owner: 'b' });
    const Wv = 420, Hv = 300, pad = 40;
    const pos = (f) => {
        const t = ((f.height ?? 3) - 1) / 4;                 // 0 close .. 1 open
        const left = pad + t * 110, right = Wv - pad;          // the chart's slanted front edge
        const x = left + (((f.back ?? 2) - 1) / 2) * (right - left);
        return [x + (f.round ? 14 : -14), pad + t * (Hv - 2 * pad)];
    };
    const placed = new Map();
    const glyphs = vow.map(({ s, owner }) => {
        let [x, y] = pos(s.f);
        const k = `${Math.round(x)}|${Math.round(y)}`;
        const n = placed.get(k) || 0;
        placed.set(k, n + 1);
        x += n * 15;
        return `<text x="${x.toFixed(0)}" y="${(y + 6).toFixed(0)}" class="ph ${cls(s.ipa, owner)}" text-anchor="middle"><title>${esc(describe(s))}</title>${esc(s.ipa)}</text>`;
    }).join('');
    const tl = [pad, pad], tr = [Wv - pad, pad], br = [Wv - pad, Hv - pad], bl = [pad + 110, Hv - pad];
    const vowelSvg = `<svg class="ipa-v" viewBox="0 0 ${Wv} ${Hv}">
      <polygon points="${[tl, tr, br, bl].map((p) => p.join(',')).join(' ')}" class="trap"/>
      ${[1, 2, 3].map((i) => { const t = i / 4; const l = pad + t * 110; return `<line x1="${l}" x2="${Wv - pad}" y1="${pad + t * (Hv - 2 * pad)}" y2="${pad + t * (Hv - 2 * pad)}" class="grid"/>`; }).join('')}
      <line x1="${(pad + Wv - pad) / 2}" y1="${pad}" x2="${(pad + 110 + Wv - pad) / 2}" y2="${Hv - pad}" class="grid"/>
      ${HEIGHTS.map((h, i) => `<text x="4" y="${pad + (i / 4) * (Hv - 2 * pad) + 4}" class="axis">${h}</text>`).join('')}
      <text x="${pad}" y="20" class="axis">Front</text><text x="${Wv / 2}" y="20" class="axis" text-anchor="middle">Central</text><text x="${Wv - pad}" y="20" class="axis" text-anchor="end">Back</text>
      ${glyphs}</svg>`;

    const tones = (st) => [...new Set(st.inventory.vowels.map((v) => v.f.tone).filter((t) => t != null && t !== 0))].length;
    const counted = (st, marginal) => `${st.inventory.consonants.length - marginal.size} consonants${marginal.size ? ` (and ${marginal.size} marginal)` : ''}`;
    const stats = (st, name) => `<div class="kv"><b>${esc(name)}:</b> ${counted(st, st === A ? rare.a : rare.b)}, ${new Set(st.inventory.vowels.map((v) => `${v.f.height}|${v.f.back}|${v.f.round}`)).size} vowel qualities (${st.inventory.vowels.length} vowels with length, nasality and tone), ${tones(st) ? `${tones(st) + 1} tones` : 'no tone'}; word order ${esc(st.syntax?.order ?? '?')}</div>`;
    body.innerHTML = `
      ${stats(A, nameA)}${B ? stats(B, nameB) : ''}
      ${B ? `<div class="hint"><span class="ph onlya">blue</span> only in ${esc(nameA)}, <span class="ph onlyb">orange</span> only in ${esc(nameB)}, plain in both.</div>` : ''}
      <h4 class="ty-head">Consonants <span class="hint">voiceless left, voiced right in each column; (bracketed) sounds are in very few words; hover for a description</span></h4>
      ${consTable}
      <h4 class="ty-head">Vowels <span class="hint">unrounded left of each point, rounded right</span></h4>
      ${vowelSvg}`;
}

function describe(s) {
    const f = s.f;
    if (s.type === 'V') {
        return [HEIGHTS[(f.height ?? 3) - 1]?.toLowerCase(), ['front', 'central', 'back'][(f.back ?? 2) - 1], f.round ? 'rounded' : 'unrounded', f.nasal && 'nasal', f.long && 'long', f.tone ? `tone ${f.tone}` : null].filter(Boolean).join(' ') + ' vowel';
    }
    return [f.voice ? 'voiced' : 'voiceless', f.aspirated && 'aspirated', f.glottalised && 'ejective/glottalised', f.palatalised && 'palatalised', f.labialised && 'labialised', f.long && 'long', PLACE_LABEL[f.place] ?? f.place, f.lateral && 'lateral', f.manner].filter(Boolean).join(' ');
}

// --- sound changes through time ---------------------------------------------------------

function changes(body, ctx) {
    const { model, state, presentYear } = ctx;
    const { project } = derive(ctx, state.a);
    const line = [];
    for (let n = model.byId.get(state.a); n; n = n.parentId ? model.byId.get(n.parentId) : null) line.unshift(n);
    const t0 = line[0].born ?? 0, t1 = model.byId.get(state.a).died ?? presentYear;
    const events = [];
    for (const node of line) {
        let cs, st;
        try { cs = project.changeSetOf ? project.changeSetOf(node.id) : null; st = project.stateOf(node.id); cs ??= st.changeSet; } catch { continue; }
        if (!cs?.rules?.length) continue;
        // examples: run the stage's rules over its founding words
        let founding = null;
        try { founding = project.foundingOf(node.id); } catch { /* the root has none */ }
        const sample = (founding?.entries || []).filter((e) => e.core && e.form?.length).slice(0, 160).map((e) => ({ gloss: e.gloss, cur: e.form }));
        for (const r of cs.rules) {
            const ex = [];
            for (const w of sample) {
                let res;
                try { res = applyRule(w.cur, r, { phonotactics: founding?.phonotactics }); } catch { res = null; }
                if (res?.applied) {
                    if (ex.length < 4) ex.push(`${w.gloss}: ${w.cur.map((s) => s.ipa).join('')} → ${res.segments.map((s) => s.ipa).join('')}`);
                    w.cur = res.segments;
                }
            }
            events.push({ stage: node, r, n: st?.stats?.byRule?.get(r.id), ex });
        }
    }
    events.sort((a, b) => (a.r.year ?? 0) - (b.r.year ?? 0));
    const cats = [...new Set(events.map((e) => e.r.category || 'other'))];
    const hue = (c) => (cats.indexOf(c) * 360) / Math.max(1, cats.length);
    const W = 980, H = 120, L = 20, R = 20;
    const X = (y) => L + ((y - t0) / (t1 - t0 || 1)) * (W - L - R);
    const bands = line.map((s, i) => {
        const a = Math.max(t0, s.born ?? t0), b = i + 1 < line.length ? line[i + 1].born ?? t1 : t1;
        return `<rect x="${X(a)}" y="78" width="${Math.max(1, X(b) - X(a))}" height="16" class="sn-stage${i % 2 ? ' alt' : ''}"><title>${esc(`${s.name}: ${lab(a)}–${lab(b)}`)}</title></rect>${X(b) - X(a) > 60 ? `<text x="${(X(a) + X(b)) / 2}" y="90" class="sn-stage-t" text-anchor="middle">${esc(s.name)}</text>` : ''}`;
    }).join('');
    const ticks = events.map((e, i) => `<line x1="${X(e.r.year ?? t0)}" x2="${X(e.r.year ?? t0)}" y1="${70 - (i % 4) * 14}" y2="76" style="stroke:hsl(${hue(e.r.category || 'other')} 55% 45%)" class="sn-tick"/><circle cx="${X(e.r.year ?? t0)}" cy="${70 - (i % 4) * 14}" r="4" style="fill:hsl(${hue(e.r.category || 'other')} 55% 50%)" data-i="${i}"><title>${esc(`c. ${lab(e.r.year)}: ${e.r.label}`)}</title></circle>`).join('');
    body.innerHTML = `
      <div class="hint">${events.length} sound changes on the line from ${esc(line[0].name)} to ${esc(line.at(-1).name)}. Colour = kind of change (${cats.map((c) => `<span style="color:hsl(${hue(c)} 55% 40%)">${esc(c)}</span>`).join(', ')}). Click a dot to jump to it.</div>
      <svg class="sn-time" viewBox="0 0 ${W} ${H}">${bands}${ticks}
        <text x="${L}" y="112" class="axis">${lab(t0)}</text><text x="${W - R}" y="112" class="axis" text-anchor="end">${lab(t1)}</text></svg>
      <div class="sn-list">${events.map((e, i) => `<div class="chg" id="sn-${i}">
        <div class="chg-head"><span class="chg-year">c. ${lab(e.r.year)}</span> <span class="chg-label">${esc(e.r.label)}</span>
          <span class="hint">${esc(e.stage.name)}${e.n != null ? `, ${e.n} word${e.n === 1 ? '' : 's'}` : ''}</span></div>
        ${e.ex.length ? `<div class="sn-ex">${e.ex.map((x) => `<span>${esc(x)}</span>`).join('')}</div>` : ''}
        ${e.r.analogue ? `<div class="chg-cf">cf. ${esc(e.r.analogue)}</div>` : ''}
      </div>`).join('')}</div>`;
    body.querySelector('.sn-time').addEventListener('click', (e) => {
        const c = e.target.closest('[data-i]');
        if (c) body.querySelector(`#sn-${c.dataset.i}`)?.scrollIntoView({ behavior: 'smooth', block: 'center' });
    });
}

// --- vowels through time ----------------------------------------------------------------

/**
 * The vowels of every stage on the line, on the chart, and where each went
 * (the roadmap: "scrub the timeline, and a chain shift becomes visible
 * motion"). Where a vowel went is read off the words: every word two stages
 * share, its vowels paired in order where it kept as many, counted. A vowel
 * moves to what it most often became, and splits where another outcome took
 * a quarter or more of its words. Height, backness and rounding only: length,
 * nasality and tone are drawn as the same vowel.
 */
const quality = (v) => `${v.f.height}|${v.f.back}|${v.f.round ? 1 : 0}`;
const qf = (q) => { const [h, b, r] = q.split('|').map(Number); return { height: h, back: b, round: !!r }; };
const VW = 420, VH = 300, VPAD = 40;
function vowelPos(f) {
    const t = ((f.height ?? 3) - 1) / 4;
    const left = VPAD + t * 110, right = VW - VPAD;
    const x = left + (((f.back ?? 2) - 1) / 2) * (right - left);
    return [x + (f.round ? 14 : -14), VPAD + t * (VH - 2 * VPAD)];
}

function vowelLine(ctx) {
    const { model, state, presentYear } = ctx;
    const { project } = derive(ctx, state.a);
    const line = [];
    for (let n = model.byId.get(state.a); n; n = n.parentId ? model.byId.get(n.parentId) : null) line.unshift(n);
    /**
     * The line as it stood each time it changed hands: every language at its
     * own beginning (a branch is its mother as she was the year it split off,
     * mid-way through her life, not at her end), then the last at its end.
     */
    const last = line.at(-1);
    const end = Math.min(presentYear, model.diedOf?.(last) ?? model.languages.find((x) => x.parentId === last.id && x.relation === 'stage')?.born ?? presentYear);
    const points = [...line.map((node) => ({ node, year: node.born ?? 0 })), { node: line.at(-1), year: end, end: true }];
    const stages = [];
    for (const { node, year } of points) {
        let st;
        try { st = stateAtYear(project, node.id, year) || (year >= end ? project.stateOf(node.id) : null); } catch { continue; }
        if (!st) continue;
        const words = new Map();
        for (const e of st.entries) if (!e.retired && !e.paradigm && e.form?.length) words.set(e.id, e.form.filter((p) => p.type === 'V').map(quality));
        const count = new Map();
        let total = 0;
        for (const vs of words.values()) for (const q of vs) { count.set(q, (count.get(q) || 0) + 1); total += 1; }
        // each quality's own symbol: its plainest vowel in the inventory
        const symbol = new Map();
        for (const v of [...st.inventory.vowels].sort((a, b) => (a.f.long || a.f.nasal || a.f.tone ? 1 : 0) - (b.f.long || b.f.nasal || b.f.tone ? 1 : 0))) {
            if (!symbol.has(quality(v))) symbol.set(quality(v), v.ipa.replace(/[ː˥-˩̃]/gu, ''));
        }
        stages.push({ node, words, count, total, symbol, year });
    }
    for (let i = 0; i + 1 < stages.length; i++) {
        const a = stages[i], b = stages[i + 1];
        const pairs = new Map();
        for (const [id, va] of a.words) {
            const vb = b.words.get(id);
            if (!vb || vb.length !== va.length) continue;
            va.forEach((q, k) => { const m = pairs.get(q) || new Map(); m.set(vb[k], (m.get(vb[k]) || 0) + 1); pairs.set(q, m); });
        }
        a.moves = new Map();
        for (const [q, m] of pairs) {
            const n = [...m.values()].reduce((x, y) => x + y, 0);
            const outs = [...m].sort((x, y) => y[1] - x[1]).filter(([, c], j) => j === 0 || c / n >= 0.25).map(([to, c]) => ({ to, share: c / n }));
            a.moves.set(q, { n, outs });
        }
        // a chain: a vowel moving into the place another leaves on the same step (the Great Vowel Shift's e: > i:, a: > e:)
        const main = new Map([...a.moves].map(([q, mv]) => [q, mv.outs[0].to]));
        a.chain = [...main].filter(([q, to]) => to !== q && main.has(to) && main.get(to) !== to).map(([q]) => q);
    }
    return stages;
}

function vowels(body, ctx) {
    const { state } = ctx;
    const stages = vowelLine(ctx);
    if (stages.length < 2) { body.innerHTML = '<div class="views-empty">This language has no earlier stage to move from.</div>'; return; }
    const t0 = stages[0].year, t1 = stages.at(-1).year;
    if (state.vfor !== state.a) { state.vy = t0; state.vfor = state.a; }
    state.vy = Math.max(t0, Math.min(t1, state.vy ?? t0));
    const shown = (st, q) => st.total && (st.count.get(q) || 0) / st.total >= 0.005;
    const sym = (q, ...sts) => sts.map((s) => s?.symbol.get(q)).find(Boolean) ?? '?';
    const hue = (q) => { const f = qf(q); return Math.round((((f.height - 1) * 3 + (f.back - 1)) * 47 + (f.round ? 180 : 0)) % 360); };

    const frame = () => {
        const y = state.vy;
        let i = stages.findIndex((s, k) => k + 1 < stages.length && y < stages[k + 1].year);
        if (i < 0) i = stages.length - 1;
        const a = stages[i], b = stages[i + 1];
        const f = b ? Math.max(0, Math.min(1, (y - a.year) / Math.max(1, b.year - a.year))) : 0;
        const ease = f * f * (3 - 2 * f);
        const marks = [], trails = [];
        for (const q of [...a.count.keys()].filter((x) => shown(a, x))) {
            const share = a.count.get(q) / a.total;
            const outs = (b && a.moves?.get(q)?.outs) || [{ to: q, share: 1 }];
            for (const o of outs) {
                const [x0, y0] = vowelPos(qf(q)), [x1, y1] = vowelPos(qf(o.to));
                const x = x0 + (x1 - x0) * ease, yy = y0 + (y1 - y0) * ease;
                if (o.to !== q) trails.push(`<line x1="${x0.toFixed(1)}" y1="${y0.toFixed(1)}" x2="${x1.toFixed(1)}" y2="${y1.toFixed(1)}" class="vw-trail" style="stroke:hsl(${hue(q)} 55% 50%)" marker-end="url(#vw-arrow)"/>`);
                const r = 6 + Math.sqrt(share * o.share) * 30;
                const label = ease > 0.5 ? sym(o.to, b, a) : sym(q, a);
                marks.push(`<g><circle cx="${x.toFixed(1)}" cy="${yy.toFixed(1)}" r="${r.toFixed(1)}" class="vw-dot" style="fill:hsl(${hue(q)} 55% 50% / .35);stroke:hsl(${hue(q)} 55% 45%)"><title>${esc(`${sym(q, a)}: ${(share * 100).toFixed(0)}% of the vowels in ${a.node.name}${o.to !== q ? `; ${(o.share * 100).toFixed(0)}% of its words have ${sym(o.to, b, a)} in ${b.node.name}` : ''}`)}</title></circle><text x="${x.toFixed(1)}" y="${(yy + 6).toFixed(1)}" text-anchor="middle" class="ph">${esc(label)}</text></g>`);
            }
        }
        const tl = [VPAD, VPAD], tr = [VW - VPAD, VPAD], br = [VW - VPAD, VH - VPAD], bl = [VPAD + 110, VH - VPAD];
        const moved = b ? [...a.moves].filter(([q, mv]) => shown(a, q) && mv.outs.some((o) => o.to !== q)) : [];
        body.querySelector('#vw-chart').innerHTML = `<svg class="ipa-v" viewBox="0 0 ${VW} ${VH}">
          <defs><marker id="vw-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" class="vw-head"/></marker></defs>
          <polygon points="${[tl, tr, br, bl].map((p) => p.join(',')).join(' ')}" class="trap"/>
          ${[1, 2, 3].map((k) => { const t = k / 4; const l = VPAD + t * 110; return `<line x1="${l}" x2="${VW - VPAD}" y1="${VPAD + t * (VH - 2 * VPAD)}" y2="${VPAD + t * (VH - 2 * VPAD)}" class="grid"/>`; }).join('')}
          ${HEIGHTS.map((h, k) => `<text x="4" y="${VPAD + (k / 4) * (VH - 2 * VPAD) + 4}" class="axis">${h}</text>`).join('')}
          <text x="${VPAD}" y="20" class="axis">Front</text><text x="${VW / 2}" y="20" class="axis" text-anchor="middle">Central</text><text x="${VW - VPAD}" y="20" class="axis" text-anchor="end">Back</text>
          ${trails.join('')}${marks.join('')}</svg>`;
        body.querySelector('#vw-year').textContent = `${lab(Math.round(y))} · ${!b ? a.node.name : a.node === b.node ? `${a.node.name} to ${lab(b.year)}` : `${a.node.name} becoming ${b.node.name}`}`;
        body.querySelector('#vw-moves').innerHTML = !b ? '<div class="hint">The end of the line.</div>'
            : !moved.length ? `<div class="hint">No vowel moves between ${esc(a.node.name)} and ${esc(b.node.name)}.</div>`
                : `<div class="hint">Between ${esc(a.node.name)} (${lab(a.year)}) and ${esc(b.node.name)} (${lab(b.year)}), read off ${a.words.size} words:</div><ul class="vw-list">${moved.map(([q, mv]) => `<li><span class="ipa">${esc(sym(q, a))}</span> → ${mv.outs.map((o) => `<span class="ipa">${esc(sym(o.to, b, a))}</span> <small class="hint">${(o.share * 100).toFixed(0)}%</small>`).join(', ')} <small class="hint">of ${mv.n} vowels${a.chain?.includes(q) ? ' · in a chain: it moves into the place another vowel leaves' : ''}</small></li>`).join('')}</ul>`;
    };

    const ticks = stages.map((s) => `<option value="${s.year}" label="${esc(s.node.name)}"></option>`).join('');
    body.innerHTML = `<div class="hint">Every vowel of the line from ${esc(stages[0].node.name)} to ${esc(stages.at(-1).node.name)}, sized by its share of the vowels in the words, moving to what its words' vowels became at the next stage (a split where a quarter or more went another way). Drag the year or play.</div>
      <div class="views-controls"><button class="btn" id="vw-play">${state.vplay ? 'Pause' : 'Play'}</button>
        <input type="range" id="vw-slider" min="${t0}" max="${t1}" step="1" value="${state.vy}" list="vw-stages" style="width:420px">
        <datalist id="vw-stages">${ticks}</datalist>
        <span id="vw-year"></span></div>
      <div style="display:flex;gap:16px;flex-wrap:wrap;align-items:flex-start"><div id="vw-chart" style="flex:0 0 520px"></div><div id="vw-moves" style="flex:1 1 260px"></div></div>`;
    const slider = body.querySelector('#vw-slider');
    slider.addEventListener('input', () => { state.vy = +slider.value; frame(); });
    let raf = null;
    const play = () => {
        const span = Math.max(1, t1 - t0), began = performance.now(), from = state.vy >= t1 ? t0 : state.vy;
        const step = (now) => {
            if (!state.vplay || !body.isConnected) { state.vplay = false; return; }
            state.vy = Math.min(t1, from + ((now - began) / 16000) * span);
            slider.value = state.vy;
            frame();
            if (state.vy >= t1) { state.vplay = false; body.querySelector('#vw-play').textContent = 'Play'; return; }
            raf = requestAnimationFrame(step);
        };
        raf = requestAnimationFrame(step);
    };
    body.querySelector('#vw-play').addEventListener('click', (e) => {
        state.vplay = !state.vplay;
        e.target.textContent = state.vplay ? 'Pause' : 'Play';
        if (state.vplay) play(); else if (raf) cancelAnimationFrame(raf);
    });
    frame();
    if (state.vplay) play();
}
