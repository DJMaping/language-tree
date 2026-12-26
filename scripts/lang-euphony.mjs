/**
 * How pleasant each living language SOUNDS: a measured score, nothing changed.
 *
 *   node --max-old-space-size=12000 scripts/lang-euphony.mjs            (all families, one child process each)
 *   node --max-old-space-size=12000 scripts/lang-euphony.mjs --family proto-arten   (one family, JSON on stdout)
 *   node scripts/lang-euphony.mjs --aggregate        (re-score from data/cache/euphony/*.json, no derivation)
 *
 * Writes data/sim/report/euphony.csv and euphony.png (headless Edge).
 *
 * WHAT THE RESEARCH SUPPORTS (web-checked 19 Dec 2026; abstracts and summaries, not full texts):
 *   - Reiterer et al. 2020 (45 raters, languages rated on beauty/eroticism scales): familiarity raised
 *     ratings, and simpler syllable structure and higher sonority also predicted more favourable
 *     judgements, though socio-cultural factors explained about two thirds of the variance. (Known
 *     here only through summaries in Kogan & Reiterer 2021 and Anikin et al. 2023; paper not read.)
 *   - Kogan & Reiterer 2021, Front. Hum. Neurosci. 15:578594: 16 European languages, "we like it flat
 *     and fast, but not melodious" (acoustic, not inventory, features).
 *   - A 24-European-language study (PMC11583514) found judgements dominated by listener variability, with
 *     few robust phonetic predictors: the replication that did not hold up.
 *   - Anikin, Aseyev & Erben Johansson 2023, PNAS, "Do some languages sound more beautiful than others?":
 *     2,125 recordings of 228 languages, 820 raters; familiarity boosted liking (about 12%); no tested
 *     phonetic feature (phoneme classes, inventory size, typicality) was a robust predictor; most
 *     languages fell within 2-3% of each other once familiarity was controlled.
 *   - Mooshammer & Xia 2023, ICPhS, "Testing the sound-driven hypothesis: An online rating experiment on
 *     the phonaesthetics of constructed languages": 14 conlangs; negative judgements were consistent
 *     across listeners, pleasantness depended on the listener's first language.
 *   - Crystal's folk list of "pleasant" sound (sonorants l m n r, open syllables, few obstruent clusters,
 *     few harsh back/guttural sounds): I could NOT verify the source text; treated as folk aesthetics.
 * So this is NOT a prediction of listener ratings. It is a transparent index of the one folk dimension
 * (sonority, openness, softness) that the studies tested and mostly failed to confirm.
 *
 * FORMULA. Per living leaf, over its lexemes (not paradigm cells, not
 * retired), each word weighted by token frequency 10^zipf (rank fallback):
 *   son   = share of segments that are sonorant (vowels, nasals, liquids,
 *           trills, taps, laterals, glides)                         [+]
 *   open  = share of syllables with no coda                         [+]
 *   clus  = share of syllables whose onset or coda is 2+ consonants [-]
 *   gutt  = share of segments that are uvular, pharyngeal, glottal stop,
 *           ejective/glottalised, or velar fricative                [-]
 *   syl   = mean syllables per word (reported, NOT scored: the research gives no direction)
 * z-score each of son/open/clus/gutt across all living leaves of all families,
 * meanZ = (z_son + z_open - z_clus - z_gutt) / 4, then
 * score = clamp(50 + 25 * meanZ / sd(meanZ), 0, 100). 50 = the average Andah language,
 * so the scale is RELATIVE to Andah, not to Earth. Earth is left out: there is
 * no word-frequency corpus of Earth languages in the repo, and inventories alone
 * cannot give these token-weighted parts honestly.
 */

