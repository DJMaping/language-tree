/**
 * Record the real calls the engine makes into chosen modules while it builds languages (engine/README.md, the
 * parity harness). A module hook puts a wrapper in front of each target module: every exported function is passed
 * through a recorder that snapshots its arguments with plain() BEFORE the call (some mutate them) and its result
 * after, and the original module (imported as `?orig`) does the work. Calls inside a module are not seen.
 *
 *   const { calls, world } = await capture(['phonology/phonotactics.js'], ['casan', 'old-dahen'], { syllabify: 400 });
 *   calls: Map fn -> [{fn, args, out}]  (args and out already plain)
 *
 * Which calls are kept: the first `cap/2`, then every k-th, up to `cap` per function (deterministic).
 */
import module from 'node:module';
import fs from 'node:fs';
import { fileURLToPath } from 'node:url';
import { plain, YEAR } from './plain.mjs';

export async function capture(targets, langIds, caps = {}, defaultCap = 200) {
    const calls = new Map();
    const seen = new Map();
    globalThis.__parityRecord = (fn, args, call) => {
        const i = seen.get(fn) || 0;
        seen.set(fn, i + 1);
        const cap = caps[fn] ?? defaultCap;
        const list = calls.get(fn) || [];
        const keep = list.length < cap && (i < cap / 2 || i % 37 === 0);
        if (!keep) return call();
        const snap = plain(args);
        let out;
        try { out = call(); } catch (e) { list.push({ fn, args: snap, out: { $throw: e.message } }); calls.set(fn, list); throw e; }
        list.push({ fn, args: snap, out: plain(out) });
        calls.set(fn, list);
        return out;
    };
    const wanted = (url) => !url.includes('?') && targets.some((t) => url.endsWith('/js/engine/' + t));
    module.registerHooks({
        resolve(spec, ctx, next) {
            const r = next(spec, ctx);
            return wanted(r.url) ? { ...r, url: r.url + '?parity-wrap', shortCircuit: true } : r;
        },
        load(url, ctx, next) {
            if (!url.endsWith('?parity-wrap')) return next(url, ctx);
            const base = url.slice(0, -'?parity-wrap'.length);
            const src = fs.readFileSync(fileURLToPath(base), 'utf8');
            const fns = [...src.matchAll(/^export function (\w+)/gm)].map((m) => m[1]);
            const consts = [...src.matchAll(/^export const (\w+)/gm)].map((m) => m[1]);
            let code = `import * as M from ${JSON.stringify(base + '?orig')};\nconst R = globalThis.__parityRecord;\n`;
            for (const f of fns) code += `export function ${f}(...a) { return R(${JSON.stringify(f)}, a, () => M.${f}(...a)); }\n`;
            for (const c of consts) code += `export const ${c} = M.${c};\n`;
            return { format: 'module', source: code, shortCircuit: true };
        },
    });
    const world = await import('../world.js');
    const states = new Map();
    for (const id of langIds) states.set(id, world.stateInWorld(id, YEAR));
    return { calls, world, states };
}
