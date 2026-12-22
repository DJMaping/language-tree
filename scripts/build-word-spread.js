/**
 * Where each word came from, for the Views window's "Spread of words" map.
 *
 *   node scripts/build-word-spread.js [--other=120] [--out=data/sim/word-spread.json]
 *   node scripts/build-word-spread.js --prune=<an earlier, fuller output>   (no derivation: re-selects)
 *
 * Derives every family exactly as scripts/build-views.js does (same
 * createProject, same familyInputs) and, for every meaning that was BORROWED
 * somewhere (`--min` languages or more) or that the modern vocabulary coins
 * (lexicon/modern.js), or that DJ named (tea, king, coffee, sugar, paper,
 * horse, wine, gun), keeps what each language's word for it is. The meanings
 * kept: DJ's named eight, every modern word (lexicon/modern.js MODERN: the
 * things that came with the last six centuries, which are the words that
 * travel), and the `--other` most-borrowed of the rest (a first full run kept
 * every meaning loaned in 8 languages, 7,288 of them and 68 MB, since almost
 * the whole wider vocabulary is borrowed somewhere along a colonial border):
 *
 *   [lang, ipa, kind, from, year, donorForm, first, inh, route]
 *
 *   kind   loan | calque | extension | native
 *   from   the donor language of a loan (its id), or null
 *   year   the year the line took or coined it (the loan's year, the modern
 *          word's year), or null for an inherited native word
 *   first  the form as first taken (the word's derivation history opens on it)
 *   inh    true where the word came down from a parent that took it: the
 *          arrow belongs to that parent, not to this daughter
 *   route  the kind of contact it came by (superstrate, loan, areal, species,
 *          modern, faith, relic, dialect)
 *
 * Only the living leaves, and any language that took the word itself, are
 * kept: that is what the map and the arrows need. Writes only
 * data/sim/word-spread.json; data/views.json is not touched.
 *
 * Why not views.json: it carries the 207 basic meanings. Loans of tea or
 * paper are the wider vocabulary, which it leaves out, and every field here
 * needs the derivation (loan.year, loan.from, the history's first form).
 */

import fs from 'node:fs';
import path from 'node:path';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';
import { createProject } from '../js/engine/project.js';
import { familyInputs } from './world.js';
import { MODERN } from '../js/engine/lexicon/modern.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const arg = (name, d) => process.argv.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3) ?? d;
const OTHER = +arg('other', 120);
const PRUNE = arg('prune', null);
const OUT = arg('out', 'data/sim/word-spread.json');
const NAMED = ['tea', 'king', 'coffee', 'sugar', 'paper', 'horse', 'wine', 'gun'];

const raw = fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8');
const doc = JSON.parse(raw);
const configs = JSON.parse(fs.readFileSync(path.join(root, 'data/lang-config.json'), 'utf8'));
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (l) => { let c = l; while (c.parentId && byId.has(c.parentId)) c = byId.get(c.parentId); return c.id; };
const present = doc.config.presentYear;

let perGloss = new Map();   // gloss -> records
const loanCount = new Map();  // gloss -> languages with a loan or a modern coining
const started = Date.now();

if (PRUNE) {
    const prev = JSON.parse(fs.readFileSync(path.resolve(root, PRUNE), 'utf8'));
    for (const [g, v] of Object.entries(prev.glosses)) { perGloss.set(g, v.words); loanCount.set(g, v.loans); }
}
for (const fam of PRUNE ? [] : Object.keys(configs).filter((k) => !k.startsWith('_'))) {
    const cfg = configs[fam];
    const tree = doc.languages.filter((l) => rootOf(l) === fam);
    if (!tree.length) continue;
    const project = createProject({
        tree, names: tree.map((l) => l.name),
        config: { ...cfg, rootId: fam, presentYear: present },
        borrowings: doc.borrowings || [], ...familyInputs(fam),
    });
    for (const l of tree) {
        let st;
        try { st = project.stateOf(l.id); } catch { continue; }
        if (!st) continue;
        const leaf = l.died == null && !l.diverged && !tree.some((x) => x.parentId === l.id);
        // a meaning's primary word: one that was borrowed or coined beside a native one wins, since that is the spread
        const pick = new Map();
        for (const e of st.entries) {
            if (e.retired || e.paradigm) continue;
            const weight = e.loan ? 3 : e.modern ? 2 : 1;
            const cur = pick.get(e.gloss);
            if (!cur || weight > cur.w) pick.set(e.gloss, { e, w: weight });
        }
        for (const [gloss, { e }] of pick) {
            let kind = 'native', from = null, year = null, route = null, donorForm = null;
            if (e.loan) {
                kind = 'loan'; from = e.loan.from ?? null; year = e.loan.year ?? e.enteredAt ?? null;
                donorForm = e.loan.donorForm ?? null; route = String(e.loan.borrowingId || '').split(':')[0] || e.loan.kind || null;
                if (/^h-\d+/.test(route)) route = e.loan.kind || 'loan';
            } else if (e.modern) {
                kind = e.modern.strategy === 'extension' ? 'extension' : 'calque';
                year = e.modern.year ?? null;
            }
            if (kind !== 'native') loanCount.set(gloss, (loanCount.get(gloss) || 0) + 1);
            const inh = kind === 'native' || (year != null && year < l.born);
            // keep: a leaf (the map), or a language that took/coined it itself (the arrow)
            if (!leaf && inh) continue;
            const first = st.histories.get(e.id)?.protoForm ?? null;
            if (!perGloss.has(gloss)) perGloss.set(gloss, []);
            perGloss.get(gloss).push([l.id, e.ipa, kind, from, year, donorForm, first && first !== e.ipa ? first : null, inh ? 1 : 0, route]);
        }
    }
    console.log(`${String(cfg.name).padEnd(16)} ${tree.length} languages  ${((Date.now() - started) / 1000).toFixed(0)}s`);
}

const modern = new Set(MODERN.map((m) => m.gloss));
const borrowed = (g) => perGloss.get(g).filter((w) => w[2] === 'loan').length;
const rest = [...perGloss.keys()].filter((g) => !NAMED.includes(g) && !modern.has(g)).sort((x, y) => borrowed(y) - borrowed(x) || x.localeCompare(y)).slice(0, OTHER);
const keep = [...perGloss.keys()].filter((g) => NAMED.includes(g) || modern.has(g) || rest.includes(g)).sort();
const glosses = {};
for (const g of keep) glosses[g] = { loans: loanCount.get(g) || 0, words: perGloss.get(g) };
const out = {
    _readme: 'Built by scripts/build-word-spread.js for the Views window (Spread of words). words: [lang, ipa, kind, from, year, donorForm, firstForm, inherited, route].',
    generatedAt: new Date().toISOString(),
    docHash: crypto.createHash('sha1').update(raw.replace(/\r/g, '')).digest('hex').slice(0, 12),
    presentYear: present,
    named: NAMED.filter((g) => glosses[g]),
    missingNamed: NAMED.filter((g) => !glosses[g]),
    glosses,
};
if (PRUNE) { out.generatedAt = JSON.parse(fs.readFileSync(path.resolve(root, PRUNE), 'utf8')).generatedAt; }
fs.mkdirSync(path.dirname(path.join(root, OUT)), { recursive: true });
fs.writeFileSync(path.join(root, OUT), JSON.stringify(out));
const mb = (fs.statSync(path.join(root, OUT)).size / 1e6).toFixed(1);
console.log(`${keep.length} meanings kept of ${perGloss.size}; ${mb} MB -> ${OUT}; not in the vocabulary: ${out.missingNamed.join(', ') || 'none'}`);
