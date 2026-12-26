/**
 * Regional word layers (DJ, 21 Dec 2026, Raledrian): a country whose towns
 * were settled by different peoples keeps their words in different
 * proportions long after one standard is written. Northern English says
 * beck, bairn and kirk where the south says stream, child and church (the
 * Danelaw's Norse; Wakelin 1972, Upton & Widdowson 2006); Quebec French and
 * the French of France part on the everyday words their settlers brought.
 *
 * Input: the standard's live entries, a town's share of its vocabulary from
 * a donor layer (data/history/regional-layers.json), and the donor's own
 * words for meanings the standard never borrowed. A loan sits beside the
 * native word it doubles (lexicon/replacement.js) until one wins; where the
 * standard has both, a town says the donor's with its share. Where the
 * standard has only its native word and the town's share is above the
 * standard's, the donor's word takes over some of those meanings. Which
 * words is one draw per meaning, shared by every town, so the words a 60%
 * town uses are also used by an 80% town: the layers nest, as the isoglosses
 * of words bundle. Core words resist: a town takes a donor word for a core
 * meaning half as readily (the Swadesh words are the hardest to borrow;
 * Tadmor, Haspelmath & Taylor 2010). Its own stream; changes no word of the
 * standard.
 */

import { derive } from '../rng.js';

/** The standard's share of words from the donor (`isDonor(entry.loan.from)`), over its live entries. */
export function standardShare(state, isDonor) {
    const live = state.entries.filter((e) => !e.retired && !e.paradigm && e.form?.length);
    if (!live.length) return 0;
    return live.filter((e) => e.loan && isDonor(e.loan.from)).length / live.length;
}

/** One meaning's draw in [0, 1), the same for every town of a language. */
function draw(seed, gloss, layer) {
    return derive(seed, 'regional', layer, gloss).float(0, 1);
}

/**
 * The word a town uses for one meaning. `native`/`donor`: the standard's live
 * native entry and its live loan from the layer's donor for the meaning (either
 * may be null). `layers`: [{ id, share, standard, donorForm }], donorForm(gloss)
 * giving the donor's own form or null. Returns { form, layer, entry } or null for
 * the standard's usual word.
 */
export function townWord(gloss, byLayer, layers, seed, core = false) {
    for (const L of layers) {
        const { native, donor } = byLayer(L.id);
        const r = draw(seed, gloss, L.id);
        if (native && donor) return r < L.share ? { form: donor.form, layer: L.id, entry: donor } : { form: native.form, layer: null, entry: native };
        if (native && !donor && L.share > L.standard) {
            const p = ((L.share - L.standard) / Math.max(1e-9, 1 - L.standard)) * (core ? 0.5 : 1);
            if (r < p) {
                const f = L.donorForm(gloss);
                if (f?.length) return { form: f, layer: L.id, entry: null };
            }
        }
    }
    return null;
}
