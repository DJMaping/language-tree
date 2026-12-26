/**
 * What each family's derivation depends on, as a short fingerprint, so a
 * build can redo only the families that changed (DJ, 31 Oct 2026: rerolling a
 * language must not mean hours of regenerating everything).
 *
 * A family's languages come out of: its own boxes on the chart (with their
 * rerolls), its config in data/lang-config.json, the borrowings and the maps'
 * contacts that touch it, its donor languages' own lines (one step of
 * contact, as the app derives: scripts/world.js), the data every family reads (Lastnu's
 * words, the contact weights and typology, the tamed species, the lands, the
 * faiths, the evidence names, the pins) and the engine itself. Any of those
 * changing changes the fingerprint; nothing else does (a box's colour or a
 * note on the chart, say, still counts: it is in the box's JSON, and erring
 * that way costs a rebuild, never a stale one).
 *
 *   import { familyFingerprints, engineFingerprint } from './fingerprint.js';
 */

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const sha = (text) => crypto.createHash('sha1').update(text).digest('hex').slice(0, 16);
const readText = (rel) => { try { return fs.readFileSync(path.join(root, rel), 'utf8'); } catch { return ''; } };

/**
 * The files that make the words: js/engine/project.js and everything it
 * imports, followed through their own imports. A change to any of them
 * rebuilds everything; a file the derivation never reads (the scripts'
 * drawing, the speech, the people's names) changes nothing.
 */
export function engineFingerprint() {
    const seen = new Set();
    const visit = (file) => {
        if (seen.has(file) || !fs.existsSync(file)) return;
        seen.add(file);
        const text = fs.readFileSync(file, 'utf8');
        for (const m of text.matchAll(/(?:import|export)[^'"`;]*?from\s*['"](\.{1,2}\/[^'"]+)['"]|import\(\s*['"](\.{1,2}\/[^'"]+)['"]\s*\)/g)) visit(path.resolve(path.dirname(file), m[1] || m[2]));
    };
    visit(path.join(root, 'js/engine/project.js'));
    return sha([...seen].sort().map((f) => `${path.relative(root, f)}\n${fs.readFileSync(f, 'utf8')}`).join('\n'));
}

/** The data every family reads, hashed together. */
function sharedFingerprint() {
    return sha(['data/lastnu.json', 'data/history/contact.json', 'data/history/contact-typology.json', 'data/canon/domestication.json',
        'data/canon/environment.json', 'data/history/ground.json', 'data/history/positions.json', 'data/history/script-history.json', 'data/history/dialects.json', 'data/lang/index.json'].map(readText).join('\n'));
}

/**
 * Each configured family's fingerprint: { familyKey: hash }. `doc` and
 * `configs` are the chart and data/lang-config.json as read.
 */
export function familyFingerprints(doc, configs) {
    const byId = new Map(doc.languages.map((l) => [l.id, l]));
    const rootOf = (id) => { let c = byId.get(id); while (c?.parentId && byId.has(c.parentId)) c = byId.get(c.parentId); return c?.id; };
    const keyOfRoot = (rid) => (configs[rid] ? rid : byId.get(rid)?.uid && configs[byId.get(rid).uid] ? byId.get(rid).uid : null);
    const members = new Map();
    for (const l of doc.languages) { const r = rootOf(l.id); if (!members.has(r)) members.set(r, []); members.get(r).push(l); }
    const evidence = JSON.parse(readText('data/evidence.json') || '{}').families || {};
    // the languages a family's tamed species are borrowed from (data/canon/domestication.json): donors too
    const domestication = JSON.parse(readText('data/canon/domestication.json') || '{}').families || {};
    const lendersOf = (r) => Object.values(domestication).filter((f) => f.root === r || f.root === byId.get(r)?.uid).flatMap((f) => (f.later || []).flatMap((s) => s.lenders || []));
    const contact = JSON.parse(readText('data/history/contact.json') || '{}');
    const arrows = [...(doc.borrowings || []), ...(contact.map || []), ...(contact.borders || [])];
    const engine = engineFingerprint(), shared = sharedFingerprint();
    const own = new Map([...members].map(([r, ls]) => [r, JSON.stringify([...ls].sort((a, b) => a.id.localeCompare(b.id)))]));
    /**
     * What a donor language's state depends on within its own family: its
     * ancestors, and whatever lent to any of them inside the family, with
     * that lender's own line in turn.
     */
    const lineOf = (id, into) => {
        for (let n = byId.get(id); n && !into.has(n.id); n = byId.get(n.parentId)) {
            into.add(n.id);
            if (n.secondaryParentId) lineOf(n.secondaryParentId, into);
            for (const b of arrows) if (b.toId === n.id && byId.has(b.fromId) && rootOf(b.fromId) === rootOf(n.id)) lineOf(b.fromId, into);
        }
        return into;
    };
    const out = {};
    for (const [r, ls] of members) {
        const key = keyOfRoot(r);
        if (!key) continue;
        const ids = new Set(ls.map((l) => l.id));
        const touching = arrows.filter((b) => ids.has(b.toId) || ids.has(b.fromId)).map((b) => JSON.stringify(b)).sort();
        // its donors, one step: each donor language as it stands, which is its own line and what that line took
        // from its own family (a donor is derived without its own foreign contact), and its family's config
        const donorLangs = [...new Set([...arrows.filter((b) => ids.has(b.toId) && !ids.has(b.fromId) && byId.has(b.fromId)).map((b) => b.fromId),
            ...lendersOf(r).filter((id) => byId.has(id) && !ids.has(id))])];
        const deps = new Set();
        for (const d of donorLangs) lineOf(d, deps);
        const donorText = [...deps].sort().map((id) => JSON.stringify(byId.get(id))).join('\n')
            + [...new Set([...deps].map((id) => keyOfRoot(rootOf(id))))].sort().map((k) => JSON.stringify(configs[k] ?? null) + JSON.stringify(evidence[k] ?? null)).join('\n');
        out[key] = sha([engine, shared, own.get(r), JSON.stringify(configs[key]), JSON.stringify(evidence[key] ?? null), readText(`data/lang/${key}.lang.json`), touching.join('\n'),
            donorText].join('\n\u0001'));
    }
    return out;
}
