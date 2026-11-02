/**
 * What a family's derivation worked out that need not be worked out again
 * (2 Nov 2026, DJ: "everything's taking ages to load"), one file a family in
 * data/cache/changesets/<family>.json, for the scripts (scripts/world.js) and
 * the app (server.js /api/cache/changesets) alike:
 *
 *   edges    its languages' generated sound changes, kept while the engine is
 *            the same (each is reused only for the very edge, config and
 *            parent it was made for: js/engine/project.js cachedEdges);
 *   events   its contact (the loans and the grammar a donor lent), kept while
 *            the family's fingerprint is the same: that covers its donors'
 *            own lines, which a contact's signature cannot see.
 *
 * A key holds up to four variants (a language derived as a donor and in full).
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
export const CS_DIR = path.join(root, 'data', 'cache', 'changesets');

export function readFamilyCache(family, engine, fingerprint) {
    try {
        const j = JSON.parse(fs.readFileSync(path.join(CS_DIR, `${family}.json`), 'utf8'));
        if (j.engine !== engine) return { edges: {}, events: {} };
        return { edges: j.edges || {}, events: fingerprint && j.fingerprint === fingerprint ? j.events || {} : {} };
    } catch { return { edges: {}, events: {} }; }
}

export function mergeFamilyCache(family, engine, fingerprint, { edges = {}, events = {} }) {
    const kept = readFamilyCache(family, engine, fingerprint);
    const merge = (into, more, ok) => { for (const [k, v] of Object.entries(more || {})) if (ok(v)) into[k] = [v, ...[into[k] || []].flat().filter((x) => x?.sig !== v.sig)].slice(0, 4); };
    merge(kept.edges, edges, (v) => v?.sig && v?.cs);
    merge(kept.events, events, (v) => v?.sig && v?.out);
    fs.mkdirSync(CS_DIR, { recursive: true });
    const file = path.join(CS_DIR, `${family}.json`), tmp = `${file}.${process.pid}.tmp`;
    fs.writeFileSync(tmp, JSON.stringify({ engine, fingerprint, edges: kept.edges, events: kept.events }));
    fs.renameSync(tmp, file);
}
