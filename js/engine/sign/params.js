/**
 * The parameters of a sign (DJ, 19 Dec 2026: "one standard sign language in
 * Lastnu, but some minor ones in like Estijan and a few more nations").
 *
 * A sign language is not a spoken language made visible. Its words are built
 * from the same kind of parts a spoken word is, but the parts are those of the
 * hands and body, and they are made at once, not in a row:
 *
 *   handshape, location, movement, (palm and finger) orientation, and the
 *   non-manual markers of face, head and body.
 *
 * Stokoe (1960; Stokoe, Casterline and Croneberg 1965) first analysed ASL signs
 * into three of these, the tabula (place), designator (handshape) and signation
 * (movement). Battison (1978) added orientation and the two constraints on
 * two-handed signs; Brentari (1998) put the parameters in a prosodic model and
 * showed that handshape and movement behave as the consonants and vowels of
 * a sign; Liddell and Johnson's (1989) movement-hold model treats the sign as
 * a sequence of holds and movements. This file holds only the inventories and
 * the notation; coining and changing signs live beside it.
 *
 * Nothing here draws from a random stream.
 */

/**
 * Handshapes. `fingers` is index, middle, ring, pinky: e extended, c curved,
 * h hooked (bent at both knuckles), f folded into the palm. `thumb`: o out,
 * a across the palm, s along the side of the fist, c curved to meet the
 * fingers. `w` is how common the shape is across the world's sign languages,
 * after Battison's (1978) unmarked set (A S B 5 1 C O: the shapes children
 * make first and every language uses most); `core` marks that set.
 * Names beside the ids are the common (ASL) fingerspelling letters, which
 * people use to talk about handshapes; the shapes themselves are not letters.
 */
export const HANDSHAPES = {
    A: { name: 'fist, thumb at the side', thumb: 's', fingers: 'ffff', spread: false, w: 10, core: true },
    S: { name: 'fist, thumb across', thumb: 'a', fingers: 'ffff', spread: false, w: 6, core: true },
    B: { name: 'flat hand, fingers together', thumb: 'a', fingers: 'eeee', spread: false, w: 10, core: true },
    5: { name: 'open hand, fingers spread', thumb: 'o', fingers: 'eeee', spread: true, w: 10, core: true },
    1: { name: 'pointing, index finger out', thumb: 'a', fingers: 'efff', spread: false, w: 9, core: true },
    C: { name: 'curved hand, a C', thumb: 'o', fingers: 'cccc', spread: false, w: 6, core: true },
    O: { name: 'round O, fingertips to thumb', thumb: 'c', fingers: 'cccc', spread: false, w: 5, core: true },
    V: { name: 'two fingers spread, a V', thumb: 'a', fingers: 'eeff', spread: true, w: 4 },
    U: { name: 'two fingers together', thumb: 'a', fingers: 'eeff', spread: false, w: 3 },
    W: { name: 'three fingers spread', thumb: 'a', fingers: 'eeef', spread: true, w: 2 },
    3: { name: 'thumb and two fingers out', thumb: 'o', fingers: 'eeff', spread: true, w: 1 },
    4: { name: 'four fingers spread, thumb across', thumb: 'a', fingers: 'eeee', spread: true, w: 2 },
    Y: { name: 'thumb and little finger out', thumb: 'o', fingers: 'fffe', spread: false, w: 2 },
    I: { name: 'little finger out', thumb: 'a', fingers: 'fffe', spread: false, w: 2 },
    L: { name: 'thumb and index out, an L', thumb: 'o', fingers: 'efff', spread: false, w: 3 },
    F: { name: 'thumb and index in a ring, others out', thumb: 'c', fingers: 'ceee', spread: true, w: 3 },
    8: { name: 'middle finger to thumb, others out', thumb: 'c', fingers: 'ecee', spread: true, w: 1 },
    X: { name: 'index finger hooked', thumb: 'a', fingers: 'hfff', spread: false, w: 2 },
    Cl: { name: 'claw, fingers hooked and spread', thumb: 'o', fingers: 'hhhh', spread: true, w: 3 },
    Bb: { name: 'bent flat hand, knuckles bent', thumb: 'a', fingers: 'hhhh', spread: false, w: 2 },
    Fo: { name: 'flat O, fingertips together', thumb: 'c', fingers: 'hhhh', spread: false, w: 3 },
    Ag: { name: 'fist, thumb up', thumb: 'o', fingers: 'ffff', spread: false, w: 3 },
    Pn: { name: 'pinch, thumb and index tips', thumb: 'c', fingers: 'cfff', spread: false, w: 2 },
    ILY: { name: 'thumb, index and little finger out', thumb: 'o', fingers: 'effe', spread: true, w: 1 },
    Hn: { name: 'index and little finger out, horns', thumb: 'a', fingers: 'effe', spread: true, w: 1 },
    Vb: { name: 'two fingers hooked, a bent V', thumb: 'a', fingers: 'hhff', spread: true, w: 1 },
    R: { name: 'two fingers crossed', thumb: 'a', fingers: 'eeff', spread: false, w: 1, crossed: true },
};
export const UNMARKED = Object.keys(HANDSHAPES).filter((k) => HANDSHAPES[k].core);

