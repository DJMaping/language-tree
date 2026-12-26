/**
 * Spoken samples: one sentence in every living language, said by the built-in
 * formant synthesizer (js/engine/speech/synth.js, pure JS, run here in Node)
 * in the low voice, exactly as the app's ▶ says it (withStress marks each
 * word's beat first).
 *
 *   node --max-old-space-size=12000 scripts/build-voices.mjs ["English sentence"] [--only id,id]
 *
 * Writes data/sim/voices/<id>.wav, index.json (checks) and index.html
 * (languages grouped by family, each with the sentence in its spelling and IPA
 * and a play button). Nothing here changes any word.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { stateInWorld } from './world.js';
import { translate } from '../js/engine/text/translate.js';
import { speak, wav, RATE } from '../js/engine/speech/synth.js';
import { withStress } from '../js/engine/speech/stress.js';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const OUT = path.join(root, 'data/sim/voices');
fs.mkdirSync(OUT, { recursive: true });
const args = process.argv.slice(2);
const oi = args.indexOf('--only');
const only = oi >= 0 ? args[oi + 1].split(',') : null;
const SENTENCES = { short: 'Where is the river?', long: 'The old man gave the child a fish by the river.' };
const VOICES = { low: { pitch: 120, scale: 1 }, high: { pitch: 210, scale: 1.17 } };   // js/speech.js VOICES
const doc = JSON.parse(fs.readFileSync(path.join(root, 'data/languages.json'), 'utf8'));
const by = new Map(doc.languages.map((l) => [l.id, l]));
const parents = new Set(doc.languages.map((l) => l.parentId));
const rootOf = (l) => { let c = l; while (c.parentId && by.has(c.parentId)) c = by.get(c.parentId); return c; };
const living0 = doc.languages.filter((l) => !parents.has(l.id) && l.died == null && !l.diverged);
const living = doc.languages.filter((l) => !parents.has(l.id) && l.died == null && !l.diverged && (!only || only.includes(l.id)));
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' })[c]);

let rows = [];
const CACHE = path.join(OUT, 'rows');
fs.mkdirSync(CACHE, { recursive: true });
const merge = args.includes('--merge');   // fold the rows cached by earlier pieces into the index (a run in pieces: --only a,b,c --merge)
for (const l of living) {
    const fam = rootOf(l);
    const row = { id: l.id, name: l.name, family: fam.name, familyId: fam.id };
    try {
        const st = stateInWorld(l.id, 1765);
        if (!st) throw new Error('could not be derived');
        row.say = {};
        for (const [kind, english] of Object.entries(SENTENCES)) {
            const t = translate(st, english);
            const s = t.sentences[0];
            if (!s || !s.ipa) throw new Error(`no translation of ${kind}`);
            const ipa = s.ipa.replace(/\s*\|\s*/g, ' ');
            const text = withStress(st, ipa) + (s.spelling.endsWith('?') ? '?' : '.');
            row.say[kind] = { english, spelling: s.spelling, ipa, missing: t.missing };
            for (const [vn, vp] of Object.entries(VOICES)) {
                const samples = speak(text, vp);
                let peak = 0, sq = 0, sum = 0;
                for (let i = 0; i < samples.length; i++) { const v = samples[i]; peak = Math.max(peak, Math.abs(v)); sq += v * v; sum = (sum + v * ((i % 97) + 1)) % 1e9; }
                row.say[kind][vn] = { file: `${l.id}-${kind}-${vn}.wav`, seconds: +(samples.length / RATE).toFixed(2), peak: +peak.toFixed(3), rms: +Math.sqrt(sq / samples.length).toFixed(4), sum: +sum.toFixed(3) };
                fs.writeFileSync(path.join(OUT, `${l.id}-${kind}-${vn}.wav`), wav(samples));
            }
        }
        console.log(`${l.id}: ${row.say.short.low.seconds}s/${row.say.long.low.seconds}s  ${row.say.long.spelling}`);
    } catch (e) { row.error = e.message; console.error(`${l.id}: ${e.message}`); }
    rows.push(row);
    fs.writeFileSync(path.join(CACHE, `${l.id}.json`), JSON.stringify(row));
}
if (merge || !only) {
    rows = living0.map((l) => { try { return JSON.parse(fs.readFileSync(path.join(CACHE, `${l.id}.json`), 'utf8')); } catch { return { id: l.id, name: l.name, family: '', familyId: '', error: 'not made yet' }; } });
    fs.writeFileSync(path.join(OUT, 'index.json'), JSON.stringify({ sentences: SENTENCES, voices: VOICES, rows }, null, 1));
    const groups = new Map();
    for (const r of rows.filter((r) => !r.error)) { if (!groups.has(r.familyId)) groups.set(r.familyId, { name: r.family, rows: [] }); groups.get(r.familyId).rows.push(r); }
    const fams = [...groups.values()].sort((a, b) => a.name.localeCompare(b.name));
    const bad = rows.filter((r) => r.error);
    fs.writeFileSync(path.join(OUT, 'index.html'), `<!doctype html><meta charset="utf-8"><title>One sentence in every living language</title>
<style>body{font:15px Segoe UI,Arial,sans-serif;margin:24px;background:#fafafa;color:#111;max-width:1000px}h1{margin:0 0 6px}h2{margin:28px 0 8px;border-bottom:1px solid #ccc}
.r{display:grid;grid-template-columns:140px 1fr;gap:4px 12px;align-items:center;background:#fff;border:1px solid #ddd;padding:8px;margin:6px 0}
button{font-size:18px;cursor:pointer;width:42px;height:42px}.n{font-weight:700}.i{color:#444;font-family:Charis SIL,Doulos SIL,Segoe UI,sans-serif}small{color:#666}.s{display:flex;gap:6px;align-items:center;margin:3px 0}.s button{width:34px;height:34px;font-size:14px}</style>
<h1>One sentence in every living language</h1>
<p>"${esc(SENTENCES.short)}" and "${esc(SENTENCES.long)}" in ${rows.length - bad.length} languages as they are in 1765 AFA, said by the built-in formant synthesizer in a low (▶) and a high (▲) voice, the app's two voices. A 1980s-style speaking machine: it says every sound the engine makes, not like a person. <button id="stop" style="width:auto;height:auto;font-size:13px;padding:2px 8px">stop</button></p>
${fams.map((f) => `<h2>${esc(f.name)} family <small>(${f.rows.length})</small></h2>${f.rows.map((r) => `<div class="r"><div><span class="n">${esc(r.name)}</span></div><div>${['short', 'long'].map((k) => `<div class="s">${['low', 'high'].map((v) => `<button onclick="play('${r.say[k][v].file}')" title="${v} voice, ${r.say[k][v].seconds}s">${v === 'low' ? '▶' : '▲'}</button>`).join('')}<div>${esc(r.say[k].spelling)}<br><span class="i">/${esc(r.say[k].ipa)}/</span></div></div>`).join('')}</div></div>`).join('')}`).join('')}
${bad.length ? `<h3>Not made</h3><ul>${bad.map((r) => `<li>${esc(r.name)}: ${esc(r.error)}</li>`).join('')}</ul>` : ''}
<script>let a;function play(f){if(a)a.pause();a=new Audio(f);a.play()}document.getElementById('stop').onclick=()=>a&&a.pause()</script>`);
}
