/**
 * Words a dead dialect leaves in the standard that replaced it (DJ, 19 Dec
 * 2026: "dead dialects leave words in the standard: Yes").
 *
 * ## What happens on Earth
 *
 * When a standard language spreads over the old regional dialects, their
 * speakers carry some of their own words into it. It is a trickle, not a
 * flood, and it is always the same kind of word:
 *
 *   - **Words for local things**: plants, animals, farming, weather and the
 *     lie of the land, the vocabulary a standard written in a capital lacks
 *     and the countryside has. Standard Italian took *ciao* (Venetian),
 *     *pizza* and *mozzarella* (Neapolitan), *risotto* and *panettone*
 *     (Lombard), *grissino* (Piedmontese) and *'ndrangheta* from its
 *     dialects. GRADIT (De Mauro 1999-2007, about 260,000 entries) labels
 *     about 7,400 entries dialect or regional words, 3,716 of them Tuscan
 *     (as counted by Glessgen and Trotter, "Régionalité lexicale"; GRADIT
 *     does not separate dialect from regional words, so counts differ),
 *     under 3% of a dictionary that size and far less of the words in
 *     everyday use.
 *   - **Sound-shape doublets**: the dialect's form of a word the standard
 *     already has. English *vat* and *vixen* are the southern dialects'
 *     voiced v- forms of what the London standard had as *fat* and *fixen*
 *     (OED; Durkin, *Borrowed Words*, 2014): *vat* replaced *fat* outright,
 *     *vixen* stayed as the female fox's own word. Most such doublets sit
 *     side by side as regional and standard forms; a few win.
 *   - **Words the dialect had from its own contacts**: the northern English
 *     dialects kept Norse words (*beck* "stream", *fell* "hill", *gill*
 *     "ravine", *bairn* "child") and passed a few of them to the standard,
 *     mostly through the landscape vocabulary of writers about the north.
 *   - **Place-name elements**, which the landscape words above become.
 *
 * Function words and grammar do not come with them: the speakers who
 * shifted were learning a language very like their own, and what they kept
 * of their own was the names of things.
 *
 * ## How much
 *
 * A few dozen words per dialect at most, and a standard with many dying
 * dialects about one per cent of its words from all of them together:
 * `RELIC_SHARE` per dialect, `RELIC_CAP` across all of a standard's dialects
 * (a guess placed under GRADIT's 3%, since a dictionary's regional words
 * are mostly marked as regional and not the standard's own). Of the
 * dialect's forms of a word the standard already has, `RELIC_WIN` take the
 * standard word's place, as vat did; the rest sit beside it.
 *
 * ## The lost peoples
 *
 * A people whose language died out entirely and who took up a chart
 * language (data/history/contact.json `lost`, "the people of Lost
 * Dahen-Kino B took up Fanian by -1830") leave words the same way, as
 * Brythonic left English its river and hill words (Avon, Ouse, tor, combe).
 * Their own words are not known (the simulation kept a 46-word list of each:
 * data/sim/lost), so they are read from the family the people's speech was
 * like, as it stood in the year of the shift: an approximation, and the
 * share of what they lend is smaller (`LOST_SHARE`).
 *
 * Nothing here is evidence for a family's character (CLAUDE.md: the app's
 * own languages never are): it only adds loans, each a proper loan with its
 * year and source, entering the lexicon where every loan does (project.js
 * evolve), so each gets its own derivation history from then on. And it
 * changes no other word. A relic is counted with the wider vocabulary
 * (`wider`), which follows every change but moves no count the language plans
 * by; it is kept out of the planning of later changes (project.js steeringOf),
 * out of the present's pile-up repairs, out of what a neighbour borrows
 * (contact.js makeLoans), and is no other carrier of its meaning
 * (replacement.js, semantics.js); its win over the standard's word is laid on
 * the finished language (`relicWins`). Measured over the 221 living languages
 * against the same chart without it (20 Dec 2026): no word changed, was
 * added or went, but the relics themselves and the standard words they replaced.
 */

import { adapt } from '../contact.js';
import { wordToIpa } from '../features.js';
import { syllabify } from '../phonology/phonotactics.js';
import { classOf } from './roots.js';
import { isIrregularClass } from '../morphology/paradigm.js';
import { derive } from '../rng.js';
import { sourceRootOf } from './doublets.js';

/** Of a standard's own words, what one dying dialect leaves. */
export const RELIC_SHARE = 0.004;
/** And what all of its dialects together leave at most. */
export const RELIC_CAP = 0.012;
/** Of a lost people, per shift, before its share of the land (contact.json `share`). */
export const LOST_SHARE = 0.002;
/** Of a dialect form of a word the standard has, the share that replaces it (vat for fat). */
export const RELIC_WIN = 0.15;

/**
 * How readily each field is left behind: local things first (plants,
 * animals, farming, weather, landscape), the house and its tools next,
 * and a little of anything (Italian ciao, English lass).
 */
