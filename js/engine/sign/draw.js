/**
 * Simple SVG diagrams of signs (DJ, 19 Dec 2026): a schematic hand in its
 * handshape and orientation, and a figure with the place and path of the
 * movement marked. Not a portrait of a hand; the diagrams show what the
 * notation says, so a reader can check one against the other.
 *
 * Colours are CSS custom properties and currentColor only (css/style.css).
 */

import { HANDSHAPES, LOCATIONS, MOVEMENTS, DIRS } from './params.js';

const f1 = (n) => +n.toFixed(1);
const STROKE = 'stroke="currentColor" stroke-width="1.3" stroke-linejoin="round" stroke-linecap="round"';
const FILL = 'fill="var(--bg-sunken, #24272d)"';

const FINGER_LEN = { e: 27, c: 19, h: 12, f: 5 };

/** The hand in the canonical pose (fingers up, 60 wide x 80 tall, centred at 30,50), then rotated and foreshortened as the orientation says. */
export function handSvg(hs, { pr = 'f', fg = 'u' } = {}) {
    const h = HANDSHAPES[hs];
    if (!h) return '';
    const palmSeen = pr === 'f' || pr === 'u';
    const edge = pr === 'i' || pr === 'o';
    let out = '';
    // fingers, little finger on the right, index on the left
    const baseX = 17, w = 6.4, gap = 0.5;
    for (let i = 0; i < 4; i++) {
        const st = h.fingers[i];
        const len = FINGER_LEN[st];
        const x = baseX + i * (w + gap);
        const ang = h.spread ? (i - 1.5) * 9 : 0;
        let el;
        if (st === 'f') el = `<circle cx="${f1(x + w / 2)}" cy="46" r="${w / 2 + 0.4}" ${FILL} ${STROKE}/>`;
        else if (st === 'h') el = `<path d="M${f1(x)},44 V${44 - len + 2} Q${f1(x)},${44 - len} ${f1(x + 2)},${44 - len} H${f1(x + w + 3)} V${44 - len + 4} H${f1(x + w)} V44 Z" ${FILL} ${STROKE}/>`;
        else el = `<rect x="${f1(x)}" y="${44 - len}" width="${w}" height="${len + 2}" rx="${st === 'c' ? 3.2 : 2.6}" ${FILL} ${STROKE}/>${st === 'c' ? `<path d="M${f1(x + 1)},${44 - len + 3} Q${f1(x + w / 2)},${44 - len - 3} ${f1(x + w - 1)},${44 - len + 3}" fill="none" stroke="currentColor" stroke-width="0.9"/>` : ''}`;
        out += ang ? `<g transform="rotate(${ang} ${f1(x + w / 2)} 46)">${el}</g>` : el;
        if (!palmSeen && !edge && st !== 'f') out += `<path d="M${f1(x + 1.2)},${44 - len + 4.5} h${w - 2.4}" stroke="currentColor" stroke-width="0.8" opacity="0.7"/>`;
    }
    out += `<rect x="16" y="44" width="28.4" height="27" rx="6" ${FILL} ${STROKE}/>`;
    if (palmSeen) out += '<path d="M20,52 q9,5 20,0 M20,60 q9,5 20,0" fill="none" stroke="currentColor" stroke-width="0.8" opacity="0.5"/>';
    // thumb
    let th = '';
    if (h.thumb === 'o') th = `<g transform="rotate(-55 17 62)"><rect x="3" y="58" width="19" height="7" rx="3.4" ${FILL} ${STROKE}/></g>`;
    else if (h.thumb === 'a') th = `<rect x="19" y="58" width="21" height="6.5" rx="3" ${FILL} ${STROKE}/>`;
    else if (h.thumb === 's') th = `<rect x="9.5" y="40" width="7" height="26" rx="3.4" ${FILL} ${STROKE}/>`;
    else th = `<g transform="rotate(32 18 62)"><rect x="14" y="40" width="7" height="22" rx="3.4" ${FILL} ${STROKE}/></g>`;
    out += th;
    if (h.crossed) out += '<path d="M21,22 L28,12" stroke="currentColor" stroke-width="1.6"/>';
    // orientation: fingers' direction, then foreshortening when they point at or away from the viewer
    let tr = '';
    if (fg === 'd') tr = 'rotate(180 30 50)';
    else if (fg === 'i') tr = 'rotate(90 30 50)';
    else if (fg === 'o') tr = 'rotate(-90 30 50)';
    else if (fg === 'f' || fg === 'b') tr = `translate(0 ${fg === 'f' ? 4 : 0}) scale(1 0.62)`;
    const scaleEdge = edge ? 'translate(30 0) scale(0.6 1) translate(-30 0)' : '';
    const mark = fg === 'f' ? '<circle cx="30" cy="40" r="3.2" fill="currentColor"/>' : fg === 'b' ? '<path d="M26.5,36.5 l7,7 M33.5,36.5 l-7,7" stroke="currentColor" stroke-width="1.5"/>' : '';
    return `<g transform="${tr}"><g transform="${scaleEdge}">${out}</g></g>${mark ? `<g opacity="0.8">${mark}</g>` : ''}`;
}

