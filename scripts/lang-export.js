/**
 * Export a generated language to the tools DJ already uses.
 *
 *   node scripts/lang-export.js "Standard Dahen"              everything
 *   node scripts/lang-export.js "Qai" --format sketch         just the grammar
 *   node scripts/lang-export.js "Dahen" --out ./exports
 *   node scripts/lang-export.js --family proto-dahen-kino --leaves
 *
 * Formats: sketch (Markdown), csv, pgd (PolyGlot), lsc (Lexurgy), json, all.
 */

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createProject } from '../js/engine/project.js';
import { familyInputs } from './world.js';
import { lexiconCsv, polyglotPgd, grammarSketch, stageJson } from '../js/engine/export/formats.js';
import { changeSetToLexurgy } from '../js/engine/export/lexurgy.js';
import { scriptOf, writePassage } from '../js/engine/script/use.js';
import { hydrate } from '../js/engine/script/strokes.js';
import { SENTENCES, renderSentence } from '../js/engine/text/sentence.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const doc = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
const configs = JSON.parse(fs.readFileSync(path.join(root, 'data/lang-config.json'), 'utf8'));
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (l) => { let c = l; while (c.parentId) c = byId.get(c.parentId); return c.id; };

const args = process.argv.slice(2);
const flag = (n) => args.includes(`--${n}`);
const val = (n, d) => { const i = args.indexOf(`--${n}`); return i === -1 ? d : args[i + 1]; };
const positional = args.filter((a, i) => !a.startsWith('--') && !(i > 0 && args[i - 1].startsWith('--') && !['--leaves'].includes(args[i - 1])));

const outDir = path.resolve(val('out', path.join(root, 'exports')));
const format = val('format', 'all');

const projects = new Map();
function projectFor(famRoot) {
    if (projects.has(famRoot)) return projects.get(famRoot);
    const tree = doc.languages.filter((l) => rootOf(l) === famRoot);
    const p = createProject({
        tree, names: tree.map((l) => l.name),
        config: { ...configs[famRoot], rootId: famRoot, presentYear: doc.config.presentYear },
        ...familyInputs(famRoot), borrowings: doc.borrowings || [],
    });
    projects.set(famRoot, p);
    return p;
}

// Which languages to export.
let targets = [];
const famFlag = val('family');
if (famFlag) {
    const tree = doc.languages.filter((l) => rootOf(l) === famFlag);
    targets = flag('leaves') ? tree.filter((l) => !tree.some((x) => x.parentId === l.id)) : tree;
} else {
    const nameArg = positional[0] || 'Standard Dahen';
    const l = doc.languages.find((x) => x.id === nameArg || x.name.toLowerCase() === String(nameArg).toLowerCase());
    if (!l) { console.error(`No language "${nameArg}".`); process.exit(1); }
    targets = [l];
}
targets = targets.filter((l) => configs[rootOf(l)]);
if (!targets.length) { console.error('Nothing to export — the family has no entry in data/lang-config.json.'); process.exit(1); }

/**
 * The sketch's last two sections: how the language is written (the script it
 * writes in 1765, its signs with their sounds and their code points in the
 * script's font, and sentences as text in that font, so they show in the
 * script wherever the font is installed: data/fonts), and the canon cities
 * it is the language of (data/gazetteer.json), as its speakers say them.
 */
