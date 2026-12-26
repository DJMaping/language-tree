/**
 * Writes the Rust copies of the data tables of js/engine/text/proverbs.js and js/engine/text/poetry.js as JSON
 * (engine/README.md), from the JS modules themselves, so the port reads the JS's own values in the JS's own key
 * order. Rerun after editing a table:
 *   node scripts/engine-parity/gen-verse-data.mjs
 *     -> engine/src/text/proverbs_data.json, engine/src/text/poetry_data.json
 */
import fs from 'node:fs';
import * as PROVERBS from '../../js/engine/text/proverbs.js';
import * as POETRY from '../../js/engine/text/poetry.js';

const proverbs = { TYPES: { ...PROVERBS.TYPES }, SLOTS: { ...PROVERBS.SLOTS }, PROVERBS: PROVERBS.PROVERBS, SOURCES: PROVERBS.SOURCES };
const poetry = {
    DEVICES: { ...POETRY.DEVICES }, SOURCES: POETRY.SOURCES, RHYME: POETRY.RHYME, TONAL_SHARE: POETRY.TONAL_SHARE, LONG_SHARE: POETRY.LONG_SHARE,
    PARALLEL_SHARE: POETRY.PARALLEL_SHARE, THEMES: POETRY.THEMES, DYADS: POETRY.DYADS,
};
fs.writeFileSync('engine/src/text/proverbs_data.json', JSON.stringify(proverbs, null, 1) + '\n');
fs.writeFileSync('engine/src/text/poetry_data.json', JSON.stringify(poetry, null, 1) + '\n');
console.log('proverbs', Object.keys(proverbs).length, 'tables, poetry', Object.keys(poetry).length);
