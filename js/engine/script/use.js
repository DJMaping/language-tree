/**
 * Text in its script: which script a language wrote in a given year, and
 * a translated passage written in it (DJ, 29 Oct 2026: the text writing,
 * after the scripts).
 *
 * The script history (data/history/script-history.json, built by
 * scripts/build-script-history.js) says which script line each language
 * took up and when, and for what reason: its own, its rulers', its faith's,
 * a neighbour's, its mother's. The stage in force in a year is found along
 * that line: up from the line's modern stage until one is old enough, then
 * down again along the branch the language's own ancestors wrote, as a
 * daughter keeps writing the current form of her mother's script. Without
 * a history, a language writes the latest stage it or its nearest ancestor
 * used.
 */

import { hydrate } from './strokes.js';
import { writeWord, wordSvg } from './write.js';
import { adaptStage } from './adapt.js';
import { turnOnAdoption } from './direction.js';

let cache = null;

/**
 * A save in the Scripts window (DJ's own hand) rewrites data/scripts.json:
 * every window that keeps the scripts forgets them on this event and reads
 * them again when next drawn.
 */
export const SCRIPTS_CHANGED = 'andah:scripts-changed';
export function forgetScripts() { cache = null; }
if (typeof window !== 'undefined') window.addEventListener(SCRIPTS_CHANGED, forgetScripts);

/** data/scripts.json (with the script history beside it, where built), loaded once, word-sign stages ready to draw. */
export async function loadScripts(url = 'data/scripts.json', historyUrl = 'data/history/script-history.json') {
    if (!cache) {
        const res = await fetch(url, { cache: 'no-store' });
        if (!res.ok) return null;
        cache = await res.json();
        for (const st of cache.stages) if (st.logographic) hydrate(st);
        try { const h = await fetch(historyUrl, { cache: 'no-store' }); if (h.ok) cache.history = await h.json(); } catch { /* no history: the fallback rule */ }
    }
    return cache;
}

const ancestorsOf = (langId, parentOf) => { const out = new Set(); for (let id = langId, n = 0; id && n < 40; id = parentOf(id), n++) { if (out.has(id)) break; out.add(id); } return out; };

/**
 * The stage of a script line in force in `year` for a language: from the
 * event's modern stage (`tip`) up until a stage is old enough, no higher
 * than the line's first stage; then down the branches, the one the
 * language's own ancestors wrote first, else the one towards the tip.
 */
export function stageInForce(data, ev, year, langId, parentOf) {
    const byId = data._byId || (data._byId = new Map(data.stages.map((s) => [s.id, s])));
    const kidsOf = data._kids || (data._kids = (() => { const m = new Map(); for (const s of data.stages) { if (!m.has(s.parent)) m.set(s.parent, []); m.get(s.parent).push(s); } return m; })());
    const onLine = (s) => s && (s.line === ev.line || !ev.line);
    let s = byId.get(ev.tip) || byId.get(ev.line);
    if (!s) return null;
    const towardTip = new Set(); for (let t = byId.get(ev.tip); t; t = byId.get(t.parent)) towardTip.add(t.id);
    while (s.year > year && byId.get(s.parent) && onLine(byId.get(s.parent))) s = byId.get(s.parent);
    if (s.year > year) return null;   // the line did not exist yet
    const mine = ancestorsOf(langId, parentOf);
    for (;;) {
        const kids = (kidsOf.get(s.id) || []).filter((k) => k.year <= year && onLine(k));
        if (!kids.length) return s;
        s = kids.find((k) => k.users.some((u) => mine.has(u.lang))) || kids.find((k) => towardTip.has(k.id)) || kids[0];
    }
}

/**
 * The stage a language wrote in `year`, with whose script it is (`via`) and
 * why. With a history, a language no event reaches is unwritten (null).
 * Given the language's `state`, the stage is the one it writes: a script taken
 * up from another people bent to its sounds (adapt.js).
 */
export function scriptOf(data, langId, year, parentOf, state = null) {
    const r = scriptOfRaw(data, langId, year, parentOf);
    if (!r || !state) return r;
    const turn = turnOf(data, langId, r);
    return { ...r, stage: adaptStage(r.stage, state, undefined, { turn }), ...(turn ? { turn } : {}) };
}

/** Reasons a people takes up another's script (data/history/script-history.json), as against its own or its forebears'. */
const ADOPTED = new Set(['rule', 'neighbour', 'colony', 'religion']);
export const TURN_SEED = 'script-direction/0001';
/**
 * Whether the language writes its script turned round (direction.js): the
 * people that took the line up, this language or the forebear it has it
 * from, drew once, by the age of the stage it took. A people writing its
 * faith's script in the faith's homeland (the event's `homeland`,
 * scripts/build-script-history.js) took it from no one, so never turns it.
 */
function turnOf(data, langId, r) {
    const h = data.history?.languages;
    if (!h || !r.since) return null;
    let lang = langId, ev = (h[langId] || []).filter((e) => e.year <= r.since).pop();
    for (let n = 0; ev && !ev.homeland && ev.reason === 'family' && ev.via && n < 30; n++) {
        const up = (h[ev.via] || []).filter((e) => e.line === ev.line && e.year <= ev.year).pop();
        if (!up) break;
        lang = ev.via; ev = up;
    }
    if (!ev || ev.homeland || !ADOPTED.has(ev.reason)) return null;
    const byId = data._byId || (data._byId = new Map(data.stages.map((s) => [s.id, s])));
    const taken = stageInForce(data, ev, ev.year, lang, () => null) || byId.get(ev.tip);
    return turnOnAdoption(taken, `${ev.line}|${lang}`, TURN_SEED);
}
function scriptOfRaw(data, langId, year, parentOf) {
    const h = data.history?.languages;
    if (h) {
        const events = (h[langId] || []).filter((e) => e.year <= year);
        if (!events.length) return null;
        const ev = events[events.length - 1];
        const stage = stageInForce(data, ev, year, langId, parentOf);
        return stage ? { stage, via: ev.reason === 'own' ? langId : ev.via ?? langId, reason: ev.reason, since: ev.year } : null;
    }
    const seen = new Set();
    for (let id = langId; id && !seen.has(id); id = parentOf(id)) {
        seen.add(id);
        const own = data.stages.filter((s) => s.year <= year && s.users.some((u) => u.lang === id && u.from <= year && !(u.until <= year)));
        if (own.length) return { stage: own.sort((a, b) => b.year - a.year)[0], via: id, reason: id === langId ? 'own' : 'family' };
    }
    return null;
}

/**
 * Translated words (the translator's: each with its form and the entry it
 * came from) written in a stage: one written word per word, the entry's
 * gloss naming the word-sign where the script has them. A word with no
 * sounds (a name as the translator gives it, or a word the language lacks,
 * in angle brackets) is left out: a caller that wants a name written reads
 * it in the language's sounds first (text/places.js readName).
 */
export function writePassage(stage, state, words) {
    stage = adaptStage(stage, state);
    const byId = new Map(state.entries.map((e) => [e.id, e]));
    return words.filter((w) => w.form?.length).map((w, i) => writeWord(stage, w.form, byId.get(w.entryId)?.gloss ?? null, state.phonotactics, { capital: i === 0 && !!stage.bicameral, domain: byId.get(w.entryId)?.domain ?? null }))
        .filter((x) => x.length);
}

export { wordSvg };
