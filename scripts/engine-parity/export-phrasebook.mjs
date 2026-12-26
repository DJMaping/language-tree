/**
 * Parity export for js/engine/text/phrasebook.js (pure data): node scripts/engine-parity/export-phrasebook.mjs [out.json]
 */
import { PHRASEBOOK, CONVERSATIONS, PHRASEBOOK_NUMBERS } from '../../js/engine/text/phrasebook.js';
import { run, write } from './plain.mjs';

const cases = [
    run('PHRASEBOOK', [], () => PHRASEBOOK),
    run('CONVERSATIONS', [], () => CONVERSATIONS),
    run('PHRASEBOOK_NUMBERS', [], () => PHRASEBOOK_NUMBERS),
];
write('phrasebook', cases, process.argv[2]);
