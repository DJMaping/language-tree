/**
 * Watch it written (DJ, 31 Oct 2026): a word drawn stroke by stroke in its
 * script, as a scribe would write it. Each sign in reading order, each of its
 * strokes in the order the engine keeps them (js/engine/script/strokes.js:
 * the order a hand makes them), along the stroke's own line at the width of
 * the script's pen, over a faint ghost of the finished word; the inked
 * letters, with their pen's thick and thin, come in when the last stroke is
 * done. Laid out exactly where the still drawing puts each sign
 * (write.js layoutWritten).
 *
 *   el.innerHTML = writingSvg(stage, written, 64);  playWriting(el.querySelector('svg'));
 */

import { layoutWritten, wordSvg } from '../engine/script/write.js';
import { sampled, DUCTUS } from '../engine/script/strokes.js';

/** The word as strokes to be drawn, ghost and finished letters beside them. */
export function writingSvg(stage, written, size = 64) {
    const { items, headlines, place, k, w, h } = layoutWritten(stage, written, size);
    const pen = (DUCTUS[stage.ductus]?.width ?? 0.05) * 100;
    const strokes = [], finals = [];
    for (const it of items) {
        if (it.dot) { strokes.push(`<circle class="ws-dot" cx="${place(it).x}" cy="${place(it).y}" r="${size * 0.05}"/>`); continue; }
        const { x, y } = place(it);
        const sign = it.w.sign;
        const form = it.path !== sign.path && it.path !== sign.upperPath ? Object.values(sign.forms || {}).find((f) => f.path === it.path) : null;
        const g = { strokes: form?.strokes || (it.w.capital && sign.upperStrokes) || sign.strokes || [] };
        // a vowel mark written after its letter, where it has its own strokes
        const mark = it.w.mark ? stage.marks?.[it.w.mark] : null;
        const lines = [...sampled(g, 10), ...(mark?.strokes && stage.direction !== 'ttb' ? sampled({ strokes: mark.strokes }, 10) : [])];
        const d = lines.filter((pts) => pts.length > 1).map((pts) => `<path class="ws-stroke" d="M${pts.map(([px, py]) => `${(px * 100).toFixed(1)},${(py * 100).toFixed(1)}`).join('L')}"/>`).join('');
        strokes.push(`<g transform="translate(${x.toFixed(1)},${y.toFixed(1)}) scale(${k})" stroke-width="${pen.toFixed(1)}">${d}</g>`);
        finals.push(`<g transform="translate(${x.toFixed(1)},${y.toFixed(1)}) scale(${k})"><path d="${it.path}"/></g>`);
    }
    const still = wordSvg(stage, written, size);
    const inner = still.slice(still.indexOf('>') + 1, still.lastIndexOf('</svg>'));
    return `<svg xmlns="http://www.w3.org/2000/svg" class="ws" viewBox="0 0 ${w.toFixed(0)} ${h.toFixed(0)}" width="${w.toFixed(0)}" height="${h.toFixed(0)}">
      <g class="ws-ghost" fill="currentColor">${inner}</g>
      <g class="ws-ink" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round">${strokes.join('')}</g>
      <g class="ws-final" fill="currentColor">${inner}</g></svg>`;
}

/** Draw the strokes one after another; the finished letters come in at the end. Calling it again starts over. */
export function playWriting(svg, { speed = 1 } = {}) {
    if (!svg?.querySelectorAll) return;
    const final = svg.querySelector('.ws-final'), ink = svg.querySelector('.ws-ink');
    for (const a of svg.getAnimations?.({ subtree: true }) || []) a.cancel();
    final.style.opacity = 0;
    ink.style.opacity = 1;
    let at = 0;
    for (const el of svg.querySelectorAll('.ws-stroke, .ws-dot')) {
        if (el.classList.contains('ws-dot')) {
            el.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 120 / speed, delay: at, fill: 'both' });
            at += 160 / speed;
            continue;
        }
        const len = el.getTotalLength();
        el.style.strokeDasharray = `${len}`;
        // a stroke takes as long as its length asks, a pen lifted briefly between strokes
        const ms = Math.max(140, len * 4.5) / speed;
        el.animate([{ strokeDashoffset: len }, { strokeDashoffset: 0 }], { duration: ms, delay: at, fill: 'both', easing: 'ease-in-out' });
        at += ms + 90 / speed;
    }
    ink.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 500, delay: at, fill: 'forwards' });
    final.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 500, delay: at, fill: 'forwards' });
}
