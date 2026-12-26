/**
 * The Rust engine (js/engine.wasm) for the builds: the world scripts/world.js derives, derived by Rust in Node, and
 * each language's state turned back into the JS engine's shapes (js/rust-project.js `revive`). It takes its maths
 * from Node, so it gives the words the JS engine gives in Node.
 *
 *   const world = await openRustWorld({ stamps });      stamps: { engine, families } (scripts/fingerprint.js), or none
 *   world.project(rootId).stateOf('kaastini')
 *   world.save()                                        what it worked out, into data/cache/ (nothing without stamps)
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadEngine } from '../js/engine-wasm.js';
import { LAZY, revive, sounds } from '../js/rust-project.js';
import { mergeFamilyCache } from './cs-cache.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const toMap = (a) => (Array.isArray(a) ? new Map(a) : a);

export async function openRustWorld({ stamps = null } = {}) {
    const read = (rel) => { try { return fs.readFileSync(path.join(root, rel), 'utf8'); } catch { return null; } };
    const engine = await loadEngine({ read });
    const doc = JSON.parse(read('data/languages.json'));
    const model = { byId: new Map(doc.languages.map((l) => [l.id, l])) };
    engine.call('world.open', stamps ? { stamps } : {});

    /** A state with its large parts (LAZY) fetched when first read; not memoised, so a caller that is done with one frees it. */
    function state(id, year) {
        const at = year == null ? {} : { year };
        const st = revive(sounds(JSON.parse(engine.callText('world.state', { id, omit: LAZY, compact: true, ...at }))), model);
        if (st) for (const k of LAZY) {
            let v, had = false;
            Object.defineProperty(st, k, {
                configurable: true, enumerable: true,
                get() {
                    if (!had) {
                        const got = sounds(JSON.parse(engine.callText('world.state', { id, keys: [k], compact: true, ...at })) || {})[k];
                        v = k === 'histories' ? toMap(got || []) : k === 'founding' ? revive(got, model) : got;
                        had = true;
                    }
                    return v;
                },
                set(x) { v = x; had = x != null; },
            });
        }
        return st;
    }

    return {
        engine,
        project: () => ({
            rust: true,
            stateOf: (id) => state(id, null),
            lineageAtYear: (id, year) => state(id, year),
            foundingOf: (id) => state(id, null)?.founding ?? null,
            nodeOf: (id) => model.byId.get(id),
        }),
        save() {
            if (!stamps) return;
            for (const [family, { edges = {}, events = {} }] of Object.entries(engine.call('world.storeUpdates', null) || {})) {
                if (Object.keys(edges).length || Object.keys(events).length) mergeFamilyCache(family, stamps.engine, stamps.families?.[family] ?? null, { edges, events });
            }
        },
    };
}
