/**
 * Living dialects (DJ, 31 Oct 2026): a language as it is spoken across its
 * country, city by city, worked out live from the language as it now is (so
 * a reroll redraws them).
 *
 * A dialect is the standard plus some of the changes the language is
 * already on its way to making: the engine's own candidates for its next
 * edge (soundchange/generate.js candidateSequence), the changes a new
 * daughter would most likely start with. Each has spread over part of the
 * country and stopped somewhere: an isogloss, a line across the land with
 * the change on one side, as the High German consonant shift stops at the
 * Benrath line and the Italian dialects part on the La Spezia-Rimini line.
 * Lines drawn at random through the middle of the country cross one another
 * and bundle where they run close, so neighbouring towns share most of their
 * speech and the far ends differ most: a dialect continuum.
 */

import { candidateSequence } from '../soundchange/generate.js';
import { applyRule } from '../soundchange/rule.js';
import { markStress } from '../phonology/phonotactics.js';
import { wordToIpa } from '../features.js';
import { derive } from '../rng.js';

/**
 * The changes spreading through a language: up to `count` of its next
 * edge's candidates that touch a fair share of its words (between 3% and
 * 45% of the core vocabulary), so each is heard but none remakes it.
 */
export function dialectChanges(state, seed, count = 8) {
    const rng = derive(seed, 'dialect-changes');
    let rules;
    try { rules = candidateSequence(state, rng, {}); } catch { return []; }
    const pt = state.phonotactics;
    const sample = state.entries.filter((e) => e.core && !e.retired && !e.paradigm && e.form?.length).map((e) => ({ e, form: markStress(e.form, pt) }));
    const out = [];
    for (const rule of rules) {
        if (out.length >= count) break;
        const hit = sample.filter(({ e, form }) => applyRule(form, rule, { rootId: e.id, rank: e.rank, domain: e.domain, pos: e.pos, phonotactics: pt }).applied).length;
        const share = sample.length ? hit / sample.length : 0;
        const label = rule.label ?? rule.template ?? rule.id;
        // one change of each kind: two cluster simplifications read as one on the map
        if (share >= 0.03 && share <= 0.45 && !out.some((o) => o.label === label)) out.push({ rule, label, share });
    }
    return out;
}

/**
 * Where each change is heard: a line across the country at a random angle,
 * the change on one side. The line falls anywhere from an eighth of the
 * places in to an eighth from the far side, not only through the middle, so
 * the lines do not all cross at one point but bundle and fan as Europe's do
 * (31 Oct 2026: through the middle half they made a star of tiny dialects). `places` are
 * { name, lat, lon }; returns the changes with their line ({ angle, cut })
 * and, for each place, which changes it has.
 */
export function isoglosses(changes, places, seed) {
    const xs = places.map((p) => p.lon), ys = places.map((p) => p.lat);
    const cx = (Math.min(...xs) + Math.max(...xs)) / 2, cy = (Math.min(...ys) + Math.max(...ys)) / 2;
    const lines = changes.map((c, i) => {
        const r = derive(seed, 'isogloss', i);
        const angle = r.float(0, Math.PI);
        const along = places.map((p) => (p.lon - cx) * Math.cos(angle) + (p.lat - cy) * Math.sin(angle)).sort((a, b) => a - b);
        // the line falls at a place between the eighth and the seven-eighths, half way to the next, so both sides have places
        const q = r.float(0.125, 0.875) * (along.length - 1);
        const k = Math.min(along.length - 2, Math.max(0, Math.floor(q)));
        const cut = along.length > 1 ? (along[k] + along[k + 1]) / 2 : 0;
        const side = r.bool(0.5) ? 1 : -1;
        return { ...c, angle, cut, side, cx, cy };
    });
    const has = (p, l) => Math.sign((p.lon - l.cx) * Math.cos(l.angle) + (p.lat - l.cy) * Math.sin(l.angle) - l.cut) === l.side;
    return { lines, places: places.map((p) => ({ ...p, changes: lines.map((l, i) => (has(p, l) ? i : -1)).filter((i) => i >= 0) })) };
}

/** A word as a place says it: the standard with that place's changes, in order. */
export function localForm(form, lines, which, state, ctx = {}) {
    const pt = state.phonotactics;
    let f = markStress(form, pt);
    for (const i of which) {
        const res = applyRule(f, lines[i].rule, { phonotactics: pt, ...ctx });
        if (res.applied && res.segments.length) f = res.segments;
    }
    return { form: f, ipa: wordToIpa(f) };
}
