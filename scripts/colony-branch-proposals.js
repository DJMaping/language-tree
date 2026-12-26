/**
 * Independence splits on the tree (DJ, 20 Dec 2026: yes): the colonies that
 * branched off before 1615, proposed as chart entries. Reads the colonies the
 * sim found on DJ's yearly maps (data/sim/steered/colonies.json, from
 * sim/src/colonies.rs: a state of 1765 is a colony of M where M's bracket tag,
 * e.g. (Em), was written on it, overseas from M's home landmass) and writes
 * data/sim/colonies/branch-proposals.json. It never touches data/languages.json:
 * scripts/apply-colony-branches.js does that, once DJ says yes.
 *
 *   node scripts/colony-branch-proposals.js
 *
 * DJ's rule: a colony independent before ~1615 becomes its own daughter
 * language at its independence year, as American English is dated from 1776;
 * later ones, and colonies still held in 1765, stay the mother's language as a
 * colonial variety (js/engine/lexicon/colonial.js). A colony on the mother's
 * own continent does not count (colonies.rs keeps overseas ones only).
 *
 * One proposal per (mother, map group, independence year): the many small
 * pieces the maps tag separately (islands, coastal forts, `sameCivilisationAs`
 * fragments) are one colony that left together, named for its largest piece and
 * listing the rest in its notes. The parent is the mother's chart language
 * alive in the independence year, found by walking up from the language the
 * mother speaks in 1765 (colonies.json `motherLanguage` is the root of its
 * stage chain, often the wrong era: Middle Emaran hands over to Emaran in 1397).
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { buildModel } from '../js/model.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const read = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));

const doc = read('data/languages.json');
const model = buildModel(doc);
const PRESENT = doc.config?.presentYear ?? 1765;
const colonies = read('data/sim/steered/colonies.json');
const before = colonies.branchBefore ?? 1615;

const byName = new Map(model.languages.map((l) => [l.name.toLowerCase(), l]));
const stageNext = (id) => model.languages.find((x) => x.parentId === id && x.relation === 'stage');
const livingEnd = (id) => { let l = model.byId.get(id); while (l && stageNext(l.id)) l = stageNext(l.id); return l; };
const endOf = (l) => model.diedOf(l) ?? PRESENT;
const ancestors = (l) => { const out = []; for (let n = l; n; n = n.parentId ? model.byId.get(n.parentId) : null) out.push(n); return out; };
/** The language on `l`'s line alive in `year` (born <= year < its end), nearest first. */
const aliveOnLine = (l, year) => ancestors(l).find((n) => n.born <= year && year < endOf(n)) ?? null;
const slug = (s) => s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');

// the colonies that branch, grouped: one per mother, map group and independence year
const groups = new Map();
for (const c of colonies.colonies) {
    if (!c.branches || c.independence == null || c.independence >= before) continue;
    const key = `${c.mother}|${c.group}|${c.independence}`;
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(c);
}

// what each mother speaks in 1765, where any of her colonies says (for a colony the sim left without it)
const spokenBy = new Map();
for (const c of colonies.colonies) if (c.motherLanguage1765 && !spokenBy.has(c.mother)) spokenBy.set(c.mother, c.motherLanguage1765);

