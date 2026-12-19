/**
 * engine/src/types.rs round trip: real language states (scripts/world.js, derived exactly as the app does) as plain
 * JSON; the Rust side reads each into `LangState` and writes it back, which must give the same text.
 *   node scripts/engine-parity/export-types.mjs [out.json] [--lang a,b,...]
 */
import { stateInWorld } from '../world.js';
import { plain, write } from './plain.mjs';

const li = process.argv.indexOf('--lang');
const ids = li > 0 ? process.argv[li + 1].split(',') : ['casan', 'old-dahen', 'proto-dahen-kino'];
const cases = [];
for (const id of ids) {
    const st = plain(stateInWorld(id));
    cases.push({ fn: 'langState', args: [id], out: st });
}
write('types', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
