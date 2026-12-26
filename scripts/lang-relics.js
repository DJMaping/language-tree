/**
 * What dead dialects and lost peoples left in the living languages
 * (js/engine/lexicon/relics.js), and the written grammar the holy languages
 * lent their believers (js/engine/lexicon/holy-grammar.js), counted over
 * every living language as the app derives it.
 *
 *   node --max-old-space-size=12000 scripts/lang-relics.js [--out data/sim/relics-and-holy-grammar.json]
 *
 * Writes only the file named (default data/sim/relics-and-holy-grammar.json);
 * changes no word.
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
import os from 'node:os';
import { worldOf, projectInWorld } from './world.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const outPath = path.resolve(root, args.includes('--out') ? args[args.indexOf('--out') + 1] : 'data/sim/relics-and-holy-grammar.json');

const w = worldOf();
const famOf = (l) => w.rootOf(l).id;
const living = w.doc.languages.filter((l) => l.died == null && !l.diverged);
/**
 * One family a process (the whole world in one ran out of memory): each child
 * derives one family's living languages and hands back its rows.
 */
if (args.includes('--family')) {
    const fam = args[args.indexOf('--family') + 1];
    fs.writeFileSync(args[args.indexOf('--part') + 1], JSON.stringify(rowsOf(living.filter((l) => famOf(l) === fam))));
    process.exit(0);
}
const rows = [];
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'relics-'));
for (const fam of [...new Set(living.map(famOf))].sort()) {
    const part = path.join(tmp, `${fam}.json`);
    execFileSync(process.execPath, ['--max-old-space-size=12000', fileURLToPath(import.meta.url), '--family', fam, '--part', part], { stdio: ['ignore', 'ignore', 'inherit'] });
    rows.push(...JSON.parse(fs.readFileSync(part, 'utf8')));
}
fs.rmSync(tmp, { recursive: true, force: true });
function rowsOf(langs) {
const rows = [];
for (const l of langs) {
    const p = projectInWorld(l.id);
    const st = p?.stateOf(l.id);
    if (!st) continue;
    const live = st.entries.filter((e) => !e.retired && !e.paradigm);
    const relics = st.entries.filter((e) => e.loan?.relic);
    const byId = new Map(st.entries.map((e) => [e.id, e]));
    const examples = relics.filter((e) => !e.retired).slice(0, 8).map((e) => {
        const own = e.loan.relic.standardWord ? byId.get(e.loan.relic.standardWord) : null;
        return { gloss: e.gloss, domain: e.domain, ipa: e.ipa, from: e.loan.from, year: e.loan.year, type: e.loan.relic.type, kind: e.loan.relic.kind,
            ...(own ? { standard: own.ipa, standardRetired: !!own.retired } : {}) };
    });
    const holy = live.filter((e) => e.faith?.grammar);
    const plurals = live.filter((e) => e.loan?.learnedPlural);
    const lg = st.learnedGrammar || [];
    rows.push({
        id: l.id, name: l.name, generated: l.generated || null, words: live.length,
        relics: {
            total: relics.filter((e) => !e.retired).length,
            dialect: relics.filter((e) => !e.retired && e.loan.relic.type === 'dialect').length,
            lost: relics.filter((e) => !e.retired && e.loan.relic.type === 'lost').length,
            doublets: relics.filter((e) => !e.retired && e.loan.relic.kind === 'doublet').length,
            replaced: relics.filter((e) => !e.retired && st.entries.some((x) => x.replacedBy === e.id)).length,
            // a relic that later sound change made sound as the standard's own word for it does
            merged: relics.filter((e) => !e.retired && live.some((x) => x !== e && !x.loan?.relic && x.gloss === e.gloss && x.ipa === e.ipa)).length,
            examples,
        },
        holy: {
            connectives: holy.map((e) => ({ gloss: e.gloss, ipa: e.ipa, faith: e.faith.name, year: e.enteredAt })),
            plurals: plurals.map((e) => ({ gloss: e.gloss, ipa: e.ipa, plural: e.loan.learnedPlural.ipa })),
            constructions: lg.map((c) => ({ kind: c.kind, parameter: c.parameter, everyday: c.everyday, formal: c.formal, gloss: c.gloss, affix: c.affix, year: c.year, faith: c.faith, inherited: c.inherited || undefined })),
        },
    });
    process.stderr.write(`${l.id}\n`);
}
return rows;
}
const sum = (f) => rows.reduce((s, r) => s + f(r), 0);
const withRelics = rows.filter((r) => r.relics.total);
const withHoly = rows.filter((r) => r.holy.constructions.length);
const kinds = {};
for (const r of rows) for (const c of r.holy.constructions) kinds[c.kind + (c.parameter ? `:${c.parameter}` : '')] = (kinds[c.kind + (c.parameter ? `:${c.parameter}` : '')] || 0) + 1;
const summary = {
    living: rows.length,
    relics: {
        languages: withRelics.length, words: sum((r) => r.relics.total), dialect: sum((r) => r.relics.dialect), lost: sum((r) => r.relics.lost),
        doublets: sum((r) => r.relics.doublets), replacedTheStandardWord: sum((r) => r.relics.replaced), mergedSince: sum((r) => r.relics.merged),
        shareOfWords: withRelics.length ? withRelics.map((r) => r.relics.total / r.words).sort((a, b) => a - b) : [],
    },
    holy: { languages: withHoly.length, connectives: sum((r) => r.holy.connectives.length), plurals: sum((r) => r.holy.plurals.length), constructions: kinds },
};
const q = (xs, p) => (xs.length ? Math.round(1000 * xs[Math.min(xs.length - 1, Math.floor(p * xs.length))]) / 10 : null);
summary.relics.shareOfWords = { median: q(summary.relics.shareOfWords, 0.5), p10: q(summary.relics.shareOfWords, 0.1), p90: q(summary.relics.shareOfWords, 0.9), max: q(summary.relics.shareOfWords, 0.999) };
fs.mkdirSync(path.dirname(outPath), { recursive: true });
fs.writeFileSync(outPath, JSON.stringify({ _readme: 'What dead dialects and lost peoples left in each living language (js/engine/lexicon/relics.js) and the written grammar holy languages lent (js/engine/lexicon/holy-grammar.js); scripts/lang-relics.js. shareOfWords in per cent.', summary, languages: rows }, null, 1) + '\n');
console.log(JSON.stringify(summary, null, 1));