const proposals = [];
for (const members of groups.values()) {
    members.sort((a, b) => b.km2 - a.km2);
    const head = members[0];
    const year = head.independence;
    const flags = [];
    // where the mother speaks in 1765, and her language on that line in the year of independence
    const said1765 = head.motherLanguage1765 ?? spokenBy.get(head.mother) ?? null;
    if (!head.motherLanguage1765 && said1765) flags.push(`the sim gave no 1765 language for this colony's mother; ${head.mother}'s other colonies say ${said1765}, which is used`);
    const at1765 = said1765 ? byName.get(said1765.toLowerCase()) : null;
    const chainEnd = livingEnd(head.motherLanguage);
    let parent = null;
    if (!model.byId.get(head.motherLanguage) && !at1765) flags.push(`the mother's language ${head.motherLanguage} is not on the chart (a language the sim found and the chart does not have): no parent`);
    else {
        const fromLine = chainEnd ? aliveOnLine(chainEnd, year) : null;
        const from1765 = at1765 ? aliveOnLine(at1765, year) : null;
        parent = from1765 ?? fromLine;
        if (at1765 && chainEnd && !ancestors(at1765).some((n) => n.id === head.motherLanguage)) {
            flags.push(`the two readings of the mother disagree: in 1765 she speaks ${at1765.name}, which does not descend from ${model.byId.get(head.motherLanguage)?.name ?? head.motherLanguage} (the stage chain the sim gave); ${parent ? `${parent.name} is used` : 'no parent'}`);
        }
        if (!parent) flags.push(`no language on the mother's line is alive in ${year}`);
    }
    const tagged = members.reduce((a, c) => Math.max(a, c.mapsTagged ?? 0), 0);
    if (tagged <= 5) flags.push(`thin evidence: the tag is on only ${tagged} map${tagged === 1 ? '' : 's'}`);
    const km2 = Math.round(members.reduce((a, c) => a + (c.km2 ?? 0), 0));
    if (km2 < 50000) flags.push(`small: ${km2.toLocaleString('en-GB')} km² in all`);
    // a colony whose people already have their own language on the chart: the settlers' daughter would sit beside it
    const ownLang = byName.get(head.colony.toLowerCase()) ?? byName.get(head.civilisation.toLowerCase());
    if (ownLang && ownLang.id !== parent?.id) flags.push(`the land's own people (${head.civilisation}) already have ${ownLang.name} on the chart (born ${ownLang.born}); this daughter is the settlers' speech beside it`);
    // the wiki's Colonial Assignments board (a check only): the same mother and a far-off year would move the colony
    // across the 1615 line; another mother is a later rule by another power, not a disagreement about this one
    const wikiOf = members.find((c) => c.wiki?.independence != null && c.wiki.mother === c.mother) ?? null;
    const wikiYear = wikiOf?.wiki.independence ?? null;
    if (wikiYear != null && Math.abs(wikiYear - year) > 10) flags.push(`the wiki's Colonial Assignments board has ${head.mother} ruling ${wikiOf.colony} until ${wikiYear}, the maps until ${year}${(wikiYear >= before) !== (year >= before) ? `: that puts it on the other side of ${before} (a colonial variety, not a daughter)` : ''}`);
    for (const c of members) {
        if (c.wiki && c.wiki.mother !== c.mother) flags.push(`the wiki's Colonial Assignments board has ${c.wiki.mother} ruling ${c.colony} until ${c.wiki.independence}: a later rule by another power (the maps have ${c.mother} until ${c.independence}), not a disagreement about this one`);
    }

    // the colony's own name where the maps name it, else the people of its largest piece
    const place = /^(.*) land at \d+,\d+$/.exec(head.colony)?.[1] ?? head.colony;
    const motherWord = parent ? parent.name : (head.motherLanguage1765 ?? head.mother);
    // "Emaran land" settled by Emarans would read "Emaran Emaran": the map group and the year instead
    const name = place.toLowerCase() === motherWord.toLowerCase() ? `${head.group} ${motherWord} (${year})` : `${place} ${motherWord}`;
    const id = slug(`${place}-${motherWord}-${year}`);
    const pieces = members.map((c) => `${c.colony} (${c.mapsTagged ? `${c.from}-${c.lastTagged}, ${c.mapsTagged} maps` : `with ${c.sameCivilisationAs}`}, ${Math.round(c.km2).toLocaleString('en-GB')} km²)`);
    const notes = `Colonial daughter, proposed from DJ's yearly maps (data/sim/steered/colonies.json): ${head.colony} carried ${head.mother}'s tag ${head.tag} on the maps from ${head.from} to ${head.lastTagged}; it is gone on the ${year} map, so it was independent by ${year}. `
        + `DJ's rule (20 Dec 2026): a colony independent before ${before} becomes its own language at independence. `
        + `"${name}" is a descriptive label, not a canon name. `
        + (members.length > 1 ? `Pieces: ${pieces.join('; ')}.` : `${pieces[0]}.`)
        + (wikiYear != null ? ` The wiki's Colonial Assignments board gives ${wikiYear}.` : '');
    proposals.push({
        // left out by default (DJ can switch it on): no parent, too small to keep a language of its own, or the tag on three maps or fewer
        include: !!parent && km2 >= 50000 && tagged > 3 && !(wikiYear != null && (wikiYear >= before) !== (year >= before)),
        nameIsLabel: true,
        colony: head.colony, group: head.group, mother: head.mother, tag: head.tag,
        from: Math.min(...members.map((c) => c.from)), independence: year, wikiIndependence: wikiYear,
        mapsTagged: tagged, km2, pieces: members.length,
        motherLanguage: head.motherLanguage, motherLanguage1765: head.motherLanguage1765 ?? null,
        flags,
        entry: parent ? {
            id, name, born: year, parentId: parent.id, relation: 'branch',
            // marked as made by a method, as the old dialects are. Adding it DOES change existing words of its family
            // (measured 20 Dec 2026: the mother stops being a living leaf, among other things); see _readme
            generated: 'colonial-daughter',
            // the maps bracket independence between the last map with the tag and the next one: an estimate
            bornCirca: true,
            dateBasis: 'estimate', dateSource: `DJ's yearly maps: ${head.tag} tag on ${head.colony} ${head.from}-${head.lastTagged}, gone ${year}`,
            notes,
        } : null,
    });
}
// two map groups of one colony (the same name and year) are one proposal
for (let i = proposals.length - 1; i >= 0; i--) {
    const p = proposals[i];
    const j = proposals.findIndex((q, k) => k < i && q.entry && p.entry && q.entry.name === p.entry.name && q.independence === p.independence);
    if (j < 0) continue;
    const q = proposals[j];
    q.km2 += p.km2; q.pieces += p.pieces; q.mapsTagged = Math.max(q.mapsTagged, p.mapsTagged); q.from = Math.min(q.from, p.from);
    q.entry.notes += ` Also: ${p.colony} (${p.group}), ${p.km2.toLocaleString('en-GB')} km².`;
    q.flags = q.flags.filter((f) => !/^small:/.test(f) || q.km2 < 50000);
    q.include = q.km2 >= 50000 && q.mapsTagged > 3;
    proposals.splice(i, 1);
}
proposals.sort((a, b) => a.independence - b.independence || b.km2 - a.km2);

