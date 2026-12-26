/**
 * Where a language is spoken today, for the map views that colour a country
 * by one language's number (How different are they, Spread of words).
 *
 * A country's main language is the one the Typology maps use: its official
 * language with the most native speakers, else a living language of the
 * branch DJ's map gives the majority, else its colonial language. A language
 * with no country of its own (a proto-language, a dead stage) is placed where
 * its living descendants are, and a descendant-less one where its mother is.
 */

import { majorityBranch } from './geo.js';

/** country -> { id, how } for every country of the map that has a living main language in `has`. */
export function mainLanguages({ doc, shapes, atlas, model }, has) {
    const S = atlas.states;
    const officialIn = new Map();
    for (const l of doc.languages) for (const a of l.areas || []) {
        if (!has(l.id)) continue;
        if (!officialIn.has(a.state)) officialIn.set(a.state, []);
        officialIn.get(a.state).push({ id: l.id, role: a.role, l1: l.speakers?.l1 ?? 0 });
    }
    const branchNode = new Map();
    for (const f of doc.families || []) for (const b of f.branches || []) branchNode.set(b.name, b.nodeId);
    const kids = new Map();
    for (const l of model.languages) { if (!kids.has(l.parentId)) kids.set(l.parentId, []); kids.get(l.parentId).push(l.id); }
    const livingUnder = (nodeId) => {
        const out = [];
        const walk = (id) => {
            const k = kids.get(id) || [];
            if (!k.length && has(id) && model.byId.get(id)?.died == null) out.push(id);
            for (const c of k) walk(c);
        };
        if (nodeId) walk(nodeId);
        return out;
    };
    const mainOf = new Map();
    for (const country of Object.keys(shapes.shapes)) {
        const list = officialIn.get(country) || [];
        const pick = (role) => list.filter((o) => o.role === role).sort((a, b) => b.l1 - a.l1)[0]?.id;
        let id = pick('official') || null;
        let how = 'official language';
        if (!id) {
            const under = livingUnder(branchNode.get(majorityBranch(S[country])));
            if (under.length) { id = under[0]; how = 'a language of the majority branch'; }
        }
        if (!id) { id = pick('colonial') || null; how = 'colonial language'; }
        if (id) mainOf.set(country, { id, how });
    }
    return mainOf;
}

/** Area-weighted centre of a country's biggest piece, [lon, lat]. */
export function centroids(shapes) {
    const out = new Map();
    for (const [name, parts] of Object.entries(shapes.shapes)) {
        let best = null;
        for (const ring of parts) {
            let a = 0, cx = 0, cy = 0;
            for (let i = 0; i < ring.length; i++) {
                const [x0, y0] = ring[i], [x1, y1] = ring[(i + 1) % ring.length];
                const f = x0 * y1 - x1 * y0;
                a += f; cx += (x0 + x1) * f; cy += (y0 + y1) * f;
            }
            if (!best || Math.abs(a) > Math.abs(best.a)) best = { a, cx, cy, ring };
        }
        if (!best) continue;
        out.set(name, Math.abs(best.a) > 1e-9 ? [best.cx / (3 * best.a), best.cy / (3 * best.a)]
            : [best.ring.reduce((s, p) => s + p[0], 0) / best.ring.length, best.ring.reduce((s, p) => s + p[1], 0) / best.ring.length]);
    }
    return out;
}

/**
 * A function id -> [lon, lat] | null: the centre of the countries a language is the main language of
 * or has canon areas in; for a language without any, its living descendants'; failing that its mother's.
 */
export function locator({ doc, shapes, model }, mainOf) {
    const cen = centroids(shapes);
    const countriesOf = new Map();
    for (const [c, m] of mainOf) { if (!countriesOf.has(m.id)) countriesOf.set(m.id, []); countriesOf.get(m.id).push(c); }
    for (const l of doc.languages) {
        if (countriesOf.has(l.id)) continue;
        const own = (l.areas || []).map((a) => a.state).filter((s) => cen.has(s));
        if (own.length) countriesOf.set(l.id, own);
    }
    const kids = new Map();
    for (const l of model.languages) { if (!kids.has(l.parentId)) kids.set(l.parentId, []); kids.get(l.parentId).push(l.id); }
    const memo = new Map();
    const mean = (cs) => {
        // the centre of the main cluster: the median of the centroids is steadier than the mean where a colonial language spans oceans
        const xs = cs.map((c) => cen.get(c)[0]).sort((a, b) => a - b), ys = cs.map((c) => cen.get(c)[1]).sort((a, b) => a - b);
        return [xs[xs.length >> 1], ys[ys.length >> 1]];
    };
    const countriesDown = (id, depth = 0) => {
        if (countriesOf.has(id)) return countriesOf.get(id);
        if (depth > 12) return [];
        return (kids.get(id) || []).flatMap((k) => countriesDown(k, depth + 1));
    };
    return (id) => {
        if (memo.has(id)) return memo.get(id);
        let cs = countriesDown(id).filter((c) => cen.has(c));
        let at = id;
        while (!cs.length && at) { at = model.byId.get(at)?.parentId; if (at) cs = countriesDown(at).filter((c) => cen.has(c)); }
        const p = cs.length ? mean(cs) : null;
        memo.set(id, p);
        return p;
    };
}
