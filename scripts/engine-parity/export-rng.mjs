/** Parity export for js/engine/rng.js: node scripts/engine-parity/export-rng.mjs [out.json] */
import { derive, hashString, zipfWeight } from '../../js/engine/rng.js';
import { run, write } from './plain.mjs';

const cases = [];
const g = derive('parity', 'rng', 'inputs');
const strs = ['', 'a', 'arten', 'dahen-kino/4f2a', 'ʈ͡ʂʰ', 'é', '𝄞clef', 'x\u0000y'];
for (let i = 0; i < 200; i++) strs.push(Array.from({ length: g.int(0, 12) }, () => String.fromCharCode(g.int(32, 0x2fff))).join(''));
for (const s of strs) cases.push(run('hashString', [s], hashString));
for (let i = 0; i < 300; i++) { const r = g.int(0, 5000), s = g.float(0.5, 1.5), q = g.float(0, 4); cases.push(run('zipfWeight', [r, s, q], zipfWeight)); }
const arr = [3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5];
for (let k = 0; k < 400; k++) {
    const parts = [`fam${k % 17}`, k % 3 ? `lang-${k}` : k * 1.5, ['ruleset', 'syntax', 'environment'][k % 3], k % 5 ? 1e21 * (k % 2) : -0.000001 * k];
    const ops = [];
    for (let j = 0; j < 30; j++) {
        const t = g.int(0, 10);
        ops.push([
            ['next'], ['float', -2.5, 7], ['int', -3, g.int(0, 40)], ['bool', g.bool() ? null : g.float(0, 1)], ['pick', arr.slice(0, g.int(0, 11))],
            ['pickWeighted', arr.map((x, i) => (i % 4 ? x : 0)).slice(0, g.int(0, 11))], ['shuffle', arr], ['sample', arr, g.int(-1, 13)],
            ['gaussian', g.float(-5, 5), g.float(0, 3)], ['lognormal', 0.3], ['aboutInt', 4, 2, g.bool() ? null : 1, g.bool() ? null : 8],
        ][t]);
    }
    cases.push(run('stream', [parts, ops], (p, o) => {
        const r = derive(...p);
        const out = [r.seedLabel];
        for (const [op, a, b, c, d] of o) {
            if (op === 'pickWeighted') { const v = r.pickWeighted(a, (x) => x); out.push(v ?? null); continue; }
            if (op === 'bool') { out.push(a == null ? r.bool() : r.bool(a)); continue; }
            if (op === 'aboutInt') { out.push(r.aboutInt(a, b, c ?? -Infinity, d ?? Infinity)); continue; }
            const v = r[op](a, b, c, d);
            out.push(v === undefined ? null : v);
        }
        return out;
    }));
}
write('rng', cases, process.argv[2]);
