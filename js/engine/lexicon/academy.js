/**
 * What a language academy would rule on (DJ, 21 Dec 2026): the foreign words
 * that came into its language since a year, and the home word it would put in
 * each one's place. Reads the language as it is; changes no word.
 *
 * - A meaning the language still has its own word for: the academy names that
 *   word (as French courriel was put forward against e-mail).
 * - A modern thing it only has a foreign word for: a compound of its own
 *   words, by the calque Earth's purists used (lexicon/modern.js MODERN), as
 *   Icelandic and Turkish coined theirs.
 * - Neither: the word stays, as most of the foreign words an academy condemns
 *   do.
 *
 * Words from the language's own dialects are not foreign and are left out.
 */

import { MODERN } from './modern.js';
import { markStress, syllabify, repairHiatus } from '../phonology/phonotactics.js';
import { wordToIpa } from '../features.js';

const live = (e) => !e.retired && !e.paradigm && e.form?.length;
const CALQUE = new Map(MODERN.map((m) => [m.gloss, m]));
/** The derived forms' own names ("little duck", "one who enters"): their base word is the one ruled on. */
const plain = (e) => !e.derivedFrom && !/^(one who|the act of|of or like|place of|thing for|cause to|little|great|without) |collectively$/.test(e.gloss);

/** A compound of the language's own words, the first cut to two syllables, as lexicon/modern.js builds them. */
function compound(state, a, b) {
    const syl = syllabify(a.form, state.phonotactics);
    const first = syl.length > 2 ? syl.slice(0, 2).flatMap((x) => [...x.onset, ...x.nucleus, ...x.coda]) : a.form;
    return markStress(repairHiatus([...first, ...b.form], state.phonotactics), state.phonotactics);
}

/**
 * @param state  the language's state (project.stateOf)
 * @param since  the first year whose foreign words are ruled on
 * @returns [{ foreign, from, year, ruling: 'own'|'coined'|'kept', entry?, form?, ipa?, parts?, analogue? }],
 *          one per meaning, commonest first
 */
export function rulings(state, since) {
    // foreign: another people's word, in the window. An older loan has long been home (no one hears "wine" as Latin), and a
    // learned word is the language's own ancestor's, which academies draw on rather than strike out.
    const isForeign = (e) => e.loan && e.loan.kind !== 'dialect' && !String(e.loan.borrowingId).startsWith('learned:') && (e.enteredAt ?? e.loan.year) >= since;
    const own = new Map();
    for (const e of state.entries) if (live(e) && !isForeign(e) && !own.has(e.gloss)) own.set(e.gloss, e);
    const seen = new Set();
    const out = [];
    const foreign = state.entries
        .filter((e) => live(e) && isForeign(e) && plain(e))
        .sort((x, y) => x.rank - y.rank);
    for (const e of foreign) {
        if (seen.has(e.gloss)) continue;
        seen.add(e.gloss);
        const row = { foreign: e, from: e.loan.from, year: e.enteredAt ?? e.loan.year };
        const home = own.get(e.gloss);
        if (home && home.ipa !== e.ipa) { out.push({ ...row, ruling: 'own', entry: home }); continue; }
        const m = CALQUE.get(e.gloss);
        const parts = m?.calque.map((g) => own.get(g));
        if (parts?.every(Boolean)) {
            const form = compound(state, parts[0], parts[1]);
            out.push({ ...row, ruling: 'coined', form, ipa: wordToIpa(form), parts, analogue: m.analogue });
        } else out.push({ ...row, ruling: 'kept' });
    }
    return out;
}

/**
 * The language's own word that has all of these meanings at once, by sound:
 * { ipa, entries (one per gloss) } or null. For the famous mistranslations.
 */
export function oneWordFor(state, glosses) {
    const byGloss = glosses.map((g) => state.entries.filter((e) => live(e) && !e.loan && e.gloss === g));
    for (const first of byGloss[0]) {
        const entries = [first];
        for (const list of byGloss.slice(1)) { const e = list.find((x) => x.ipa === first.ipa); if (e) entries.push(e); }
        if (entries.length === glosses.length) return { ipa: first.ipa, entries };
    }
    return null;
}