const FSTATE = { e: 0, c: 1, h: 2, f: 3 };
/** How different two handshapes are: a step of finger state is 1, thumb, spread and crossing 1 each. */
export function handDistance(a, b) {
    const x = HANDSHAPES[a], y = HANDSHAPES[b];
    if (!x || !y) return 99;
    let d = x.thumb === y.thumb ? 0 : 1;
    for (let i = 0; i < 4; i++) d += Math.abs(FSTATE[x.fingers[i]] - FSTATE[y.fingers[i]]);
    if (x.spread !== y.spread) d += 1;
    if (!!x.crossed !== !!y.crossed) d += 1;
    return d;
}
/** The unmarked handshape a marked one becomes when it is simplified (Battison 1978; Frishberg 1975). */
export function nearestUnmarked(id) {
    let best = null, bd = 1e9;
    for (const u of UNMARKED) {
        if (u === id) continue;
        const d = handDistance(id, u) - HANDSHAPES[u].w / 100;
        if (d < bd) { bd = d; best = u; }
    }
    return HANDSHAPES[id]?.core ? id : best;
}
/** A handshape's closest rival in a set (used where a young language has few contrasts). */
export function nearestIn(id, set) {
    let best = set[0], bd = 1e9;
    for (const u of set) { const d = handDistance(id, u) - HANDSHAPES[u].w / 100; if (d < bd) { bd = d; best = u; } }
    return best;
}

/**
 * Locations, on a chart of the signer seen from the front (x 0-100, y 0-190),
 * the signer's dominant (right) hand on the viewer's left. `face` is a place
 * on the head: signs there are the last to move (Frishberg 1975). `c` is
 * how central it is in the signing space, which erosion drifts toward.
 */
export const LOCATIONS = {
    N: { name: 'neutral space in front of the chest', region: 'space', x: 38, y: 96, face: false, hand: false },
    Hd: { name: 'top of the head', region: 'head', x: 50, y: 6, face: true },
    Fh: { name: 'forehead', region: 'head', x: 50, y: 15, face: true },
    Ey: { name: 'beside the eye', region: 'head', x: 43, y: 22, face: true },
    Ea: { name: 'the ear', region: 'head', x: 33, y: 26, face: true },
    Ns: { name: 'the nose', region: 'head', x: 50, y: 29, face: true },
    Ck: { name: 'the cheek', region: 'head', x: 40, y: 31, face: true },
    Mo: { name: 'the mouth', region: 'head', x: 50, y: 36, face: true },
    Ch: { name: 'the chin', region: 'head', x: 50, y: 42, face: true },
    Nk: { name: 'the neck', region: 'trunk', x: 50, y: 52, face: false },
    Sh: { name: 'the shoulder', region: 'trunk', x: 33, y: 62, face: false },
    Cs: { name: 'the chest', region: 'trunk', x: 44, y: 76, face: false },
    Ab: { name: 'the belly', region: 'trunk', x: 46, y: 104, face: false },
    UA: { name: 'the upper arm', region: 'arm', x: 25, y: 82, face: false },
    FA: { name: 'the forearm', region: 'arm', x: 66, y: 108, face: false },
    Hp: { name: 'the palm of the other hand', region: 'hand', x: 62, y: 96, face: false, hand: true },
    Hb: { name: 'the back of the other hand', region: 'hand', x: 62, y: 96, face: false, hand: true },
    Ft1: { name: 'the thumb tip of the other hand', region: 'hand', x: 56, y: 90, face: false, hand: true },
    Ft2: { name: 'the index tip of the other hand', region: 'hand', x: 60, y: 86, face: false, hand: true },
    Ft3: { name: 'the middle fingertip of the other hand', region: 'hand', x: 64, y: 85, face: false, hand: true },
    Ft4: { name: 'the ring fingertip of the other hand', region: 'hand', x: 68, y: 86, face: false, hand: true },
    Ft5: { name: 'the little fingertip of the other hand', region: 'hand', x: 72, y: 88, face: false, hand: true },
};
/** Where a location drifts as a sign wears: away from arm and trunk, toward the face and neutral space (Frishberg 1975). */
export const CENTRALISE = { UA: 'Sh', Sh: 'Nk', Ab: 'Cs', Cs: 'N', FA: 'N', Hd: 'Fh', Nk: 'Ch', Ea: 'Ck', Hb: 'Hp' };

