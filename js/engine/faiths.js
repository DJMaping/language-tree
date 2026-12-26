/**
 * Andah's seven religions: which faith each denomination on DJ's religion map
 * belongs to (memory: religion-taxonomy; DJ, 29 Oct 2026), and the colour DJ
 * gives each faith on his maps (DJ, 21 Dec 2026). Shared by the script history
 * build (scripts/build-script-history.js) and the Liturgical languages view.
 */

import { dict } from './own.js';

export const DENOMINATION = dict({ Therameth: 'Kallimethra', Anakalli: 'Kallimethra', Doxis: 'Kallimethra', Suyuwira: 'Kallimethra', Kayamuya: 'Kallimethra', Oruun: 'Kelhari', 'Kelhari Veth': 'Kelhari', Thimoruun: 'Kelhari', 'Imarel Suun': 'Imarel', Rhov: 'Imarel', Tavessi: 'Imarel', 'Zovael Karesh': 'Imarel', Selvaeth: 'Imarel', Thurvael: 'Imarel', Vimanu: 'Passanu', 'Passanu Dera': 'Passanu', Anuthipa: 'Passanu', Cuetl: 'Tzinalli', Omitztli: 'Tzinalli', Paramaran: 'Srivandha', Bhavandi: 'Srivandha', 'Karmav Liao': 'Srivandha', Thessovai: 'Thessovai' });

/** DJ's map colours, 21 Dec 2026: Kallimethra purple, Kelhari blue, Imarel yellow, Passanu cyan, Tzinalli red, Srivandha green, Thessovai orange. */
export const FAITH_COLOUR = dict({ Kallimethra: '#7d4bb5', Kelhari: '#2f62c8', Imarel: '#e2c22e', Passanu: '#2bbcd0', Tzinalli: '#cf3030', Srivandha: '#3c9a47', Thessovai: '#e5832c' });

/** A state's faiths from the religion map's denominations: { faith: share }, largest first. */
export function faithsOf(people) {
    const sh = {};
    for (const [den, x] of Object.entries(people || {})) { const f = DENOMINATION[den]; if (f) sh[f] = (sh[f] || 0) + x; }
    return Object.fromEntries(Object.entries(sh).sort((a, b) => b[1] - a[1]));
}