const out = {
    _readme: `Proposed chart entries for the colonies that branched off before ${before} (scripts/colony-branch-proposals.js, from data/sim/steered/colonies.json). Nothing here is on the chart yet: scripts/apply-colony-branches.js adds the entries with include: true (DJ decides). One per mother, map group and independence year, named for the largest piece; names are descriptive labels (nameIsLabel), not canon names. 'flags' are what DJ should look at first. Adding them changes existing words of the mothers (measured 20 Dec 2026 with the changeset cache off: every mother changes, Emaran 11,180 entries to 11,193, Alqiran 8,985 to 8,608 and its water ɖẽ̞nlo˥fu to ɖẽnlu˥fu, Trian 7,473 to 7,467, Ashani 5,505 to 5,504, Kaastini 8,132 to 8,058 and its water nʲwu˦nʲa to rʲu˦hnʲa; Lycroan, in the same family as Emaran and Alqiran but no mother, is unchanged), as a new daughter on the chart can (the cause is not pinned down; generated languages are kept out of the family's evidence, so it is elsewhere in the derivation). Rerun this script if colonies.json changes.`,
    branchBefore: before,
    builtFrom: { colonies: 'data/sim/steered/colonies.json', chart: 'data/languages.json' },
    proposals,
};
fs.mkdirSync(path.join(root, 'data/sim/colonies'), { recursive: true });
fs.writeFileSync(path.join(root, 'data/sim/colonies/branch-proposals.json'), JSON.stringify(out, null, 2) + '\n');
for (const p of proposals) {
    console.log(`${p.include ? '+' : '-'} ${p.independence} ${p.entry?.name ?? p.colony} <- ${p.entry?.parentId ?? '?'} (${p.pieces} piece${p.pieces === 1 ? '' : 's'}, ${p.km2.toLocaleString('en-GB')} km², ${p.mapsTagged} maps)${p.flags.length ? `\n     ${p.flags.join('\n     ')}` : ''}`);
}
console.log(`${proposals.length} proposals, ${proposals.filter((p) => p.include).length} included; data/sim/colonies/branch-proposals.json`);