/**
 * Movements. `kind`: path (the whole hand travels, an arm movement), local
 * (the wrist or fingers move, a distal movement), none. The ASCII `sig` is
 * the simplified Stokoe-style signation symbol.
 */
export const MOVEMENTS = {
    hold: { name: 'held still', kind: 'none', sig: '', ham: 'hold' },
    up: { name: 'moves up', kind: 'path', sig: '^', ham: 'up', dx: 0, dy: -1 },
    down: { name: 'moves down', kind: 'path', sig: 'v', ham: 'down', dx: 0, dy: 1 },
    out: { name: 'moves away from the body', kind: 'path', sig: '>', ham: 'away', dx: 0.55, dy: -0.55 },
    in: { name: 'moves toward the body', kind: 'path', sig: '<', ham: 'toward', dx: -0.55, dy: 0.55 },
    across: { name: 'moves sideways across the body', kind: 'path', sig: 'Z', ham: 'across', dx: -1, dy: 0 },
    circle: { name: 'circles in the vertical plane', kind: 'path', sig: 'O', ham: 'circle-v', circle: true },
    'circle-h': { name: 'circles in the horizontal plane', kind: 'path', sig: 'o', ham: 'circle-h', circle: true },
    zigzag: { name: 'zigzags', kind: 'path', sig: 'z', ham: 'zigzag', dx: 0, dy: 1, zig: true },
    twist: { name: 'the wrist twists', kind: 'local', sig: '@', ham: 'twist' },
    wiggle: { name: 'the fingers wiggle', kind: 'local', sig: 'w', ham: 'wiggle' },
    open: { name: 'the hand opens', kind: 'local', sig: 'a', ham: 'open' },
    close: { name: 'the hand closes', kind: 'local', sig: 'u', ham: 'close' },
    bend: { name: 'the wrist or fingers bend', kind: 'local', sig: 'n', ham: 'bend' },
    flick: { name: 'a finger flicks out', kind: 'local', sig: 'f', ham: 'flick' },
    shake: { name: 'the hand shakes', kind: 'local', sig: '~', ham: 'shake' },
    apart: { name: 'the hands move apart', kind: 'path', sig: '<>', ham: 'apart', dx: 1, dy: 0, both: true },
    together: { name: 'the hands come together', kind: 'path', sig: '><', ham: 'together', dx: -1, dy: 0, both: true },
};
export const CONTACTS = {
    none: 'no contact',
    touch: 'touches',
    tap: 'taps',
    brush: 'brushes',
};
/** Palm and finger directions as the signer would say them. */
export const DIRS = { u: 'up', d: 'down', f: 'away from the body', b: 'toward the body', i: 'inward', o: 'outward' };
export const SIZES = { s: 'small', m: 'medium', l: 'large' };
export const BROWS = { neutral: '', up: 'brows raised', down: 'brows furrowed' };
export const HEADS = { none: '', nod: 'a nod', shake: 'a headshake', tilt: 'head tilted', fwd: 'head forward', back: 'head back' };
export const MOUTHS = { none: '', puff: 'cheeks puffed', pursed: 'lips pursed', tongue: 'tongue out', spread: 'lips spread', open: 'mouth open', down: 'corners turned down', blow: 'a breath out' };