export const RELIC_FIELDS = {
    plant: 1, animal: 1, agriculture: 1, weather: 1, nature: 1,
    food: 0.5, dwelling: 0.5, tool: 0.5, craft: 0.5,
};
const OTHER_FIELD = 0.06;
const BORROW = { n: 1, v: 0.35, adj: 0.3, adv: 0.1 };

/**
 * The relic events of a family: one per dead old dialect (data/history/
 * dialects.json, its `standard` and the dialect's `id` on the chart) whose
 * standard is in this tree, at the year the dialect died, aimed at the
 * standard. And one per lost people's shift (contact.json `lost`) onto a
 * language of this tree, unless vetoed.
 *
 * Only onto the language itself, spoken in that year: never passed up to an
 * ancestor (as contact.json's sound pressure is). A word left in a
 * proto-language three thousand years ago reaches every daughter, and
 * through their tidying and their homophone repairs (phonology/tidy.js,
 * lexicon/therapy.js) moves thousands of their own words: measured on
 * 20 Dec 2026, the lost peoples' shifts passed up to ancestors changed the
 * native words of 30 of Alzuria-Ayuman's 51 living languages. Aimed at the
 * language itself, nearly all of them are languages with no later
 * daughters (74 of the 75 shifts that land).
 */
export function relicEvents(tree, dialects, contact, { presentYear = 1765 } = {}) {
    const byId = new Map(tree.map((l) => [l.id, l]));
    const lineAt = (id, year) => {
        const n = byId.get(id);
        return n && n.born <= year && (n.died == null || n.died >= year) ? n : null;
    };
    const out = [];
    for (const e of Object.values(dialects?.languages || {})) {
        if (!byId.has(e.standard)) continue;
        const dead = (e.dialects || []).filter((d) => d.id && byId.get(d.id)?.died != null);
        if (!dead.length) continue;
        // each its share, all of them together no more than the cap
        const share = Math.min(RELIC_SHARE, RELIC_CAP / dead.length);
        for (const d of dead) {
            const node = byId.get(d.id);
            const year = Math.min(node.died, presentYear);
            const to = lineAt(e.standard, year);
            if (!to || to.id === node.id) continue;
            out.push({ id: `dialect:${node.id}`, fromId: node.id, toId: to.id, year, kind: 'dialect', share, type: 'dialect',
                label: `the ${node.name} dialect, as the standard took its land` });
        }
    }
    for (const m of contact?.lost || []) {
        if (m.vetoed || (contact.veto || []).includes(m.id) || !m.like) continue;
        const to = lineAt(m.toId, m.year);
        if (!to) continue;
        out.push({ id: `relic:${m.id}`, fromId: m.like, toId: to.id, year: m.year, kind: 'substrate', share: LOST_SHARE * Math.max(0, Math.min(1, m.share ?? 1)), type: 'lost',
            lostPeople: m.fromId, label: `the lost people of ${m.fromId}, as they took up the language` });
    }
    return out.sort((a, b) => a.year - b.year || (a.id < b.id ? -1 : 1));
}

/**
 * The words one relic event leaves. `donorState` is the dialect (or the
 * lost people's stand-in) as it stood when it died; `recipientState` the
 * standard then (its sounds that year: project.js soundsAt). Each meaning is
 * taken or not by a draw of its own, so adding a meaning moves no other.
 * A dialect form identical to the standard's own word is no loan anyone
 * could hear, and is dropped.
 */
