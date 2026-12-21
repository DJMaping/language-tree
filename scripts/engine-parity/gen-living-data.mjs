/**
 * Writes the Rust copies of the tables of lexicon/court.js, lexicon/calendar.js (old months), text/land-sayings.js
 * and text/lessons.js as JSON, from the JS modules themselves. Rerun after editing a table:
 *   node scripts/engine-parity/gen-living-data.mjs   -> engine/src/text/living_data.json
 */
import fs from 'node:fs';
import { COURTS, DOINGS, BODY, PICTURES } from '../../js/engine/lexicon/court.js';
import { OLD_CALENDARS, OLD_MONTHS } from '../../js/engine/lexicon/calendar.js';
import { THOUGHTS } from '../../js/engine/text/land-sayings.js';
import { LIKE, HOW, ORDER, POLAR, NOT, STRESS } from '../../js/engine/text/lessons.js';

const out = { COURTS, DOINGS, BODY, PICTURES: { ...PICTURES }, OLD_CALENDARS, OLD_MONTHS, THOUGHTS, LIKE, HOW, ORDER, POLAR, NOT, STRESS };
fs.writeFileSync('engine/src/text/living_data.json', JSON.stringify(out, null, 1) + '\n');
console.log(Object.keys(out).length, 'tables');