/** A blank sign form: the hand held in front of the chest. */
export function blankForm() {
    return { hs: 'B', pr: 'b', fg: 'u', loc: 'N', mov: 'hold', con: 'none', rep: 1, size: 'm', two: 0, ndhs: null, nm: { brow: 'neutral', head: 'none', mouth: 'none' } };
}

/**
 * Battison's (1978) two constraints. The symmetry condition: if both hands
 * move, they have the same handshape, location and movement, mirrored or
 * alternating. The dominance condition: if the hands differ in handshape,
 * only the dominant hand moves and the passive hand's shape is one of the
 * unmarked set (A S B 5 1 C O). Returns the list of faults (empty when sound).
 */
export function battisonFaults(form) {
    const faults = [];
    if (form.two === 'base') {
        if (!form.ndhs) faults.push('the passive hand has no handshape');
        else if (!UNMARKED.includes(form.ndhs)) faults.push(`dominance: the passive hand's ${form.ndhs} is not among the unmarked shapes`);
        if (form.mov === 'apart' || form.mov === 'together') faults.push('dominance: both hands cannot move when their shapes differ');
    }
    if ((form.two === 'sym' || form.two === 'alt') && form.ndhs && form.ndhs !== form.hs) faults.push('symmetry: moving hands must share a handshape');
    return faults;
}
/** Make a form obey Battison's constraints (the way children and the language do). */
export function repairBattison(form) {
    if (form.two === 'base') {
        if (!form.ndhs || !UNMARKED.includes(form.ndhs)) form.ndhs = UNMARKED.includes(form.hs) ? form.hs : nearestUnmarked(form.hs);
        if (form.mov === 'apart' || form.mov === 'together') form.mov = 'hold';
    }
    if (form.two === 'sym' || form.two === 'alt') form.ndhs = null;
    return form;
}

/** A form from a compact spec: "hs=B|S pr=b fg=u loc=Ch mov=down con=tap rep=2 two=sym size=m nm=brow:up,mouth:puff then=..." (alternatives after | are drawn by the caller). */
export function parseSpec(spec) {
    const f = blankForm();
    f.hs = null; f.loc = null;
    const out = { alt: {}, form: f, then: null };
    const [head, then] = spec.split(' then ');
    for (const tok of head.trim().split(/\s+/)) {
        const [k, v] = tok.split('=');
        if (v == null) continue;
        if (['hs', 'loc', 'mov', 'pr', 'fg', 'con', 'ndhs', 'size', 'two'].includes(k) && v.includes('|')) { out.alt[k] = v.split('|'); f[k] = out.alt[k][0]; continue; }
        if (k === 'rep') f.rep = +v;
        else if (k === 'two') f.two = v === '0' ? 0 : v;
        else if (k === 'nm') for (const p of v.split(',')) { const [a, b] = p.split(':'); f.nm[a] = b; }
        else f[k] = v;
    }
    if (then) f.then = out.then = parseSpec(then).form;
    f.hs ||= 'B'; f.loc ||= 'N';
    return out;
}

// ── notation ───────────────────────────────────────────────────────────────

const ORI_ASCII = (f) => `palm-${DIRS[f.pr]},fingers-${DIRS[f.fg]}`.replace(/ /g, '_');
const part = (f) => {
    const m = MOVEMENTS[f.mov];
    const rep = f.rep > 1 ? `*${f.rep}` : '';
    const con = f.con !== 'none' ? `.${f.con}` : '';
    return { hs: f.hs, ori: ORI_ASCII(f), loc: f.loc, mov: `${m.ham}${con}${rep}${f.size !== 'm' && m.kind === 'path' ? `(${SIZES[f.size]})` : ''}` };
};
const nmText = (nm) => [nm.brow !== 'neutral' ? `brow:${nm.brow}` : '', nm.head !== 'none' ? `head:${nm.head}` : '', nm.mouth !== 'none' ? `mouth:${nm.mouth}` : '', nm.mouthing ? `mouthing:/${nm.mouthing}/` : ''].filter(Boolean).join(',');