export function relicLoans(donorState, recipientState, ev, seed, already = new Set()) {
    if (!donorState?.entries?.length || !recipientState?.entries?.length) return [];
    const own = new Map();
    for (const e of recipientState.entries) {
        if (e.retired || e.paradigm) continue;
        const k = `${e.gloss}|${e.pos}`;
        if (!own.has(k)) own.set(k, e);
    }
    const ownSize = recipientState.entries.filter((e) => !e.retired && !e.paradigm).length;
    const pool = donorState.entries.filter((e) => !e.retired && !e.restricted && !e.paradigm && !e.classifier && !/^(para|clf):/.test(String(e.id))
        && e.form?.length && BORROW[e.pos] && !(e.core && e.rank < 120) && !/\(archaic\)/.test(e.gloss));
    // (a plain word before one made from another: a dialect keeps its own names for things, not its own "little kitchen")
    const weight = (e) => (RELIC_FIELDS[e.domain] ?? OTHER_FIELD) * BORROW[e.pos] * (e.derivedFrom ? 0.25 : 1);
    // the standard's own word for it, the very same: nothing to hear
    const candidates = pool.filter((d) => own.get(`${d.gloss}|${d.pos}`)?.ipa !== d.ipa);
    if (!candidates.length) return [];
    const want = ev.share * ownSize;
    const total = candidates.reduce((s, d) => s + weight(d), 0);
    const out = [];
    // (one relic a meaning: a second dialect's form of it, or a lost people's, is not taken again)
    const taken = new Set(already);
    for (const d of candidates) {
        // (a draw of its own for each meaning, on the event's own stream)
        const p = Math.min(0.9, (want * weight(d)) / total);
        if (derive(seed, ev.id, 'relic', d.gloss, d.pos).float(0, 1) >= p) continue;
        const key = `${d.gloss}|${d.pos}`;
        if (taken.has(key)) continue;
        const mine = own.get(key);
        const adapted = adapt(d.form, recipientState);
        if (!adapted?.length) continue;
        const ipa = wordToIpa(adapted);
        // the same once said in the standard's sounds
        if (mine && mine.ipa === ipa) continue;
        taken.add(key);
        const cognate = !!mine && sourceRootOf(mine) != null && sourceRootOf(mine) === sourceRootOf(d);
        const c = { d, mine, adapted, ipa };
        const kind = c.mine ? (cognate ? 'doublet' : 'own-word') : 'new-word';
        // only a dialect's form, and never of a basic word (vat for fat; Brythonic replaced no English word)
        const wins = ev.type === 'dialect' && !!c.mine && !c.mine.core && derive(seed, ev.id, 'relic-win', c.d.gloss, c.d.pos).bool(RELIC_WIN);
        const w = c.d;
        out.push({
            id: `loan:${ev.id}:${w.id}`, form: c.adapted, ipa: c.ipa, gloss: w.gloss, pos: w.pos, domain: w.domain, core: false,
            rank: Math.max(150, w.rank ?? 150), zipf: 0,
            class: w.class && !isIrregularClass(w.class) ? w.class : (w.baseClass && !isIrregularClass(w.baseClass) ? w.baseClass : classOf(c.adapted, w.pos)),
            syllables: syllabify(c.adapted, recipientState.phonotactics).length, irregular: false, derivedFrom: null,
            // counted with the wider vocabulary (lexicon/wider.js): it follows every later change but moves no
            // count the language plans by, so no native word changes for it (a generated dialect is no evidence;
            // without this, Seljan's relics kept its "have" from being replaced and Galcan lost /kʷ/)
            wider: true,
            loan: {
                from: ev.fromId, borrowingId: ev.id, kind: ev.kind, strength: 0.2, year: ev.year, label: ev.label, donorForm: w.ipa,
                adapted: c.ipa !== w.ipa, displaces: wins || undefined,
                relic: { type: ev.type, kind, standardWord: c.mine ? c.mine.id : null, ...(ev.lostPeople ? { people: ev.lostPeople } : {}),
                    // a word for the land is what place names are made of (Avon, combe, beck)
                    placeName: w.domain === 'nature' || undefined },
            },
            enteredAt: ev.year,
        });
    }
    return out;
}

/**
 * The dead dialects' forms that took a word's place (`loan.displaces`, as
 * southern *vat* took *fat*'s), applied to a language as it stands in `year`:
 * the standard's word retires and the relic carries the meaning.
 *
 * This runs on the finished state, never inside the evolution: a native word
 * retired mid-life changes what every later pass counts (therapy coined 395
 * other compounds differently in Alzuria-Ayuman alone when it ran there), and
 * a generated dialect is no evidence and may change no other word. The
 * retired word keeps `beforeRelic`, so a daughter is founded on the language
 * as it was (`unwinRelics`) and its neighbours borrow from it as they did
 * (contact.js makeLoans); the daughter, inheriting the relic, has it win again.
 */
export function relicWins(state, year = Infinity) {
    const wins = new Map();
    for (const e of state?.entries || []) {
        if (!e.loan?.relic || !e.loan.displaces || e.retired || !e.loan.relic.standardWord) continue;
        if ((e.enteredAt ?? -Infinity) > year) continue;
        wins.set(e.loan.relic.standardWord, e);
    }
    if (!wins.size) return state;
    let any = false;
    const entries = state.entries.map((e) => {
        const r = wins.get(e.id);
        if (!r || e.retired || e.gloss !== r.gloss || e.pos !== r.pos) return e;
        any = true;
        return { ...e, gloss: `${e.gloss} (archaic)`, retired: true, retiredGloss: e.gloss, replacedBy: r.id, rank: Math.max(e.rank ?? 0, 400), beforeRelic: { gloss: e.gloss, rank: e.rank } };
    });
    return any ? { ...state, entries } : state;
}

/** The entries as they were before any relic won (relicWins), for what the language goes on to become. */
export function unwinRelics(entries) {
    if (!entries?.some((e) => e.beforeRelic)) return entries;
    return entries.map((e) => {
        if (!e.beforeRelic) return e;
        const { beforeRelic, retiredGloss, replacedBy, ...rest } = e;
        return { ...rest, retired: false, gloss: beforeRelic.gloss, rank: beforeRelic.rank };
    });
}
