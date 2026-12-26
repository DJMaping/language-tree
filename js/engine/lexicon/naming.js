/**
 * Naming customs by culture (DJ, 19 Dec 2026): how each language's people
 * name a person beyond the given name, inherited down the family tree,
 * drifting, and spread by contact. People's names (lexicon/people.js, the
 * People's names view) are made by these customs.
 *
 * ## The customs, and Earth's shares
 *
 *   descent     whose line a person belongs to. The Ethnographic Atlas
 *               (Murdock et al. 1999; D-PLACE variable EA043, 1,274
 *               societies): patrilineal 590 (46%), matrilineal 160 (13%),
 *               duolateral 52 (4%; double here, with 1% of the rest),
 *               bilateral 362, ambilineal 48, quasi-lineages 12 and mixed
 *               50 (together 37%; bilateral here). Descent picks whose name
 *               a child carries: the father's (Johnson, ibn Rashid), the
 *               mother's (the matrilineal Minangkabau and Khasi take the
 *               mother's clan), or both (Spanish and Portuguese two
 *               surnames, the double-descent Yakö).
 *   second name what follows the given name:
 *                 none      one name, a byname where two must be told apart
 *                           (Java, Burma, Tibet, most small societies);
 *                 parent    the parent's name, renewed each generation
 *                           (Iceland -son and -dóttir, Arabic nasab, Mongolia,
 *                           Ethiopia, the Russian patronymic);
 *                 clan      a lineage or clan name held from birth, for ever
 *                           (the Roman gens, early Chinese xìng, Scottish
 *                           and Somali clans, Akan and Igbo lineages);
 *                 inherited a family name passed from parent to child, of a
 *                           trade, place, father or nickname (England and
 *                           France from about 1100 to 1400, Japan's commoners
 *                           1875, Turkey 1934, Iceland never).
 *               No survey counts these over the world's languages. Alford
 *               (Naming and Identity, HRAF 1988) finds that names with a
 *               line in them go with descent groups and that family names
 *               come with the size and complexity of a society; the shares
 *               below are the engine's estimates, a proto starting without
 *               inherited family names (no Earth people had them before
 *               states kept registers: Hanks, Coates and McClure, Oxford
 *               Dictionary of Family Names, 2016) and gaining them later,
 *               faster after 1000 AFA, as Europe's came with tax rolls.
 *   order       the family name first (China, Japan, Korea, Vietnam,
 *               Hungary) where the language puts a possessor before its
 *               noun, most often; else the given name first.
 *   bynames     a second name of what one is ("the smith", "the red"):
 *               used beside one-name and parent-name customs in about half
 *               the peoples (estimate; Old Norse, Old English, the Hebrew
 *               Bible's "the Gileadite").
 *   marriage    a woman's name at marriage, where there are family or clan
 *               names: she keeps her own (China, Korea, the Arab world,
 *               Spain, Iceland by its custom), takes her husband's (England,
 *               the Netherlands and most of Europe since the 1500s, Japan),
 *               joins both (Portugal, the Spanish compound for her
 *               children, Germany's Doppelname), or the husband takes the
 *               wife's (matrilocal peoples, a few Japanese mukoyōshi). The
 *               shares are estimates from the countries listed in
 *               Wikipedia's "Married and maiden names".
 *
 * ## Down the tree
 *
 * A proto draws each custom; each language then inherits its parent's
 * customs as they stood when it split off, and over its life each custom
 * changes now and then (DRIFT per thousand years, an estimate: Iceland kept
 * the patronymic its Scandinavian sisters gave up; English wives took
 * husbands' names from about 1500). Contact on the chart (a borrowing into
 * the language) carries one custom across with a chance by its kind, a
 * ruling people's most (Persian, Turkish and Malay took the Arabic nasab and
 * kunya with Islam; Yakut and Tatar took the Russian patronymic). A donor's
 * customs are its own as it stood then, without its own contacts (one
 * step of contact, as js/lang-project.js derives words).
 *
 * Every draw is from a stream of its own: derive(familySeed, 'naming', the
 * language's key, purpose), so nothing else moves.
 */

import { derive } from '../rng.js';
import { dict } from '../own.js';

export const DESCENT = [['patrilineal', 0.46], ['matrilineal', 0.13], ['bilateral', 0.36], ['double', 0.05]];
/** A proto's second name (estimates: see the header); inherited family names come later. */
export const SECOND = [['none', 0.35], ['parent', 0.35], ['clan', 0.30]];
export const MARRIAGE = [['keep', 0.55], ['husband', 0.35], ['both', 0.07], ['wife', 0.03]];
const BYNAME = 0.5;
/** Each custom's changes per thousand years. */
export const DRIFT = 0.12;
/** Family names coming in, per thousand years, before and after 1000 AFA (states, registers, taxes). */
const SURNAMES = dict({ early: 0.08, late: 0.3, from: 1000 });
/** The chance a contact carries one custom across, by its kind. */
const CONTACT = dict({ superstrate: 0.35, substrate: 0.15, areal: 0.2, loan: 0.1 });

const pick = (rng, shares) => { let r = rng.float(0, 1); for (const [k, p] of shares) { if ((r -= p) < 0) return k; } return shares[shares.length - 1][0]; };
const parentOf = (descent) => (descent === 'matrilineal' ? 'mother' : descent === 'double' ? 'both' : 'father');