/**
 * A simplified HamNoSys-style transcription (HamNoSys is Hanke 2004, from
 * the Hamburg group; this one is ASCII and keeps its order: hands, handshape,
 * orientation, location, movement, then the non-manuals).
 */
export function ham(form) {
    const p = part(form);
    const hands = form.two === 'sym' ? '2h-sym' : form.two === 'alt' ? '2h-alt' : form.two === 'base' ? `2h-base:${form.ndhs}` : '1h';
    let s = `[${hands}] hs:${p.hs} ori:${p.ori} loc:${p.loc} mov:${p.mov}`;
    if (form.then) { const q = part(form.then); s += ` + hs:${q.hs} loc:${q.loc} mov:${q.mov}`; }
    const nm = nmText(form.nm); if (nm) s += ` {${nm}}`;
    return s;
}
/**
 * Stokoe-style notation: tabula (place), designator (handshape), signation
 * (movement), after Stokoe (1960) and the Dictionary of ASL (1965), simplified
 * to ASCII; a passive hand follows a slash.
 */
export function stokoe(form) {
    const one = (f) => `${f.loc === 'N' ? '0' : f.loc}${f.hs}${MOVEMENTS[f.mov].sig}${f.con === 'tap' ? "'" : f.con === 'brush' ? '"' : ''}`;
    let s = one(form);
    if (form.then) s += `+${one(form.then)}`;
    if (form.two === 'base') s += `/${form.ndhs}`;
    else if (form.two) s += '/=';
    return s;
}

/** A sentence for a form: "B hand, palm toward the body and fingers up, taps the chin ...". */
export function describe(form) {
    const bit = (f) => {
        const h = HANDSHAPES[f.hs];
        const loc = LOCATIONS[f.loc];
        const m = MOVEMENTS[f.mov];
        const at = f.loc === 'N' ? 'in neutral space' : f.con === 'none' ? `near ${loc.name}` : `${CONTACTS[f.con]} ${loc.name}`;
        const mv = m.kind === 'none' ? '' : `, ${m.name}${f.rep > 1 ? ` ${f.rep} times` : ''}${f.size === 'l' && m.kind === 'path' ? ' in a large movement' : f.size === 's' && m.kind === 'path' ? ' in a small movement' : ''}`;
        return `${f.hs} hand (${h.name}), palm ${DIRS[f.pr]}, fingers ${DIRS[f.fg]}, ${at}${mv}`;
    };
    let s = bit(form);
    if (form.two === 'sym') s = `Both hands, mirrored: ${s}`;
    else if (form.two === 'alt') s = `Both hands, in alternation: ${s}`;
    else if (form.two === 'base') s += `; the other hand is held still as a base, a ${form.ndhs} hand (${HANDSHAPES[form.ndhs]?.name ?? '?'})`;
    if (form.then) s += `; then ${bit(form.then)}`;
    const nm = [BROWS[form.nm.brow], HEADS[form.nm.head], MOUTHS[form.nm.mouth]].filter(Boolean);
    if (form.nm.mouthing) nm.push(`the mouth shapes /${form.nm.mouthing}/ from the spoken word`);
    if (nm.length) s += `; ${nm.join(', ')}`;
    return s.charAt(0).toUpperCase() + s.slice(1) + '.';
}

/** The parameters in which two forms differ (handshape, location, movement, orientation, hands, non-manuals). */
export function formDifference(a, b) {
    const d = [];
    if (a.hs !== b.hs) d.push('handshape');
    if (a.loc !== b.loc) d.push('location');
    if (a.mov !== b.mov || a.rep !== b.rep || a.size !== b.size) d.push('movement');
    if (a.pr !== b.pr || a.fg !== b.fg) d.push('orientation');
    if (a.two !== b.two || a.ndhs !== b.ndhs || !!a.then !== !!b.then) d.push('hands');
    if (a.nm.brow !== b.nm.brow || a.nm.head !== b.nm.head || a.nm.mouth !== b.nm.mouth) d.push('non-manual');
    return d;
}
/** 0..1: how much of one form is the other (the share of the five parameters kept). */
export function formSimilarity(a, b) {
    return 1 - formDifference(a, b).filter((x) => x !== 'non-manual').length / 5;
}
