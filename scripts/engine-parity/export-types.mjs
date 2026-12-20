/**
 * engine/src/types.rs round trip: real language states (scripts/world.js, derived exactly as the app does) as plain
 * JSON; the Rust side reads each into `LangState` and writes it back, which must give the same text.
 *   node --max-old-space-size=8000 scripts/engine-parity/export-types.mjs [out.json] [--lang a,b,...]   (about 3 min)
 */
import { stateInWorld } from '../world.js';
import { plain, write } from './plain.mjs';

const li = process.argv.indexOf('--lang');
// 23 derived languages (protos, stages, branches across the families) and Lastnu, which is built, not derived
const ALL = ['casan', 'old-dahen', 'proto-dahen-kino', 'lastnu', 'proto-alzuria-ayuman', 'western-alzurian', 'vestorian', 'qefih', 'proto-tainabide',
    'hujan', 'lycroan', 'xuqilinese', 'atirhan-dahen', 'ashi-ywa', 'jotoro', 'kajitans', 'sunsokuan', 'jathuan', 'toroait', 'rovik-emaran',
    'kovasi-misosn', 'wiskot-sursian', 'vurekh-anymnan', 'remaam-jathuan'];
const ids = li > 0 ? process.argv[li + 1].split(',') : ALL;
const cases = [];
for (const id of ids) {
    const st = plain(stateInWorld(id));
    cases.push({ fn: 'langState', args: [id], out: st });
}
write('types', cases, process.argv[2] && !process.argv[2].startsWith('--') ? process.argv[2] : undefined);