/**
 * The customs of one language as they stood in `year`.
 * `model`: { byId, borrowings }; `seedOf(langId)` the family seed of a
 * language; `possessorFirst(langId)` whether it puts a possessor first
 * (optional). Returns { descent, second, parent, familyFirst, byname,
 * marriage, history: [{ year, custom, to, why }] }.
 */
export function customsOf(model, langId, year, { seedOf, possessorFirst = () => false, contact = true } = {}) {
    const memo = (model.__naming ??= new Map());
    const key = `${langId}|${year}|${contact ? 1 : 0}`;
    if (memo.has(key)) return memo.get(key);
    const node = model.byId.get(langId);
    if (!node) return null;
    const seed = seedOf(langId);
    const k = node.uid ?? node.id;
    const born = node.born ?? 0;
    const at = Math.min(year, node.died ?? year);
    let c;
    if (node.parentId && model.byId.get(node.parentId)) {
        const p = customsOf(model, node.parentId, born, { seedOf, possessorFirst, contact });
        c = { ...p, history: [...p.history] };
    } else {
        const r = (what) => derive(seed, 'naming', 'proto', what);
        const descent = pick(r('descent'), DESCENT);
        c = {
            descent, second: pick(r('second'), SECOND), parent: parentOf(descent),
            familyFirst: r('order').bool(possessorFirst(langId) ? 0.55 : 0.08),
            byname: r('byname').bool(BYNAME), marriage: pick(r('marriage'), MARRIAGE), history: [],
        };
        c.history.push({ year: born, custom: 'all', to: describeCustoms(c), why: 'the proto-language\'s customs' });
    }
    const span = Math.max(0, at - born);
    const changes = [];
    // drift: each custom on its own stream
    const drift = (what, draw) => {
        const r = derive(seed, 'naming', k, 'drift', what);
        if (span && r.bool(1 - Math.exp(-DRIFT * span / 1000))) changes.push({ year: Math.round(born + span * r.float(0, 1)), custom: what, draw: () => draw(r), why: 'drift' });
    };
    drift('descent', (r) => pick(r, DESCENT));
    drift('second', (r) => pick(r, SECOND));
    drift('familyFirst', (r) => r.bool(possessorFirst(langId) ? 0.55 : 0.08));
    drift('byname', (r) => r.bool(BYNAME));
    drift('marriage', (r) => pick(r, MARRIAGE));
    // inherited family names coming in, faster once states keep registers
    {
        const r = derive(seed, 'naming', k, 'surnames');
        const early = Math.max(0, Math.min(at, SURNAMES.from) - born), late = Math.max(0, at - Math.max(born, SURNAMES.from));
        const p = 1 - Math.exp(-(SURNAMES.early * early + SURNAMES.late * late) / 1000);
        if (r.bool(p)) {
            const total = early + late;
            const t = r.float(0, total);
            const y = t < early ? born + t : Math.max(born, SURNAMES.from) + (t - early);
            changes.push({ year: Math.round(y), custom: 'second', draw: () => 'inherited', why: 'family names came in' });
        }
    }
    // contact: a custom of the donor's carried across
    if (contact) {
        for (const b of (model.borrowings || []).filter((x) => x.toId === langId && x.fromId && model.byId.get(x.fromId))) {
            const y = b.year ?? born;
            if (y < born || y > at) continue;
            const r = derive(seed, 'naming', k, 'contact', b.id ?? b.fromId);
            if (!r.bool(CONTACT[b.kind || 'loan'] ?? 0.1)) continue;
            const custom = r.pick(['descent', 'second', 'familyFirst', 'marriage', 'byname']);
            const from = model.byId.get(b.fromId);
            changes.push({ year: y, custom, draw: () => customsOf(model, b.fromId, y, { seedOf, possessorFirst, contact: false })?.[custom], why: `from ${from.name ?? b.fromId}` });
        }
    }
    changes.sort((a, b) => a.year - b.year || (a.custom < b.custom ? -1 : 1));
    for (const ch of changes) {
        const v = ch.draw();
        if (v == null || v === c[ch.custom]) continue;
        // a parent-name custom does not turn back from inherited family names by drift (no Earth people did, Turkey and Japan went the other way)
        if (ch.why === 'drift' && ch.custom === 'second' && c.second === 'inherited') continue;
        c[ch.custom] = v;
        if (ch.custom === 'descent') c.parent = parentOf(v);
        c.history.push({ year: ch.year, custom: ch.custom, to: v, why: ch.why });
    }
    memo.set(key, c);
    return c;
}

/** One line on a people's customs. */
export function describeCustoms(c) {
    const who = { father: "the father's", mother: "the mother's", both: "the father's and the mother's" }[c.parent];
    const second = {
        none: `one name${c.byname ? ', and a byname ("the smith") where two must be told apart' : ''}`,
        parent: `the given name and ${who} name, as Icelandic -son and -dóttir and Arabic ibn`,
        clan: `the given name and ${who} clan, held from birth`,
        inherited: `the given name and a family name passed down${c.parent === 'both' ? ' from both parents, as Spanish two surnames' : c.parent === 'mother' ? ' the mother\'s line' : ''}`,
    }[c.second];
    const marriage = ['clan', 'inherited'].includes(c.second)
        ? { keep: '; a wife keeps her own name', husband: "; a wife takes her husband's name", both: "; a wife joins her husband's name to her own", wife: "; a husband takes his wife's name" }[c.marriage] : '';
    const order = ['clan', 'inherited'].includes(c.second) ? (c.familyFirst ? '; the family name first' : '; the given name first') : '';
    return `${c.descent} descent: ${second}${order}${marriage}`;
}
