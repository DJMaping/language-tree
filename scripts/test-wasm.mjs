/**
 * The committed WebAssembly engine (js/engine.wasm, loaded by js/engine-wasm.js) against the JS engine.
 *
 *   node --max-old-space-size=8000 scripts/test-wasm.mjs              # maths + real languages, in Node (~1 min)
 *   node --max-old-space-size=8000 scripts/test-wasm.mjs --browser    # the maths in headless Edge too (the app's V8)
 *   ... --lang casan,verstian   --quick (100k maths cases, fewer words)
 *
 * 1. Maths: scripts/jsmath-fuzz.mjs's 1M cases per function (Node's own answers), through the wasm with the host's
 *    Math (must give Node's answers in Node) and with the engine's transcriptions (`math: 'node'`, must give Node's
 *    answers anywhere). With --browser, the same in Edge: host maths against Edge's own Math.*, transcriptions
 *    against Node's answers.
 * 2. Real languages as the app derives them (scripts/world.js): every word written in a spread of data/scripts.json's
 *    stages (write.js writeWord, a sign compared by its index in the stage), phrases as SVG (wordSvg), every word
 *    syllabified with the language's phonotactics, and spelled with its romanisation.
 * Exits 1 on any difference.
 */
import fs from 'node:fs';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { loadEngine } from '../js/engine-wasm.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const args = process.argv.slice(2);
const opt = (k, d) => { const i = args.indexOf(k); return i >= 0 ? args[i + 1] : d; };
const QUICK = args.includes('--quick');
const MATH_FNS = ['exp', 'log', 'log2', 'pow', 'sin', 'cos', 'atan2', 'hypot', 'hypot3', 'hypot5', 'acos', 'sqrt', 'round'];
const ARITY = { pow: 2, atan2: 2, hypot: 2, hypot3: 3, hypot5: 5 };
const fuzzDir = path.join(root, 'target/jsmath-fuzz');
let failed = false;
const same = (a, b) => Object.is(a, b) || (a !== a && b !== b);

// ---- 1. maths ---------------------------------------------------------------------------------------------------
if (!fs.existsSync(path.join(fuzzDir, 'exp.bin'))) execFileSync(process.execPath, ['scripts/jsmath-fuzz.mjs'], { cwd: root, stdio: 'inherit' });
const N = QUICK ? 100000 : Infinity;
const host = await loadEngine();
const node = await loadEngine({ math: 'node' });
console.log('maths in Node', process.version, `(V8 ${process.versions.v8})`);
console.log(`${'fn'.padEnd(8)} ${'cases'.padStart(9)} ${'host'.padStart(6)} ${'node'.padStart(6)}`);
for (const [fi, name] of MATH_FNS.entries()) {
    const ar = ARITY[name] || 1;
    const all = new Float64Array(fs.readFileSync(path.join(fuzzDir, `${name}.bin`)).buffer.slice(0));
    const v = all.subarray(0, Math.min(all.length, N * (ar + 1)));
    const counts = [];
    for (const eng of [host, node]) {
        const r = eng.math(fi, ar, v.slice());
        let bad = 0;
        for (let i = ar; i < v.length; i += ar + 1) if (!same(r[i], v[i])) { if (bad < 2) console.log(`  ${name}(${Array.from(v.subarray(i - ar, i))}) node ${v[i]} wasm ${r[i]}`); bad++; }
        counts.push(bad);
    }
    console.log(`${name.padEnd(8)} ${String(v.length / (ar + 1)).padStart(9)} ${String(counts[0]).padStart(6)} ${String(counts[1]).padStart(6)}`);
    if (counts.some((c) => c)) failed = true;
}

if (args.includes('--browser')) {
    const { inBrowser } = await import('./browser-eval.mjs');
    const code = `(async () => {
        const { loadEngine } = await import('/js/engine-wasm.js');
        const host = await loadEngine(), node = await loadEngine({ math: 'node' });
        const FNS = ${JSON.stringify(MATH_FNS)}, ARITY = ${JSON.stringify(ARITY)}, N = ${N === Infinity ? 'Infinity' : N};
        const MATH = { exp: Math.exp, log: Math.log, log2: Math.log2, pow: Math.pow, sin: Math.sin, cos: Math.cos, atan2: Math.atan2, hypot: Math.hypot, hypot3: Math.hypot, hypot5: Math.hypot, acos: Math.acos, sqrt: Math.sqrt, round: Math.round };
        const same = (a, b) => Object.is(a, b) || (a !== a && b !== b);
        const out = [];
        for (const [fi, name] of FNS.entries()) {
            const ar = ARITY[name] || 1, f = MATH[name];
            const all = new Float64Array(await (await fetch('/target/jsmath-fuzz/' + name + '.bin')).arrayBuffer());
            const v = all.subarray(0, Math.min(all.length, N * (ar + 1)));
            const own = v.slice();
            let edgeVsNode = 0;
            for (let i = ar; i < v.length; i += ar + 1) { own[i] = f(...own.subarray(i - ar, i)); if (!same(own[i], v[i])) edgeVsNode++; }
            const rh = host.math(fi, ar, v.slice()), rn = node.math(fi, ar, v.slice());
            let h = 0, n = 0;
            for (let i = ar; i < v.length; i += ar + 1) { if (!same(rh[i], own[i])) h++; if (!same(rn[i], v[i])) n++; }
            out.push([name, v.length / (ar + 1), edgeVsNode, h, n]);
        }
        return out;
    })()`;
    const { result, browser } = await inBrowser(code, { which: opt('--which', undefined) });
    console.log(`\nmaths in ${browser}`);
    console.log(`${'fn'.padEnd(8)} ${'cases'.padStart(9)} ${'browser vs node'.padStart(16)} ${'host vs browser'.padStart(16)} ${'node vs node'.padStart(13)}`);
    for (const [name, n, e, h, nn] of result) {
        console.log(`${name.padEnd(8)} ${String(n).padStart(9)} ${String(e).padStart(16)} ${String(h).padStart(16)} ${String(nn).padStart(13)}`);
        if (h || nn) failed = true;
    }
}