const readJson = (rel) => { try { return JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8')); } catch { return null; } };
const SCRIPTS = readJson('data/scripts.json');
if (SCRIPTS) { for (const st of SCRIPTS.stages) if (st.logographic) hydrate(st); SCRIPTS.history = readJson('data/history/script-history.json'); }
const FONTS = readJson('data/fonts/index.json');
const GAZ = readJson('data/gazetteer.json');
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const REASON = { rule: 'its rulers\'', colony: 'its colonisers\'', religion: 'its faith\'s', state: 'a fellow official language\'s', family: 'its mother\'s', neighbour: 'a neighbour\'s' };
const DIRECTION = { ltr: 'left to right', rtl: 'right to left', ttb: 'top to bottom', boustrophedon: 'as the ox ploughs' };

function writingSection(node, state) {
    if (!SCRIPTS) return '';
    const year = Math.min(doc.config.presentYear, node.died ?? doc.config.presentYear);
    const sc = scriptOf(SCRIPTS, node.id, year, (x) => byId.get(x)?.parentId);
    const M = ['', '## Writing', ''];
    if (!sc) { M.push(`Not written in ${yr(year)}: no script had reached it.`); return M.join('\n'); }
    const st = sc.stage;
    const via = byId.get(sc.via)?.name ?? sc.via;
    M.push(`Written in the **${st.name}**${sc.since != null ? ` since ${yr(sc.since)}` : ''}${sc.reason && sc.reason !== 'own' ? `, ${REASON[sc.reason] ?? sc.reason} script (${via})` : ''}: ${st.type}, ${DIRECTION[st.direction] ?? st.direction}.`);
    const font = FONTS?.fonts.find((f) => f.stage === st.id && !f.hand);
    const cps = new Map();
    if (font) {
        for (const m of font.map) {
            const k = /^(sign|cap)_.*_(\d+)$/.exec(m.name);
            if (k) cps.set(`${k[1]}:${k[2]}`, m.cp);
            else if (m.kind === 'mark' && m.value?.mark) cps.set(`mark:${m.value.mark}`, m.cp);
        }
        M.push('', `Its font is \`${font.file}\` (${font.family}). The script below is text in the font's own code points: it shows as the script where the font is installed, and as blanks elsewhere.`);
    }
    const at = new Map(st.signs.map((x, i) => [x, i]));
    const textOf = (words) => words.map((w) => w.map((x) => {
        const cp = cps.get(`${x.capital ? 'cap' : 'sign'}:${at.get(x.sign)}`) ?? cps.get(`sign:${at.get(x.sign)}`);
        const mk = x.mark ? cps.get(`mark:${x.mark}`) : null;
        return `${cp ? String.fromCodePoint(cp) : ''}${mk ? String.fromCodePoint(mk) : ''}`;
    }).join('')).join(' ');
    // its signs, with what each writes (word-signs: the first fifty)
    const signs = st.signs.filter((x) => x.value?.sound || x.value?.syllable || x.value?.word).slice(0, st.logographic ? 50 : 80);
    M.push('', `| Sign | ${st.logographic ? 'Word | Read' : 'Sound'} | Code point |`, `|---|---|${st.logographic ? '---|' : ''}---|`);
    for (const x of signs) {
        const cp = cps.get(`sign:${at.get(x)}`);
        M.push(`| ${cp ? String.fromCodePoint(cp) : ''} | ${st.logographic ? `${x.value.word ?? ''} | ${x.value.reading ?? ''}` : (x.value.sound ?? x.value.syllable)} | ${cp ? `U+${cp.toString(16).toUpperCase()}` : ''} |`);
    }
    // a few sentences in the script
    const lines = [];
    for (const sen of SENTENCES.slice(0, 4)) {
        let r = null;
        try { r = renderSentence(state, sen); } catch { r = null; }
        if (!r) continue;
        let words = [];
        try { words = writePassage(st, state, r.words); } catch { words = []; }
        if (font && words.length) lines.push(`> ${textOf(words)}  `, `> **${r.spelling}** /${r.ipa}/  `, `> ${r.english}`, '');
    }
    if (lines.length) M.push('', '### In its script', '', ...lines);
    return M.join('\n');
}

function placesSection(node) {
    if (!GAZ) return '';
    const rows = [];
    for (const [country, s] of Object.entries(GAZ.states)) for (const c of s.cities) if (c.read[node.id]) rows.push({ country, c, r: c.read[node.id] });
    if (!rows.length) return '';
    rows.sort((a, b) => (b.c.capital ? 1 : 0) - (a.c.capital ? 1 : 0) || (b.c.pop ?? 0) - (a.c.pop ?? 0) || a.c.name.localeCompare(b.c.name));
    const M = ['', '## Place names', '', `The canon cities of the countries it is the language of, as its speakers say them (the Views window's Place names, \`npm run gazetteer\`). ${rows.length} in all; the largest:`, '', '| City | Said | Country |', '|---|---|---|'];
    for (const { country, c, r } of rows.slice(0, 25)) M.push(`| ${c.name}${c.capital ? ' (capital)' : ''} | /${r.ipa}/ | ${country} |`);
    return M.join('\n');
}

fs.mkdirSync(outDir, { recursive: true });
const slug = (s) => String(s).toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
const want = (f) => format === 'all' || format === f;
let written = 0;

for (const node of targets) {
    const project = projectFor(rootOf(node));
    let state;
    try { state = project.stateOf(node.id); } catch (err) { console.error(`  ${node.name}: ${err.message}`); continue; }
    if (!state) continue;

    // The line of descent, for the sketch's header.
    const lineage = [];
    for (let s = state; s; s = s.parentId ? project.stateOf(s.parentId) : null) lineage.unshift(s.node?.name ?? s.langId);

    const base = path.join(outDir, slug(node.name));
    const wrote = [];

    if (want('sketch')) {
        fs.writeFileSync(`${base}.md`, `${grammarSketch(state, { name: node.name, lineage })}${writingSection(node, state)}${placesSection(node)}\n`);
        wrote.push('md');
    }
    if (want('csv')) {
        fs.writeFileSync(`${base}.csv`, lexiconCsv(state, { includeArchaic: true }));
        wrote.push('csv');
    }
    if (want('pgd')) {
        fs.writeFileSync(`${base}.pgd`, Buffer.from(polyglotPgd(state, { name: node.name })));
        wrote.push('pgd');
    }
    if (want('json')) {
        fs.writeFileSync(`${base}.json`, stageJson(state));
        wrote.push('json');
    }
    if (want('lsc') && state.changeSet) {
        const parent = state.founding ?? project.stateOf(state.parentId);
        if (parent) {
            fs.writeFileSync(`${base}.lsc`, changeSetToLexurgy(state.changeSet, parent, { name: node.name }));
            wrote.push('lsc');
        }
    }

    written += 1;
    console.log(`  ${node.name.padEnd(24)} ${wrote.join(', ')}`);
}

console.log(`\n${written} language${written === 1 ? '' : 's'} exported to ${outDir}`);
if (want('pgd')) console.log('Open a .pgd directly in PolyGlot; the .csv also imports there if you prefer.');
if (want('lsc')) console.log('The .lsc runs in Lexurgy against the parent stage\'s lexicon.');
