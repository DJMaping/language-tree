/**
 * Inscriptions through time (DJ, 31 Oct 2026): a sentence as a people would
 * have set it down in a given year: in the language as it was then (the
 * stage of the line spoken that year, as it stood then: stateAtYear), in the
 * script it then wrote (use.js scriptOf), on what that script's pen wrote on:
 * cut in stone for the chisel and the point, pressed in clay for the stylus,
 * inked on paper for the reed pen and the brush, painted on plaster, scratched
 * on a palm leaf. Lines run the script's way: right to left, top to bottom
 * in columns, or turning at each line as the ox ploughs. Worked out live, so a
 * reroll changes it.
 */

import { esc } from '../views.js';
import { projectFor, configFor, stateAtYear } from '../lang-project.js';
import { loadScripts, scriptOf, writePassage, SCRIPTS_CHANGED } from '../engine/script/use.js';
import { wordsWithNames } from '../engine/text/places.js';
import { wordSvg } from '../engine/script/write.js';
import { translate } from '../engine/text/translate.js';
import { sayButton } from '../speech.js';

let SCRIPTS = null;
window.addEventListener(SCRIPTS_CHANGED, () => { SCRIPTS = null; });
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);

/** What each pen wrote on: the surface, its ink, and what it is called. */
const MEDIA = {
    chisel: { name: 'a stone stela', bg: '#9a968c', edge: '#6f6b62', ink: '#2c2a26', shape: 'stela' },
    incised: { name: 'an incised bone or stone', bg: '#d8ccb0', edge: '#a8987a', ink: '#3b2f22', shape: 'tablet' },
    stylus: { name: 'a clay tablet', bg: '#b9895a', edge: '#8a5f3a', ink: '#4a2c14', shape: 'tablet' },
    painted: { name: 'a painted wall', bg: '#d9b98a', edge: '#b0905e', ink: '#7a2414', shape: 'wall' },
    pen: { name: 'a page in ink', bg: '#efe4c8', edge: '#c9b48a', ink: '#2a2118', shape: 'page' },
    brush: { name: 'a scroll in ink', bg: '#efe6cf', edge: '#b9a57d', ink: '#1d1a16', shape: 'scroll' },
    leaf: { name: 'a palm leaf', bg: '#cbb27a', edge: '#9a8150', ink: '#3a2a12', shape: 'leaf' },
    relief: { name: 'a carved relief', bg: '#c9b48f', edge: '#9b855f', ink: '#5a4630', shape: 'stela' },
    cast: { name: 'a bronze vessel', bg: '#6f7d64', edge: '#4f5a46', ink: '#2b3226', shape: 'tablet' },
    seal: { name: 'a seal and its stamped clay', bg: '#c45a3c', edge: '#8e3a24', ink: '#f6e3c8', shape: 'tablet' },
    // print: the roman face of the standard, the type of 1700, the Song face of the Dahen press
    roman: { name: 'a printed page', bg: '#f1ead8', edge: '#cbbf9f', ink: '#1c1a17', shape: 'page' },
    type: { name: 'a printed page', bg: '#f4f1e8', edge: '#d0c9b6', ink: '#141414', shape: 'page' },
    song: { name: 'a printed page', bg: '#f1ead8', edge: '#cbbf9f', ink: '#1c1a17', shape: 'page' },
};

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!SCRIPTS) { el.innerHTML = '<div class="hint">Loading the scripts…</div>'; SCRIPTS = await loadScripts(); }
    const langs = model.languages.filter((l) => configFor(model.familyRootOf.get(l.id), model) && !l.generated).sort((a, b) => a.name.localeCompare(b.name));
    state.lang ??= model.byId.get('ukhdari') ? 'ukhdari' : langs[0]?.id;
    state.year ??= -300;
    state.text ??= 'The king built this temple for the gods of the river.';
    const lang = model.byId.get(state.lang);
    el.innerHTML = `<div class="views-controls">
        <label>Line of <input id="in-lang" list="in-langs" value="${esc(lang?.name ?? '')}" title="a language: its line, its ancestors and itself"></label>
        <datalist id="in-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist>
        <label>Year <input id="in-year" type="number" value="${state.year}" style="width:7em" title="negative for BFA"></label>
        <label>Text <input id="in-text" value="${esc(state.text)}" style="width:380px"></label>
        <button class="btn" id="in-save">Download SVG</button>
      </div><div id="in-out"><div class="hint">Working it out…</div></div>`;
    const again = () => render(el, ctx);
    el.querySelector('#in-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; again(); } });
    el.querySelector('#in-year').addEventListener('change', (e) => { state.year = Math.round(+e.target.value || 0); again(); });
    el.querySelector('#in-text').addEventListener('change', (e) => { state.text = e.target.value; again(); });
    el.querySelector('#in-save').addEventListener('click', () => {
        const svg = el.querySelector('#in-out svg.inscription');
        if (!svg) return;
        const a = document.createElement('a');
        a.href = URL.createObjectURL(new Blob([svg.outerHTML], { type: 'image/svg+xml' }));
        a.download = `${(lang?.name ?? 'inscription').replace(/\W+/g, '-')}-${state.year}.svg`;
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 2000);
    });
    if (!lang) return;
    await new Promise((r) => setTimeout(r, 20));
    const out = el.querySelector('#in-out');
    try {
        // the stage of the line spoken in the year: the language itself or the ancestor alive then
        const line = [];
        for (let n = lang; n; n = n.parentId ? model.byId.get(n.parentId) : null) line.unshift(n);
        const node = [...line].reverse().find((n) => (n.born ?? -Infinity) <= state.year) ?? line[0];
        if (state.year < (line[0].born ?? -Infinity)) { out.innerHTML = `<div class="views-empty">${esc(line[0].name)}, the oldest of the line, is first spoken in ${yr(line[0].born)}.</div>`; return; }
        const project = projectFor(model, node.id, presentYear);
        const year = Math.min(state.year, presentYear);
        const st = stateAtYear(project, node.id, year) || project.stateOf(node.id);
        const sc = scriptOf(SCRIPTS, node.id, year, (x) => model.byId.get(x)?.parentId, st);
        const t = translate(st, state.text);
        if (!sc) {
            out.innerHTML = `<div class="views-empty">In ${yr(year)} ${esc(node.name)} was not yet written: no script had reached it. It would have been said:</div>${t.sentences.map((x) => `<p><b>${esc(x.spelling)}</b> /${esc(x.ipa)}/ ${sayButton(x.ipa, 'Hear it', st)}</p>`).join('')}`;
            return;
        }
        const stage = sc.stage;
        const medium = MEDIA[stage.ductus] || MEDIA.pen;
        const words = t.sentences.flatMap((x) => writePassage(stage, st, wordsWithNames(st, x.words)));
        // lines of a few words, each set as the script runs
        const vertical = stage.direction === 'ttb';
        const size = vertical ? 40 : 44, maxRun = vertical ? 420 : 560;
        const lines = [];
        let cur = [], len = 0;
        for (const w of words) {
            const one = wordSvg(stage, [w], size);
            const wl = +(vertical ? /height="([\d.]+)"/.exec(one)[1] : /width="([\d.]+)"/.exec(one)[1]);
            if (cur.length && len + wl > maxRun) { lines.push(cur); cur = []; len = 0; }
            cur.push(w);
            len += wl + size * 0.35;
        }
        if (cur.length) lines.push(cur);
        const svgs = lines.map((ln) => wordSvg(stage, ln, size));
        const dims = svgs.map((s) => ({ w: +/width="([\d.]+)"/.exec(s)[1], h: +/height="([\d.]+)"/.exec(s)[1] }));
        const pad = 46, gapL = size * 0.45;
        const W = vertical ? pad * 2 + dims.reduce((a, d) => a + d.w + gapL, -gapL) : pad * 2 + Math.max(...dims.map((d) => d.w));
        const H = vertical ? pad * 2 + Math.max(...dims.map((d) => d.h)) : pad * 2 + dims.reduce((a, d) => a + d.h + gapL, -gapL);
        const inner = (s) => s.slice(s.indexOf('>') + 1, s.lastIndexOf('</svg>'));
        let x = vertical ? W - pad : pad, y = pad;
        const placed = svgs.map((s, i) => {
            const d = dims[i];
            let g;
            if (vertical) { x -= d.w; g = `<g transform="translate(${x.toFixed(1)},${y})">${inner(s)}</g>`; x -= gapL; }
            else {
                const lx = stage.direction === 'rtl' ? W - pad - d.w : pad;
                // as the ox ploughs: every other line runs back, its letters turned
                const flip = stage.direction === 'boustrophedon' && i % 2 === 1;
                g = flip ? `<g transform="translate(${(lx + d.w).toFixed(1)},${y.toFixed(1)}) scale(-1,1)">${inner(s)}</g>` : `<g transform="translate(${lx.toFixed(1)},${y.toFixed(1)})">${inner(s)}</g>`;
                y += d.h + gapL;
            }
            return g;
        }).join('');
        const shape = {
            stela: `<path d="M0 ${H} L0 60 Q0 0 ${W / 2} 0 Q${W} 0 ${W} 60 L${W} ${H} Z" fill="${medium.bg}" stroke="${medium.edge}" stroke-width="6"/>`,
            tablet: `<rect width="${W}" height="${H}" rx="28" fill="${medium.bg}" stroke="${medium.edge}" stroke-width="5"/>`,
            wall: `<rect width="${W}" height="${H}" fill="${medium.bg}"/><rect x="10" y="10" width="${W - 20}" height="${H - 20}" fill="none" stroke="${medium.edge}" stroke-width="2"/>`,
            page: `<rect width="${W}" height="${H}" fill="${medium.bg}" stroke="${medium.edge}" stroke-width="1.5"/>`,
            scroll: `<rect x="14" width="${W - 28}" height="${H}" fill="${medium.bg}"/><rect width="18" height="${H}" rx="8" fill="${medium.edge}"/><rect x="${W - 18}" width="18" height="${H}" rx="8" fill="${medium.edge}"/>`,
            leaf: `<rect width="${W}" height="${H}" rx="${H / 2.5}" fill="${medium.bg}" stroke="${medium.edge}" stroke-width="3"/><circle cx="${W * 0.3}" cy="${H / 2}" r="6" fill="${medium.edge}"/><circle cx="${W * 0.7}" cy="${H / 2}" r="6" fill="${medium.edge}"/>`,
        }[medium.shape];
        // cut letters show a light edge beside the shadow; ink and paint lie flat
        const cut = medium.shape === 'stela' || stage.ductus === 'incised' || stage.ductus === 'stylus';
        const svg = `<svg xmlns="http://www.w3.org/2000/svg" class="inscription" viewBox="0 0 ${W.toFixed(0)} ${H.toFixed(0)}" width="${W.toFixed(0)}" height="${H.toFixed(0)}">${shape}
          ${cut ? `<g fill="rgba(255,255,255,0.35)" transform="translate(1.2,1.2)">${placed}</g>` : ''}<g fill="${medium.ink}">${placed}</g></svg>`;
        out.innerHTML = `<div class="in-art">${svg}</div>
          <div class="hint">${esc(node.name)} in ${yr(year)}, written in the ${esc(stage.name)} on ${esc(medium.name)}${stage.direction === 'boustrophedon' ? ', its lines turning as the ox ploughs' : stage.direction === 'rtl' ? ', right to left' : vertical ? ', in columns from the right' : ''}.</div>
          ${t.sentences.map((x) => `<p><b>${esc(x.spelling)}</b> /${esc(x.ipa)}/ ${sayButton(x.ipa, 'Hear it', st)}<br><span class="hint">${esc(x.english ?? '')}</span></p>`).join('')}
          ${t.missing?.size || t.missing?.length ? `<div class="hint">No word yet for: ${esc([...(t.missing || [])].join(', '))}.</div>` : ''}`;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
