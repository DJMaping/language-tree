/**
 * Shared by the parity exporters (engine/README.md): turn engine values into plain JSON the Rust side reads.
 * A Map becomes [...map] (an array of [key, value] pairs), a Set an array; functions are dropped; everything else
 * is as JSON.stringify writes it (NaN and Infinity become null, -0 becomes 0, undefined keys vanish).
 */
import fs from 'node:fs';
import path from 'node:path';

/**
 * `--year=1765`: derive every language as the app has it at that year (scripts/world.js `stateInWorld(id, year)`: its
 * loans in; with no year a state has none), and write to `<module>-y1765.json` beside the plain run. An exporter
 * passes `YEAR` to `stateInWorld`; undefined (no flag) is the original run.
 */
const yearArg = process.argv.find((a) => a.startsWith('--year='));
export const YEAR = yearArg ? Number(yearArg.slice('--year='.length)) : undefined;

export function plain(x) {
    if (x instanceof Map) return [...x].map(([k, v]) => [plain(k), plain(v)]);
    if (x instanceof Set) return [...x].map(plain);
    if (Array.isArray(x)) return x.map((v) => (typeof v === 'function' ? null : plain(v)));
    if (x && typeof x === 'object') {
        const o = {};
        for (const [k, v] of Object.entries(x)) if (typeof v !== 'function' && v !== undefined) o[k] = plain(v);
        return o;
    }
    return x;
}

/** Run one case: its output, or {$throw: message} if the JS throws. */
export function run(fn, args, f) {
    try { return { fn, args: plain(args), out: plain(f(...args)) }; } catch (e) { return { fn, args: plain(args), out: { $throw: e.message } }; }
}

/** Write an export: {module, cases}. */
export function write(module, cases, file) {
    const out = file || path.join('target/engine-parity', YEAR === undefined ? `${module}.json` : `${module}-y${YEAR}.json`);
    fs.mkdirSync(path.dirname(out), { recursive: true });
    fs.writeFileSync(out, JSON.stringify({ module, cases }));
    console.log(`${module}: ${cases.length} cases -> ${out}`);
}
