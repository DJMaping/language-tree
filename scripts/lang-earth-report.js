/**
 * Andah against Earth on every measure the project has, in one report:
 * data/sim/report/earth-scorecard.md and earth-scorecard.png, worst fits first.
 *
 *   node scripts/lang-earth-report.js                 (measures, about 10 minutes)
 *   node scripts/lang-earth-report.js --from <dir>    (a measured directory)
 *   node scripts/lang-earth-report.js --from <dir> --before <dir>   (before and after columns)
 *
 * A measured directory holds what the existing scripts write, nothing new:
 * scorecard.json (lang-scorecard.js --save; its perLeaf rows carry borrowing,
 * homophony, irregularity and dictionary size per living language),
 * ret/<family>.json (lang-retention.js --json) and typology.txt
 * (typology-score.js, after build-views.js).
 *
 * MISFIT puts every measure on one 0-100 ruler so they can be ranked:
 *   - a distribution (a WALS chapter) is the total variation distance between
 *     Andah's shares and Earth's, as typology-score.js prints it (0 = the same
 *     spread, 100 = nothing in common);
 *   - a single number scores 0 inside its Earth band, otherwise the distance
 *     to the nearer edge as a percentage of the Earth value, capped at 100.
 * The scores are comparable in rank, not in kind; the table gives the numbers.
 */

import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { execFileSync, spawn } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { FEATURES } from '../js/views/typology-bins.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const argVal = (n) => { const i = args.indexOf(`--${n}`); return i === -1 ? null : args[i + 1]; };
const outDir = path.join(root, 'data/sim/report');

// ---------------------------------------------------------------------------
// Measuring (only without --from)
// ---------------------------------------------------------------------------

function run(script, scriptArgs, outFile, heap = 12000) {
    return new Promise((resolve) => {
        const child = spawn(process.execPath, [`--max-old-space-size=${heap}`, path.join(root, script), ...scriptArgs], { cwd: root });
        const chunks = [];
        child.stdout.on('data', (d) => chunks.push(d));
        child.on('close', () => { if (outFile) fs.writeFileSync(outFile, Buffer.concat(chunks)); resolve(); });
    });
}

async function measure(dir) {
    fs.mkdirSync(path.join(dir, 'ret'), { recursive: true });
    const configs = JSON.parse(fs.readFileSync(path.join(root, 'data/lang-config.json'), 'utf8'));
    const fams = Object.keys(configs).filter((k) => !k.startsWith('_'));
    const retention = (async () => {
        const queue = [...fams];
        await Promise.all([0, 1, 2, 3].map(async () => {
            while (queue.length) {
                const f = queue.shift();
                await run('scripts/lang-retention.js', ['--family', f], path.join(dir, 'ret', `${f}.json`), 6000);
            }
        }));
    })();
    await Promise.all([
        run('scripts/lang-scorecard.js', ['--save', path.join(dir, 'scorecard.json')], path.join(dir, 'scorecard.txt')),
        retention,
        run('scripts/build-views.js', [], null).then(() => run('scripts/typology-score.js', [], path.join(dir, 'typology.txt'))),
    ]);
}

// ---------------------------------------------------------------------------
// Reading a measured directory
// ---------------------------------------------------------------------------

const mean = (xs) => (xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : null);
const centile = (xs, p) => {
    if (!xs.length) return null;
    const s = [...xs].sort((a, b) => a - b);
    return s[Math.min(s.length - 1, Math.max(0, Math.round(p * (s.length - 1))))];
};