/** The figure: head, trunk and arms, with the place (a filled dot), a hollow dot for a passive hand, and the movement. */
export function bodySvg(form) {
    const loc = LOCATIONS[form.loc] ?? LOCATIONS.N;
    const mv = MOVEMENTS[form.mov];
    const k = form.size === 'l' ? 26 : form.size === 's' ? 11 : 18;
    let s = `<g fill="none" stroke="currentColor" stroke-width="1.2" opacity="0.55">`
        + `<circle cx="50" cy="26" r="17"/><path d="M50,43 V54 M22,62 Q50,52 78,62 L74,140 H26 Z"/>`
        + `<path d="M24,64 Q14,100 24,128 M76,64 Q86,100 76,128"/></g>`;
    const dot = (x, y, hollow, label) => `<circle cx="${f1(x)}" cy="${f1(y)}" r="4.2" ${hollow ? 'fill="var(--bg, #141519)"' : 'fill="var(--accent, #4d8ef7)"'} stroke="var(--accent, #4d8ef7)" stroke-width="1.4"/>${label ? `<text x="${f1(x)}" y="${f1(y - 7)}" text-anchor="middle" font-size="7" fill="var(--muted, #9aa0a8)">${label}</text>` : ''}`;
    const x = loc.x, y = loc.y;
    let arrow = '';
    const mark = '<marker id="sa" viewBox="0 0 8 8" refX="6" refY="4" markerWidth="5" markerHeight="5" orient="auto-start-reverse"><path d="M0,0 L8,4 L0,8 z" fill="var(--accent, #4d8ef7)"/></marker>';
    if (mv.circle) arrow = `<circle cx="${f1(x)}" cy="${f1(y - k / 3)}" r="${f1(k / 3)}" fill="none" stroke="var(--accent, #4d8ef7)" stroke-width="1.4" stroke-dasharray="3 2"/>`;
    else if (mv.zig) arrow = `<polyline points="${f1(x)},${f1(y)} ${f1(x + 5)},${f1(y + k * 0.33)} ${f1(x - 5)},${f1(y + k * 0.66)} ${f1(x)},${f1(y + k)}" fill="none" stroke="var(--accent, #4d8ef7)" stroke-width="1.4" marker-end="url(#sa)"/>`;
    else if (mv.dx != null) arrow = `<line x1="${f1(x)}" y1="${f1(y)}" x2="${f1(x + mv.dx * k)}" y2="${f1(y + mv.dy * k)}" stroke="var(--accent, #4d8ef7)" stroke-width="1.6" marker-end="url(#sa)"/>`;
    else if (mv.kind === 'local') arrow = `<text x="${f1(x + 7)}" y="${f1(y + 3)}" font-size="9" fill="var(--accent, #4d8ef7)">${mv.sig === '@' ? '\u21bb' : mv.sig === 'w' ? '\u223f' : mv.sig === '~' ? '\u223c' : mv.sig === 'n' ? '\u2310' : mv.sig === 'a' ? '\u21d4' : mv.sig === 'u' ? '\u21e5' : '\u2022'}</text>`;
    s += arrow;
    if (mv.both) s += `<line x1="${f1(100 - x)}" y1="${f1(y)}" x2="${f1(100 - x - mv.dx * k)}" y2="${f1(y + mv.dy * k)}" stroke="var(--accent, #4d8ef7)" stroke-width="1.6" marker-end="url(#sa)"/>`;
    s += dot(x, y, false, form.con === 'tap' ? 'tap' : form.con === 'touch' ? 'touch' : form.con === 'brush' ? 'brush' : '');
    if (form.two === 'sym' || form.two === 'alt') s += dot(100 - x, y, false, form.two === 'alt' ? 'alt' : '');
    else if (form.two === 'base') s += dot(62, 96, true, 'base');
    if (form.then) { const l2 = LOCATIONS[form.then.loc] ?? LOCATIONS.N; s += `<line x1="${f1(x)}" y1="${f1(y)}" x2="${f1(l2.x)}" y2="${f1(l2.y)}" stroke="var(--muted, #9aa0a8)" stroke-width="1" stroke-dasharray="2 2"/>` + dot(l2.x, l2.y, true, 'then'); }
    return `<defs>${mark}</defs>${s}`;
}

/** A whole sign: hand beside figure; `caption` set false to leave the words to the caller. */
export function signSvg(form, { width = 210 } = {}) {
    const hand = handSvg(form.hs, form);
    const second = form.two === 'base' ? `<g transform="translate(94 78) scale(0.52)" opacity="0.7">${handSvg(form.ndhs, { pr: 'u', fg: 'f' })}</g>` : form.two ? `<g transform="translate(94 78) scale(0.52)" opacity="0.7">${handSvg(form.hs, { pr: form.pr, fg: form.fg })}</g>` : '';
    const then = form.then ? `<g transform="translate(94 8) scale(0.52)" opacity="0.8">${handSvg(form.then.hs, form.then)}</g>` : '';
    return `<svg class="sign-svg" viewBox="0 0 235 142" width="${width}" role="img" aria-label="${form.hs} hand at ${LOCATIONS[form.loc]?.name ?? form.loc}, palm ${DIRS[form.pr]}, ${MOVEMENTS[form.mov].name}">`
        + `<g transform="translate(0 6) scale(1.5)" color="currentColor">${hand}</g>${second}${then}`
        + `<g transform="translate(130 0)">${bodySvg(form)}</g></svg>`;
}
