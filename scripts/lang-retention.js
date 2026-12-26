/**
 * Retention by category: of the core meanings an ancestor had, how many does
 * a living leaf still say with the SAME entry (not replaced by a loan, a
 * compound or a neighbour)?
 *
 *   node --max-old-space-size=12000 scripts/lang-retention.js --family <root> [--json]
 *
 * One family per process. For each living leaf (no children, no `died`, not
 * `diverged`, not `generated`) the ancestor line is read at 700, 1000 and 1500
 * years before the present (project.lineageAtYear) and the share of that
 * ancestor's core meanings of each category still carried by the same, unretired
 * entry id is counted. Categories: kin (domain 'kinship'; kin5 = the five in
 * the Swadesh list: child, wife, husband, mother, father), num15 (one..five),
 * num6 (the other numerals), and the rest split open (n/v/adj/adv) and closed.
 * Retention is normalised to a millennium: r ^ (1000 / gap).
 *
 * The long span, `<category>|root`, is the same count against the family's
 * proto-language as it was founded, the whole depth of the family (its
 * `years` is present minus the root's birth). Per-word rates differ (Pagel,
 * Atkinson & Meade 2007), so a long span keeps more than the millennium rate
 * compounded; but not 90% over four thousand years, which a proto-text view
 * showed (coordinator's note, 19 Dec 2026), so it is measured on its own.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createProject, stateAtYear } from '../js/engine/project.js';
import { familyInputs } from './world.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const doc = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
const configs = JSON.parse(fs.readFileSync(path.join(root, 'data/lang-config.json'), 'utf8'));
const args = process.argv.slice(2);
const famId = args[args.indexOf('--family') + 1];
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (l) => { let c = l; while (c.parentId) c = byId.get(c.parentId); return c.id; };
const tree = doc.languages.filter((l) => rootOf(l) === famId);
const leaves = tree.filter((l) => !tree.some((x) => x.parentId === l.id) && l.died == null && !l.diverged && !l.generated);

const KIN5 = new Set(['child', 'wife', 'husband', 'mother', 'father']);
const NUM15 = new Set(['one', 'two', 'three', 'four', 'five']);
const OPEN = new Set(['n', 'v', 'adj', 'adv']);
function category(e) {
    if (e.domain === 'kinship' && e.pos === 'n') return KIN5.has(e.gloss) ? 'kin5' : 'kinOther';
    if (e.pos === 'num') return NUM15.has(e.gloss) ? 'num15' : 'num6';
    return OPEN.has(e.pos) ? 'open' : 'closed';
}
const GAPS = [700, 1000, 1500];
const out = {};
const project = createProject({
    tree, names: tree.map((l) => l.name),
    config: { ...configs[famId], rootId: famId, presentYear: doc.config.presentYear },
    ...familyInputs(famId), borrowings: doc.borrowings || [],
});
for (const leaf of leaves) {
    const now = project.stateOf(leaf.id);
    const alive = new Set(now.entries.filter((e) => !e.retired && !e.paradigm).map((e) => e.id));
    for (const gap of GAPS) {
        const anc = stateAtYear(project, leaf.id, doc.config.presentYear - gap);
        if (!anc || anc.langId === leaf.id && leaf.born > doc.config.presentYear - gap) continue;
        for (const e of anc.entries) {
            if (e.retired || e.paradigm || !e.core || e.derivedFrom || e.loan) continue;
            const c = category(e);
            const k = `${c}|${gap}`;
            out[k] ??= { kept: 0, n: 0 };
            out[k].n++;
            if (alive.has(e.id)) out[k].kept++;
        }
    }
    const protoState = project.stateOf(famId);
    const founded = protoState.founding ?? protoState;
    for (const e of founded.entries) {
        if (e.retired || e.paradigm || !e.core || e.derivedFrom || e.loan) continue;
        const k = `${category(e)}|root`;
        out[k] ??= { kept: 0, n: 0, years: doc.config.presentYear - byId.get(famId).born };
        out[k].n++;
        if (alive.has(e.id)) out[k].kept++;
    }
}
console.log(JSON.stringify({ family: famId, leaves: leaves.length, out }));