/** typology-score.js's text: each feature's shares and distance. */
function readTypology(file) {
    const text = fs.readFileSync(file, 'utf8');
    if (!/Mean distance from Earth/.test(text)) throw new Error(`${file}: typology-score.js did not finish`);
    const genera = Number(text.match(/One vote per genus, as WALS samples \((\d+) genera/)?.[1]);
    const out = {};
    let cur = null;
    for (const line of text.split(/\r?\n/)) {
        let m = line.match(/^(\S.*) \(WALS (\d+) languages\)$/);
        if (m) { cur = { label: m[1], n: +m[2], rows: [] }; out[m[1]] = cur; continue; }
        m = line.match(/^ {2}(.+?)\s+Andah\s+(\d+)%\s+Earth\s+(\d+)%$/);
        if (m && cur) { cur.rows.push({ value: m[1].trim(), andah: +m[2], earth: +m[3] }); continue; }
        m = line.match(/^ {2}distance (\d+)$/);
        if (m && cur) { cur.distance = +m[1]; cur = null; }
    }
    const expected = Object.values(FEATURES).length;
    if (Object.keys(out).length < expected * 0.8) throw new Error(`${file}: read ${Object.keys(out).length} of ${expected} features`);
    for (const t of Object.values(out)) t.floor = noiseFloor(t.rows.map((r) => r.earth), genera || 20);
    return out;
}

/**
 * The distance a perfect sampler would still show: Earth's own shares drawn
 * by as many genera as Andah has (one vote each), 400 times, the mean total
 * variation distance from Earth. A WALS chapter is only a misfit beyond this.
 * The draw is seeded, so the floor is the same every run.
 */
function noiseFloor(earthShares, n) {
    const total = earthShares.reduce((a, b) => a + b, 0);
    if (!total) return 0;
    const p = earthShares.map((x) => x / total);
    let seed = 12345;
    const rand = () => { seed = (seed * 1103515245 + 12345) % 2147483648; return seed / 2147483648; };
    let sum = 0;
    const TRIALS = 400;
    for (let t = 0; t < TRIALS; t++) {
        const c = p.map(() => 0);
        for (let i = 0; i < n; i++) {
            let r = rand(), k = 0;
            while (k < p.length - 1 && r >= p[k]) { r -= p[k]; k++; }
            c[k]++;
        }
        sum += p.reduce((a, pk, k) => a + Math.abs(pk - c[k] / n), 0) / 2;
    }
    return Math.round(100 * sum / TRIALS);
}

/** lang-retention.js's per-family counts, as kept per 1000 years over all core meanings. */
function readRetention(dir) {
    const configs = JSON.parse(fs.readFileSync(path.join(root, 'data/lang-config.json'), 'utf8'));
    for (const f of Object.keys(configs).filter((k) => !k.startsWith('_'))) {
        const file = path.join(dir, `${f}.json`);
        if (!fs.existsSync(file) || !fs.readFileSync(file, 'utf8').trim()) throw new Error(`${file}: lang-retention.js gave nothing for ${f}`);
    }
    const perFamily = [];
    let pooled = { 700: [0, 0], 1000: [0, 0], 1500: [0, 0] };
    for (const f of fs.readdirSync(dir).filter((x) => x.endsWith('.json'))) {
        const j = JSON.parse(fs.readFileSync(path.join(dir, f), 'utf8'));
        const byGap = {};
        const root = { all: [0, 0], closed: [0, 0], open: [0, 0], years: null };
        for (const [k, v] of Object.entries(j.out)) {
            const [cat, gap] = k.split('|');
            if (gap === 'root') {
                root.years = v.years;
                root.all[0] += v.kept; root.all[1] += v.n;
                const side = cat === 'open' ? 'open' : cat === 'closed' ? 'closed' : null;
                if (side) { root[side][0] += v.kept; root[side][1] += v.n; }
                continue;
            }
            byGap[gap] ??= [0, 0];
            byGap[gap][0] += v.kept; byGap[gap][1] += v.n;
            pooled[gap][0] += v.kept; pooled[gap][1] += v.n;
        }
        const rates = Object.entries(byGap).filter(([, [, n]]) => n).map(([g, [k, n]]) => (k / n) ** (1000 / g));
        const perMill = ([k, n]) => (n && root.years ? 100 * (k / n) ** (1000 / root.years) : null);
        if (rates.length) perFamily.push({ family: j.family, rate: 100 * mean(rates), years: root.years,
            rootAll: perMill(root.all), rootClosed: perMill(root.closed), rootOpen: perMill(root.open),
            keptAll: root.all[1] ? 100 * root.all[0] / root.all[1] : null });
    }
    const rates = Object.entries(pooled).filter(([, [, n]]) => n).map(([g, [k, n]]) => (k / n) ** (1000 / g));
    return { value: 100 * mean(rates), perFamily };
}

function readDir(dir) {
    const sc = JSON.parse(fs.readFileSync(path.join(dir, 'scorecard.json'), 'utf8'));
    const fams = Object.entries(sc).filter(([k]) => !k.startsWith('_'));
    if (fams.some(([, v]) => !v.perLeaf)) throw new Error(`${dir}/scorecard.json has no perLeaf rows: rerun lang-scorecard.js --save`);
    const leaves = fams.flatMap(([, v]) => v.perLeaf).filter((l) => !l.generated);
    return { leaves, typology: readTypology(path.join(dir, 'typology.txt')), retention: readRetention(path.join(dir, 'ret')) };
}

// ---------------------------------------------------------------------------
// The measures and their Earth figures
// ---------------------------------------------------------------------------

/**
 * Single-number measures. `band` is Earth's, `earth` the figure it is built
 * around, `src` where it comes from. The WOLD bands are its 41-language mean
 * plus or minus a fifth: a mean over 160 languages should sit close to the
 * world's mean even though single languages range from 1% (Mandarin) to 63%
 * (Selice Romani) borrowed.
 */
const SCALARS = [
    { key: 'retention', loss: true, label: 'Basic words kept per 1000 years', unit: '%', earth: 81, band: [78, 88],
        src: 'Lees 1953 (Swadesh 200 list, 81%); Swadesh 1955 (100 list, 86%); Pagel, Atkinson & Meade 2007 (rates vary by meaning but the list average holds)',
        get: (d) => ({ value: d.retention.value, spread: d.retention.perFamily.map((f) => f.rate) }) },
    { key: 'retentionRoot', loss: true, label: 'Basic words kept, whole family depth (per 1000 yrs)', unit: '%', earth: 84, band: [78, 90],
        src: 'Swadesh/Lees rates as above; over 2,000-7,000 years per-word rates differ (Pagel et al. 2007), so the per-millennium equivalent sits a little higher; Dyen, Kruskal & Black 1992 (Indo-European branches about 6,000 years apart share roughly a quarter of the 200 list, about half kept per lineage)',
        get: (d) => familyStat(d, 'rootAll') },
    { key: 'retentionClosed', loss: true, label: 'Closed-class basic words kept, whole depth (per 1000 yrs)', unit: '%', earth: 93, band: [87, 97],
        src: 'Pagel, Atkinson & Meade 2007: pronouns, numerals and question words have half-lives of about 5,000-20,000 years, other function words (and, in, with, if) less',
        get: (d) => familyStat(d, 'rootClosed') },
    { key: 'retentionOpen', loss: true, label: 'Open-class basic words kept, whole depth (per 1000 yrs)', unit: '%', earth: 80, band: [74, 86],
        src: 'Pagel, Atkinson & Meade 2007: nouns, verbs and adjectives of the Swadesh list mostly have half-lives of 1,000-5,000 years',
        get: (d) => familyStat(d, 'rootOpen') },
    { key: 'loanAll', label: 'Words borrowed, all', unit: '%', earth: 24.2, band: [19.4, 29],
        src: 'WOLD, Tadmor 2009 (41 languages, 1,460 meanings: mean 24.2%)', get: (d) => leafStat(d, 'loanAll') },
    { key: 'loanN', label: 'Nouns borrowed', unit: '%', earth: 31.2, band: [25, 37.4],
        src: 'WOLD, Tadmor 2009 (nouns 31.2%)', get: (d) => leafStat(d, 'loanN') },
    { key: 'loanV', label: 'Verbs borrowed', unit: '%', earth: 14, band: [11.2, 16.8],
        src: 'WOLD, Tadmor 2009 (verbs 14.0%)', get: (d) => leafStat(d, 'loanV') },
    { key: 'loanAdj', label: 'Adjectives borrowed', unit: '%', earth: 15.2, band: [12.2, 18.2],
        src: 'WOLD, Tadmor 2009 (adjectives 15.2%)', get: (d) => leafStat(d, 'loanAdj') },
    { key: 'loanModern', label: 'Modern-world words borrowed', unit: '%', earth: 48.3, band: [38.6, 58],
        src: 'WOLD semantic field 23 "the modern world" (48.3%), Tadmor 2009', get: (d) => leafStat(d, 'loanModern') },
    { key: 'coreHomo', label: 'Core words sharing a form (homophony)', unit: '%', earth: 7.4, band: [0, 15],
        src: 'Rodd, Gaskell & Marslen-Wilson 2002 (about 7% of common English words are homonyms); band is the scorecard target', get: (d) => leafStat(d, 'coreHomo') },
    { key: 'lexHomo', label: 'All words sharing a form (homophony)', unit: '%', earth: 7.4, band: [0, 20],
        src: 'as above; band is the scorecard target (Mandarin-like languages run higher)', get: (d) => leafStat(d, 'lexHomo') },
    { key: 'irregular', label: 'Inherited core words touched by irregular change', unit: '%', earth: 15, band: [5, 20], unranked: true,
        src: 'NOT RANKED: no published Earth figure; the band is the scorecard target (regular change with sporadic exceptions: analogy, lexical diffusion, Wang 1969)', get: (d) => leafStat(d, 'irregular') },
    { key: 'meanings', label: 'Meanings in the dictionary', unit: '', earth: 1460, band: [1460, 42000], unranked: true,
        src: 'NOT RANKED (the concept list is set by design): WOLD\'s list is 1,460 meanings; Brysbaert et al. 2016, a median adult English speaker knows about 42,000 lemmas', get: (d) => leafStat(d, 'meanings') },
];

function familyStat(d, k) {
    const fams = d.retention.perFamily.filter((f) => f[k] != null && f.years >= 1500);
    const xs = fams.map((f) => f[k]);
    return { value: mean(xs), spread: xs };
}

function leafStat(d, k) {
    const xs = d.leaves.map((l) => l[k]).filter((x) => x != null);
    return { value: mean(xs), spread: xs };
}

/** The WALS chapters named in the brief, then every other one typology-score.js compares. */
const HEADLINE = {
    'Consonant inventory': '1A', 'Vowel qualities': '2A', 'Syllable structure': '12A',
    Tone: '13A', 'Basic word order': '81A', 'Number of cases': '49A',
};

function scalarMisfit(m, v) {
    if (v == null || m.unranked) return null;
    // A retention rate is scored on what is LOST (100 - r): 98% against
    // Earth's 93% is a loss rate a quarter of Earth's, not 5% out.
    if (m.loss) return scalarMisfit({ earth: 100 - m.earth, band: [100 - m.band[1], 100 - m.band[0]] }, 100 - v);
    const [lo, hi] = m.band;
    if (v >= lo && v <= hi) return 0;
    const dist = v < lo ? lo - v : v - hi;
    return Math.min(100, Math.round(100 * dist / m.earth));
}

function rowsOf(d) {
    const rows = [];
    for (const m of SCALARS) {
        const { value, spread } = m.get(d);
        rows.push({ kind: 'scalar', key: m.key, label: m.label, unit: m.unit, earth: m.earth, band: m.band, src: m.src,
            value, p10: centile(spread, 0.1), p90: centile(spread, 0.9), n: spread.length, misfit: scalarMisfit(m, value) });
    }
    for (const [label, t] of Object.entries(d.typology)) {
        if (t.distance == null) continue;
        const wals = HEADLINE[label] || null;
        rows.push({ kind: 'dist', key: label, label: `${label}`, headline: !!wals, rows: t.rows, distance: t.distance, floor: t.floor,
            misfit: Math.max(0, t.distance - t.floor),
            src: `WALS${wals ? ` ${wals}` : ''} (${t.n} languages), one vote per Andah genus; distance ${t.distance}, sampling floor ${t.floor}` });
    }
    return rows;
}

// ---------------------------------------------------------------------------
// Writing
// ---------------------------------------------------------------------------

const fmt = (v, unit) => (v == null ? '-' : `${unit === '%' ? v.toFixed(1) : Math.round(v).toLocaleString('en-GB')}${unit}`);
const distText = (rows, side) => rows.filter((r) => r[side] >= 5).map((r) => `${r.value} ${r[side]}%`).join(', ');

function markdown(rows, before) {
    const prev = before ? new Map(before.map((r) => [r.key, r])) : null;
    const L = [];
    L.push('# Andah against Earth', '');
    L.push(`Generated by \`node scripts/lang-earth-report.js\` on ${new Date().toISOString().slice(0, 10)}. Living languages only (generated old dialects left out). Worst fit first.`, '');
    L.push('**Misfit** ranks every measure on one ruler (retention rates are scored on the share lost, 100 less the rate): for a WALS chapter, the total variation distance between Andah\'s and Earth\'s shares (0 = the same spread, 100 = nothing in common) less its sampling floor (the distance Earth\'s own shares give when drawn by as many genera as Andah has, so a chapter at or under its floor is as close as Andah can measure); for a single number, 0 inside the Earth band, otherwise the distance to the band as a percentage of the Earth figure (capped at 100).', '');
    L.push(`| Measure | Andah | Earth | Misfit${prev ? ' (before)' : ''} | Earth source |`);
    L.push('|---|---|---|---|---|');
    for (const r of rows) {
        const was = prev?.get(r.key);
        const mis = `${r.misfit ?? '-'}${was && was.misfit !== r.misfit ? ` (${was.misfit})` : ''}`;
        if (r.kind === 'scalar') {
            const andah = `${fmt(r.value, r.unit)} (10-90%: ${fmt(r.p10, r.unit)}-${fmt(r.p90, r.unit)})${was && was.value != null ? `; before ${fmt(was.value, r.unit)}` : ''}`;
            L.push(`| ${r.label} | ${andah} | ${fmt(r.earth, r.unit)} (band ${r.band.map((x) => fmt(x, r.unit)).join('-')}) | ${mis} | ${r.src} |`);
        } else {
            L.push(`| ${r.label}${r.headline ? ' **' + HEADLINE[r.key] + '**' : ''} | ${distText(r.rows, 'andah')} | ${distText(r.rows, 'earth')} | ${mis} | ${r.src} |`);
        }
    }
    L.push('', 'Distributions list each value held by at least 5% on that side. Retention is pooled over every family\'s living languages against their ancestors 700, 1000 and 1500 years back (lang-retention.js), its spread over families. The whole-depth rows count the same thing against each family\'s proto-language as founded (families at least 1,500 years deep), as a per-millennium rate: a meaning is kept only while the very same word still carries it, so a word replaced by a derivative or compound of its own root counts as lost (a view that follows roots will read higher). The other single numbers are means over living languages, spread 10th to 90th centile.', '');
    return L.join('\n');
}

const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;');
const PALETTE = ['#4e79a7', '#f28e2b', '#59a14f', '#e15759', '#b07aa1', '#76b7b2', '#edc948', '#9c755f', '#bab0ac', '#ff9da7'];

function svg(rows) {
    const W = 1400, rowH = 40, top = 70, labelW = 420, plotX = labelW + 20, plotW = 700, misX = plotX + plotW + 30;
    const H = top + rows.length * rowH + 40;
    const out = [`<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" font-family="Segoe UI, sans-serif" font-size="13">`,
        `<rect width="${W}" height="${H}" fill="#fff"/>`,
        `<text x="20" y="30" font-size="20" font-weight="600">Andah against Earth, worst fit first</text>`,
        `<text x="20" y="52" fill="#555">Single numbers: grey band = Earth, black tick = Earth figure, dot = Andah mean, line = Andah 10-90%. WALS chapters: top bar Earth, bottom bar Andah.</text>`,
        `<text x="${misX}" y="${top - 8}" fill="#555">misfit (0-100)</text>`];
    rows.forEach((r, i) => {
        const y = top + i * rowH;
        if (i % 2) out.push(`<rect x="0" y="${y}" width="${W}" height="${rowH}" fill="#f6f6f6"/>`);
        out.push(`<text x="20" y="${y + 24}">${esc(r.label)}${r.headline ? ` (${HEADLINE[r.key]})` : ''}</text>`);
        if (r.kind === 'scalar') {
            const vals = [r.band[0], r.band[1], r.value, r.p10, r.p90, r.earth].filter((x) => x != null);
            let lo = Math.min(0, ...vals), hi = Math.max(...vals) * 1.08 || 1;
            if (r.key === 'meanings') lo = 0;
            const X = (v) => plotX + ((v - lo) / (hi - lo)) * plotW;
            out.push(`<line x1="${plotX}" x2="${plotX + plotW}" y1="${y + 20}" y2="${y + 20}" stroke="#ccc"/>`);
            out.push(`<rect x="${X(r.band[0])}" y="${y + 9}" width="${Math.max(2, X(r.band[1]) - X(r.band[0]))}" height="22" fill="#bbb" opacity="0.6"/>`);
            out.push(`<line x1="${X(r.earth)}" x2="${X(r.earth)}" y1="${y + 6}" y2="${y + 34}" stroke="#000" stroke-width="2"/>`);
            if (r.p10 != null) out.push(`<line x1="${X(r.p10)}" x2="${X(r.p90)}" y1="${y + 20}" y2="${y + 20}" stroke="#d62728" stroke-width="3"/>`);
            if (r.value != null) out.push(`<circle cx="${X(r.value)}" cy="${y + 20}" r="6" fill="#d62728"/>`);
            out.push(`<text x="${plotX}" y="${y + 37}" font-size="10" fill="#777">${fmt(lo, r.unit)}</text><text x="${plotX + plotW}" y="${y + 37}" font-size="10" fill="#777" text-anchor="end">${fmt(hi, r.unit)}</text>`);
            out.push(`<text x="${plotX + plotW + 4}" y="${y + 24}" font-size="11" text-anchor="start" fill="#d62728"></text>`);
            out.push(`<text x="${labelW + 10}" y="${y + 24}" text-anchor="end" fill="#d62728" font-size="12">${fmt(r.value, r.unit)}</text>`);
        } else {
            const values = r.rows.map((x) => x.value);
            for (const [side, yy] of [['earth', y + 6], ['andah', y + 21]]) {
                let x = plotX;
                const total = r.rows.reduce((a, b) => a + b[side], 0) || 1;
                for (const row of r.rows) {
                    const w = (row[side] / total) * plotW;
                    if (w <= 0) continue;
                    out.push(`<rect x="${x}" y="${yy}" width="${w}" height="13" fill="${PALETTE[values.indexOf(row.value) % PALETTE.length]}"><title>${esc(row.value)} ${row[side]}%</title></rect>`);
                    if (w > 60) out.push(`<text x="${x + 3}" y="${yy + 10}" font-size="9" fill="#fff">${esc(row.value.slice(0, Math.floor(w / 6)))}</text>`);
                    x += w;
                }
            }
            out.push(`<text x="${plotX - 4}" y="${y + 16}" font-size="9" text-anchor="end" fill="#555">Earth</text><text x="${plotX - 4}" y="${y + 31}" font-size="9" text-anchor="end" fill="#555">Andah</text>`);
        }
        const m = r.misfit ?? 0;
        out.push(`<rect x="${misX}" y="${y + 12}" width="${m * 2}" height="16" fill="${m >= 40 ? '#d62728' : m >= 20 ? '#f28e2b' : '#59a14f'}"/>`);
        out.push(`<text x="${misX + m * 2 + 6}" y="${y + 25}">${r.misfit ?? '-'}</text>`);
    });
    out.push('</svg>');
    return { text: out.join('\n'), W, H };
}

function writePng(svgText, W, H, pngPath) {
    const edge = ['C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Microsoft/Edge/Application/msedge.exe'].find((p) => fs.existsSync(p));
    if (!edge) { console.log('Edge not found: wrote the SVG only'); return false; }
    const html = path.join(os.tmpdir(), `earth-scorecard-${process.pid}.html`);
    fs.writeFileSync(html, `<!doctype html><html><body style="margin:0">${svgText}</body></html>`);
    execFileSync(edge, ['--headless', '--disable-gpu', '--hide-scrollbars', `--screenshot=${pngPath}`, `--window-size=${W},${H}`, pathToFileURL(html).href], { stdio: 'ignore' });
    fs.rmSync(html, { force: true });
    return true;
}

// ---------------------------------------------------------------------------

let dir = argVal('from');
if (!dir) {
    dir = fs.mkdtempSync(path.join(os.tmpdir(), 'earth-report-'));
    console.log(`Measuring into ${dir} ...`);
    await measure(dir);
}
const byMisfit = (a, b) => (b.misfit ?? -1) - (a.misfit ?? -1) || (b.headline ? 1 : 0) - (a.headline ? 1 : 0);
const rows = rowsOf(readDir(dir)).sort(byMisfit);
const before = argVal('before') ? rowsOf(readDir(argVal('before'))) : null;
fs.mkdirSync(outDir, { recursive: true });
fs.writeFileSync(path.join(outDir, 'earth-scorecard.md'), markdown(rows, before));
const s = svg(rows);
fs.writeFileSync(path.join(outDir, 'earth-scorecard.svg'), s.text);
const png = writePng(s.text, s.W, s.H, path.join(outDir, 'earth-scorecard.png'));
console.log(`Wrote data/sim/report/earth-scorecard.md, .svg${png ? ', .png' : ''}`);
for (const r of rows.slice(0, 15)) console.log(`${String(r.misfit).padStart(4)}  ${r.label}${r.kind === 'scalar' ? `  ${fmt(r.value, r.unit)} vs ${fmt(r.earth, r.unit)}` : ''}`);