import fs from 'node:fs';
import path from 'node:path';
import { spawnSync, execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const argVal = (n) => { const i = args.indexOf(`--${n}`); return i === -1 ? null : args[i + 1]; };
const cacheDir = path.join(root, 'data/cache/euphony');
const outDir = path.join(root, 'data/sim/report');
const read = (rel) => JSON.parse(fs.readFileSync(path.join(root, rel), 'utf8'));
const doc = read('data/languages.json');
const configs = read('data/lang-config.json');
const byId = new Map(doc.languages.map((l) => [l.id, l]));
const rootOf = (l) => { let c = l; while (c.parentId) c = byId.get(c.parentId); return c.id; };
const familyIds = Object.keys(configs).filter((id) => !id.startsWith('_') && byId.has(id));

// ---------------------------------------------------------------------------
// One family: derive and measure its living leaves
// ---------------------------------------------------------------------------
async function measureFamily(famId) {
    const { createProject } = await import('../js/engine/project.js');
    const { familyInputs } = await import('./world.js');
    const { syllabify } = await import('../js/engine/phonology/phonotactics.js');
    const { liveLexemes } = await import('./measures.js');
    const tree = doc.languages.filter((l) => rootOf(l) === famId);
    const project = createProject({
        tree, names: tree.map((l) => l.name),
        config: { ...configs[famId], rootId: famId, presentYear: doc.config.presentYear },
        ...familyInputs(famId), borrowings: doc.borrowings || [],
    });
    const leaves = tree.filter((l) => !tree.some((x) => x.parentId === l.id) && l.died == null && !l.diverged);
    const SON_MANNER = new Set(['nasal', 'trill', 'tap', 'approximant']);
    const isSon = (p) => p.type === 'V' || p.f.lateral || SON_MANNER.has(p.f.manner);
    const isGutt = (p) => p.type === 'C' && (['uvular', 'pharyngeal'].includes(p.f.place)
        || (p.f.place === 'glottal' && p.f.manner === 'stop') || p.f.glottalised || p.f.ejective
        || (p.f.place === 'velar' && p.f.manner === 'fricative'));
    const out = [];
    for (const leaf of leaves) {
        let st; try { st = project.stateOf(leaf.id); } catch { continue; }
        const live = liveLexemes(st);
        const acc = { w: 0, seg: 0, son: 0, gutt: 0, syl: 0, open: 0, clus: 0, wordSyl: 0 };
        const un = { w: 0, seg: 0, son: 0, gutt: 0, syl: 0, open: 0, clus: 0, wordSyl: 0 };
        let used = 0;
        for (const e of live) {
            const form = e.form;
            let sylls;
            try { sylls = syllabify(form, st.phonotactics); } catch { continue; }
            const nSyl = sylls.filter((s) => s.nucleus.length).length;
            if (!nSyl) continue;
            const open = sylls.filter((s) => s.nucleus.length && !s.coda.length).length;
            const clus = sylls.filter((s) => s.nucleus.length && (s.onset.length > 1 || s.coda.length > 1)).length;
            const son = form.filter(isSon).length, gutt = form.filter(isGutt).length;
            const wt = Number.isFinite(e.zipf) ? 10 ** (e.zipf - 3) : (e.rank ? 1 / e.rank : 1);
            for (const [a, k] of [[acc, wt], [un, 1]]) {
                a.w += k; a.seg += k * form.length; a.son += k * son; a.gutt += k * gutt;
                a.syl += k * nSyl; a.open += k * open; a.clus += k * clus; a.wordSyl += k * nSyl;
            }
            used++;
        }
        const parts = (a) => ({
            son: a.son / a.seg, open: a.open / a.syl, clus: a.clus / a.syl, gutt: a.gutt / a.seg, syl: a.wordSyl / a.w,
        });
        out.push({ id: leaf.id, name: leaf.name, family: famId, words: used, tok: parts(acc), typ: parts(un) });
    }
    return out;
}

// ---------------------------------------------------------------------------
// Aggregate: z-scores, score, CSV, chart
// ---------------------------------------------------------------------------
const mean = (xs) => xs.reduce((a, b) => a + b, 0) / xs.length;
const sd = (xs) => { const m = mean(xs); return Math.sqrt(mean(xs.map((x) => (x - m) ** 2))) || 1; };
const median = (xs) => { const s = [...xs].sort((a, b) => a - b); const h = s.length >> 1; return s.length % 2 ? s[h] : (s[h - 1] + s[h]) / 2; };

function score(rows, key) {
    const SIGN = { son: 1, open: 1, clus: -1, gutt: -1 };
    const stat = {};
    for (const k of Object.keys(SIGN)) { const v = rows.map((r) => r[key][k]); stat[k] = { m: mean(v), s: sd(v) }; }
    const mz = rows.map((r) => mean(Object.keys(SIGN).map((k) => SIGN[k] * (r[key][k] - stat[k].m) / stat[k].s)));
    const s = sd(mz);
    rows.forEach((r, i) => { r[key].meanZ = mz[i]; r[key].score = Math.max(0, Math.min(100, 50 + 25 * mz[i] / s)); });
}

function aggregate() {
    const rows = [];
    for (const f of fs.readdirSync(cacheDir)) if (f.endsWith('.json')) rows.push(...JSON.parse(fs.readFileSync(path.join(cacheDir, f), 'utf8')));
    if (!rows.length) throw new Error('no cache; run without --aggregate');
    score(rows, 'tok'); score(rows, 'typ');
    rows.sort((a, b) => b.tok.score - a.tok.score);
    const famName = (id) => byId.get(id)?.name || id;
    const q = (s) => `"${String(s).replaceAll('"', '""')}"`;
    const csv = ['language,id,family,score,score_type_weighted,sonorant_share,open_syllable_share,cluster_syllable_share,guttural_share,mean_syllables,words'];
    for (const r of rows) csv.push([q(r.name), r.id, q(famName(r.family)), r.tok.score.toFixed(1), r.typ.score.toFixed(1),
        r.tok.son.toFixed(4), r.tok.open.toFixed(4), r.tok.clus.toFixed(4), r.tok.gutt.toFixed(4), r.tok.syl.toFixed(2), r.words].join(','));
    fs.mkdirSync(outDir, { recursive: true });
    fs.writeFileSync(path.join(outDir, 'euphony.csv'), csv.join('\n') + '\n');

    const fams = [...new Set(rows.map((r) => r.family))].map((f) => {
        const rs = rows.filter((r) => r.family === f);
        return { id: f, name: famName(f), rows: rs, med: median(rs.map((r) => r.tok.score)) };
    }).sort((a, b) => b.med - a.med);
    const corr = (() => { const a = rows.map((r) => r.tok.score), b = rows.map((r) => r.typ.score), ma = mean(a), mb = mean(b);
        return a.reduce((s, x, i) => s + (x - ma) * (b[i] - mb), 0) / (a.length * sd(a) * sd(b)); })();
    const summary = { n: rows.length, corrTokenVsType: +corr.toFixed(3), top: rows.slice(0, 10).map((r) => [r.name, +r.tok.score.toFixed(1)]),
        bottom: rows.slice(-10).reverse().map((r) => [r.name, +r.tok.score.toFixed(1)]),
        families: fams.map((f) => [f.name, f.rows.length, +f.med.toFixed(1)]) };
    fs.writeFileSync(path.join(outDir, 'euphony-summary.json'), JSON.stringify(summary, null, 1));
    chart(fams, rows);
    console.log(JSON.stringify(summary, null, 1));
}

function chart(fams, rows) {
    const W = 1500, rowH = 26, top = 110, left = 230, right = 60, H = top + fams.length * rowH + 70;
    const x = (v) => left + (v / 100) * (W - left - right);
    const extremes = new Map();
    rows.slice(0, 5).forEach((r) => extremes.set(r.id, 'soft'));
    rows.slice(-5).forEach((r) => extremes.set(r.id, 'harsh'));
    const esc = (s) => String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;');
    let svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" font-family="Segoe UI, Arial, sans-serif">
<rect width="${W}" height="${H}" fill="#fbfaf7"/>
<text x="24" y="34" font-size="22" font-weight="600" fill="#222">How pleasant the living languages sound (sonority index, 0-100)</text>
<text x="24" y="58" font-size="13" fill="#555">Each dot is one living language, 1765 lexicon, token-weighted. Score = mean z of sonorant share, open syllables, (-) clusters, (-) guttural sounds; 50 = the average Andah language.</text>
<text x="24" y="76" font-size="13" fill="#555">A folk-aesthetic index (Crystal; Reiterer et al.), not a prediction of listener ratings: the large rating studies found no robust phonetic predictor. Earth languages are left out (no honest way to compute them here). Bars: family median.</text>`;
    for (let v = 0; v <= 100; v += 10) svg += `<line x1="${x(v)}" y1="${top - 10}" x2="${x(v)}" y2="${top + fams.length * rowH}" stroke="${v === 50 ? '#999' : '#e4e1d8'}"/><text x="${x(v)}" y="${top - 16}" font-size="11" fill="#666" text-anchor="middle">${v}</text>`;
    const hue = (i) => `hsl(${(i * 47) % 360},55%,42%)`;
    fams.forEach((f, i) => {
        const y = top + i * rowH + rowH / 2;
        svg += `<text x="${left - 10}" y="${y + 4}" font-size="12" fill="#222" text-anchor="end">${esc(f.name)} (${f.rows.length})</text>`;
        svg += `<line x1="${x(f.med)}" y1="${y - 10}" x2="${x(f.med)}" y2="${y + 10}" stroke="#111" stroke-width="3"/>`;
        f.rows.forEach((r, j) => {
            const ex = extremes.get(r.id);
            svg += `<circle cx="${x(r.tok.score)}" cy="${y + ((j % 3) - 1) * 3}" r="${ex ? 5.5 : 3.6}" fill="${ex === 'soft' ? '#1a8a5a' : ex === 'harsh' ? '#c0392b' : hue(i)}" fill-opacity="${ex ? 1 : 0.6}" stroke="${ex ? '#000' : 'none'}" stroke-width="0.8"><title>${esc(r.name)} ${r.tok.score.toFixed(1)}</title></circle>`;
            if (ex) svg += `<text x="${x(r.tok.score) + (ex === 'harsh' ? 8 : -8)}" y="${y - 9}" font-size="11" font-weight="600" fill="${ex === 'soft' ? '#1a8a5a' : '#c0392b'}" text-anchor="${ex === 'harsh' ? 'start' : 'end'}">${esc(r.name)} ${r.tok.score.toFixed(0)}</text>`;
        });
    });
    svg += `<text x="24" y="${H - 22}" font-size="12" fill="#444">Green: five softest languages. Red: five harshest. Families sorted by median, softest at top. Parts and scores: euphony.csv.</text></svg>`;
    const html = path.join(outDir, 'euphony.html');
    fs.writeFileSync(html, `<!doctype html><html><body style="margin:0">${svg}</body></html>`);
    const png = path.join(outDir, 'euphony.png');
    const edge = ['C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Microsoft/Edge/Application/msedge.exe'].find((p) => fs.existsSync(p));
    if (!edge) { console.log('No Edge: SVG/HTML only'); return; }
    execFileSync(edge, ['--headless', '--disable-gpu', `--screenshot=${png}`, `--window-size=${W},${H}`, '--hide-scrollbars', 'file:///' + html.replaceAll('\\', '/')], { stdio: 'ignore' });
    fs.unlinkSync(html);
}

// ---------------------------------------------------------------------------
const fam = argVal('family');
if (fam) {
    process.stdout.write('\n@@' + JSON.stringify(await measureFamily(fam)) + '\n');
} else {
    if (!args.includes('--aggregate')) {
        fs.mkdirSync(cacheDir, { recursive: true });
        for (const id of familyIds) {
            const t = Date.now();
            const r = spawnSync(process.execPath, ['--max-old-space-size=12000', fileURLToPath(import.meta.url), '--family', id], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
            const m = (r.stdout || '').match(/\n@@(.*)\n/);
            if (!m) { console.error(`${id}: FAILED ${String(r.stderr).slice(-300)}`); continue; }
            fs.writeFileSync(path.join(cacheDir, `${id}.json`), m[1]);
            console.error(`${id}: ${JSON.parse(m[1]).length} languages, ${((Date.now() - t) / 1000).toFixed(0)}s`);
        }
    }
    aggregate();
}