// ---- 2. real languages ------------------------------------------------------------------------------------------
const { stateInWorld, worldOf } = await import('./world.js');
const { writeWord, wordSvg } = await import('../js/engine/script/write.js');
const { syllabify } = await import('../js/engine/phonology/phonotactics.js');
const { hydrate } = await import('../js/engine/script/strokes.js');
const scripts = JSON.parse(fs.readFileSync(path.join(root, 'data/scripts.json'), 'utf8'));
for (const st of scripts.stages) if (st.logographic) hydrate(st);   // as use.js loadScripts readies them for the app
const year = worldOf().doc.config.presentYear;
const langs = opt('--lang', 'casan,standard-dahen,verstian,seljan').split(',');
// a spread of stages: every type, early and late
const byType = new Map();
for (const s of scripts.stages) { if (!byType.has(s.type)) byType.set(s.type, []); byType.get(s.type).push(s); }
const stages = [...byType.values()].flatMap((list) => [list[0], list[Math.floor(list.length / 2)], list[list.length - 1]]).filter((s, i, a) => a.indexOf(s) === i);
const asIndex = (stage, ws) => ws.map((w) => { const o = { sign: w.sign ? stage.signs.indexOf(w.sign) : null, reading: w.reading }; if (w.bare) o.bare = true; if (w.mark) o.mark = w.mark; if (w.capital) o.capital = true; return o; });

console.log(`\nreal languages in ${year}, ${stages.length} stages (${[...byType.keys()].join(', ')})`);
for (const id of langs) {
    const t0 = Date.now();
    const st = stateInWorld(id, year);
    if (!st) { console.log(`  ${id}: no such language`); failed = true; continue; }
    const entries = st.entries.filter((e) => e.form?.length && !e.retired).slice(0, QUICK ? 300 : Infinity);
    const forms = entries.map((e) => e.form);
    let n = 0, bad = 0;
    const report = (what, js, rs) => { n++; const a = JSON.stringify(js), b = JSON.stringify(rs); if (a !== b) { if (bad < 3) console.log(`    ${what}\n      js   ${a.slice(0, 300)}\n      wasm ${b.slice(0, 300)}`); bad++; } };
    // syllabify, spell
    const sy = host.syllabify(forms, st.phonotactics);
    forms.forEach((f, i) => report(`syllabify ${entries[i].id}`, syllabify(f, st.phonotactics), sy[i]));
    const sp = host.spell(st.romanisation, forms);
    forms.forEach((f, i) => report(`spell ${entries[i].id}`, st.romanisation.spell(f), sp[i]));
    // write, svg
    for (const stage of stages) {
        const words = entries.map((e, i) => ({ form: e.form, concept: e.gloss ?? null, capital: !!stage.bicameral && i % 2 === 0, domain: e.domain ?? null }));
        const rs = host.writeWords(stage, words, st.phonotactics);
        const js = words.map((w) => writeWord(stage, w.form, w.concept, st.phonotactics, { capital: w.capital, domain: w.domain }));
        js.forEach((ws, i) => report(`writeWord ${stage.id} ${entries[i].id}`, asIndex(stage, ws), asIndex(stage, rs[i])));
        // phrases of three words, and single words, as SVG
        for (let i = 0; i + 3 <= js.length && i < 600; i += 3) {
            const phrase = js.slice(i, i + 3).filter((w) => w.length);
            if (!phrase.length) continue;
            report(`wordSvg ${stage.id} @${i}`, wordSvg(stage, phrase, 24), host.wordSvg(stage, phrase, 24));
            report(`wordSvg ${stage.id} ${entries[i].id}`, wordSvg(stage, phrase[0], 48, 0.1), host.wordSvg(stage, phrase[0], 48, 0.1));
        }
    }
    console.log(`  ${id.padEnd(16)} ${String(entries.length).padStart(5)} words  ${String(n).padStart(7)} cases  ${String(bad).padStart(4)} differ  (${((Date.now() - t0) / 1000).toFixed(0)} s)`);
    if (bad) failed = true;
}

console.log(failed ? '\nFAIL: the wasm engine differs' : '\nok: the wasm engine agrees');
process.exit(failed ? 1 : 0);
