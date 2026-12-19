/**
 * How well each adopted script fits the language that took it up, before and
 * after adaptation (js/engine/script/adapt.js).
 *
 *   node scripts/script-adapt-report.js [--year 1765] [--examples 12] [--lang id]
 *
 * For every living language whose script is another people's (history reason
 * other than "own"): phonemes with no letter (the script leaves them to a
 * nearest-letter fallback) and letters with no sound in the language, before
 * and after. Reads data/scripts.json and the history; writes nothing.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { scriptOf } from '../js/engine/script/use.js';
import { coverage } from '../js/engine/script/adapt.js';
import { stateInWorld } from './world.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const arg = (k, d) => { const i = process.argv.indexOf(`--${k}`); return i > 0 ? process.argv[i + 1] : d; };
const year = +arg('year', 1765), nExamples = +arg('examples', 12), only = arg('lang', null);
const data = JSON.parse(fs.readFileSync(path.join(root, 'data/scripts.json'), 'utf8'));
const hist = JSON.parse(fs.readFileSync(path.join(root, 'data/history/script-history.json'), 'utf8'));
const doc = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
const langs = new Map(doc.languages.map((l) => [l.id, l]));
const parentOf = (id) => langs.get(id)?.parentId;
const withHistory = { ...data, history: hist };

const rows = [];
for (const l of doc.languages) {
    if (l.died != null || l.reconstructed || (only && l.id !== only)) continue;
    const sc = scriptOf(withHistory, l.id, year, parentOf);
    if (!sc || sc.reason === 'own' || sc.stage.language === l.id) continue;
    let st = null;
    try { st = stateInWorld(l.id, year); } catch { st = null; }
    if (!st?.inventory) continue;
    const c = coverage(sc.stage, st);
    rows.push({ id: l.id, stage: sc.stage.id, type: sc.stage.type, reason: sc.reason, ...c });
}
const sum = (f) => rows.reduce((n, r) => n + f(r), 0);
const reasons = {};
for (const r of rows) reasons[r.reason] = (reasons[r.reason] || 0) + 1;
console.log(`${rows.length} living languages (${year}) write another people's script  ${JSON.stringify(reasons)}`);
console.log(`phonemes with no letter : ${sum((r) => r.missingBefore)} before, ${sum((r) => r.missingAfter)} after  (languages affected ${rows.filter((r) => r.missingBefore).length} -> ${rows.filter((r) => r.missingAfter).length})`);
console.log(`letters with no sound   : ${sum((r) => r.unusedBefore)} before, ${sum((r) => r.unusedAfter)} after  (languages affected ${rows.filter((r) => r.unusedBefore).length} -> ${rows.filter((r) => r.unusedAfter).length})`);
const A = (f) => sum((r) => r.adapted.adapted ? f(r.adapted.adapted) : 0);
console.log(`made ${A((a) => a.made.length)}, digraphs ${A((a) => a.digraphs.length)}, repurposed ${A((a) => a.repurposed.length)}, dropped ${A((a) => a.dropped.length)}, kept for loanwords ${A((a) => a.loanOnly.length)}`);
for (const t of ['alphabet', 'abjad', 'abugida']) {
    const rs = rows.filter((r) => r.type === t);
    console.log(`  ${t.padEnd(9)} n=${String(rs.length).padStart(3)}  no-letter ${rs.reduce((n, r) => n + r.missingBefore, 0)} -> ${rs.reduce((n, r) => n + r.missingAfter, 0)}   unused ${rs.reduce((n, r) => n + r.unusedBefore, 0)} -> ${rs.reduce((n, r) => n + r.unusedAfter, 0)}`);
}
const shown = rows.filter((r) => r.adapted.adapted).sort((a, b) => b.missingBefore - a.missingBefore).slice(0, nExamples);
for (const r of shown) { const a = r.adapted.adapted; console.log(`\n${r.id} (${r.stage}, ${r.type}): no letter ${r.missingBefore}->${r.missingAfter}, unused ${r.unusedBefore}->${r.unusedAfter}\n  made: ${a.made.join('; ') || '-'}\n  digraphs: ${a.digraphs.join('; ') || '-'}  repurposed: ${a.repurposed.join('; ') || '-'}\n  dropped: ${a.dropped.join(' ') || '-'}  loanwords: ${a.loanOnly.join(' ') || '-'}`); }
