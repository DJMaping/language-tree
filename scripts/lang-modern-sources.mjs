/**
 * Where each living language got its words for modern things, and when:
 *   node --max-old-space-size=12000 scripts/lang-modern-sources.mjs [out.json]
 * One row per modern word: { lang, family, gloss, year, source }, where source
 * is 'own: calque' (a compound of its own), 'own: old word' (an old word given
 * the new sense), 'lastnu', or the trade language it came from. Compared with
 * the World Loanword Database's 48% borrowed for 'the modern world'.
 */
import fs from 'node:fs';
import { worldOf, projectInWorld } from './world.js';

const args = process.argv.slice(2);
const famArg = args.includes('--family') ? args[args.indexOf('--family') + 1] : null;
const out = args.find((a, i) => !a.startsWith('--') && args[i - 1] !== '--family') || 'data/sim/report/modern-sources.json';
const w = worldOf();
const living = w.doc.languages.filter((l) => l.died == null && !w.doc.languages.some((c) => c.parentId === l.id && c.relation === 'stage') && !l.generated);
const rows = [];
const done = new Set();
for (const l of famArg ? living : []) {
    const fam = w.rootOf(l).id;
    if (famArg && fam !== famArg) continue;
    let st;
    try { st = projectInWorld(l.id)?.stateOf(l.id); } catch { continue; }
    if (!st || done.has(l.id)) continue;
    done.add(l.id);
    for (const e of st.entries) {
        if (e.retired || e.paradigm || !e.modern) continue;
        const m = e.modern;
        const source = m.trade ? m.trade : m.strategy === 'loan' ? (e.loan?.from && e.loan.from !== 'lastnu' && !/world language/.test(e.loan?.label || '') ? e.loan.from : 'lastnu') : m.strategy === 'extension' ? 'own: old word' : m.strategy === 'internationalism' ? 'internationalism' : 'own: calque';
        rows.push({ lang: l.id, family: fam, gloss: e.gloss, year: m.year ?? null, source });
    }
}
if (famArg) { fs.writeFileSync(out, JSON.stringify(rows)); process.exit(0); }
// all families: one child process each (one process holding every family runs out of memory)
if (!famArg) {
    const { execFileSync } = await import('node:child_process');
    const roots = [...new Set(living.map((l) => w.rootOf(l).id))].sort();
    const tmp = out + '.part.json';
    rows.length = 0;
    for (const r of roots) {
        execFileSync(process.execPath, ['--max-old-space-size=12000', (await import('node:url')).fileURLToPath(import.meta.url), '--family', r, tmp], { stdio: 'inherit' });
        rows.push(...JSON.parse(fs.readFileSync(tmp, 'utf8')));
    }
    fs.rmSync(tmp);
}
fs.writeFileSync(out, JSON.stringify(rows));
const by = {};
for (const r of rows) by[r.source] = (by[r.source] || 0) + 1;
console.log(rows.length, by);
