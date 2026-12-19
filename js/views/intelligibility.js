/**
 * Understanding: how well a speaker of one living language could follow
 * another, from data/sim/intelligibility/matrix.json (made by the Rust
 * `intelligibility` binary in sim/, method in sim/INTELLIGIBILITY.md).
 * Each direction is its own number: the listener's inventory and the
 * speaker's reductions matter.
 */

import { esc } from '../views.js';

let DATA = null;

const words = (p) => (p >= 80 ? 'follows almost everything' : p >= 50 ? 'follows the gist, with effort' : p >= 20 ? 'catches words here and there' : p >= 5 ? 'a few shared words' : 'cannot follow');

export async function render(el, ctx) {
    const { state } = ctx;
    if (!DATA) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        DATA = await fetch('data/sim/intelligibility/matrix.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => ({ error: true }));
    }
    if (DATA.error) { el.innerHTML = '<div class="hint">Run the intelligibility binary (cd sim; cargo run --release --bin intelligibility) to make data/sim/intelligibility/.</div>'; return; }
    const { n, ids, names, dir, shared, families } = DATA;
    const famName = new Map(DATA.familyNames);
    state.a ??= ids.indexOf('qai-qi') >= 0 ? ids.indexOf('qai-qi') : 0;
    state.b ??= Math.min(n - 1, state.a + 1);
    const opts = (sel) => ids.map((id, i) => `<option value="${i}"${i === sel ? ' selected' : ''}>${esc(names[i])} (${esc(famName.get(families[i]) || families[i])})</option>`).join('');
    const bar = (p) => `<div class="intel-bar"><span style="width:${p}%"></span></div>`;
    const a = state.a, b = state.b;
    const ab = dir[a * n + b], ba = dir[b * n + a];
    const list = (i, hearing) => {
        const rows = [];
        for (let j = 0; j < n; j++) if (j !== i) rows.push([j, hearing ? dir[i * n + j] : dir[j * n + i]]);
        rows.sort((x, y) => y[1] - x[1]);
        return rows.slice(0, 12).filter((r) => r[1] >= 1).map(([j, p]) => `<tr><td>${esc(names[j])}</td><td>${bar(p)}</td><td>${p}%</td></tr>`).join('') || '<tr><td class="hint">nobody</td></tr>';
    };
    el.innerHTML = `
      <style>.intel-bar{width:120px;height:8px;background:#e8e2d2;border-radius:4px;display:inline-block}.intel-bar span{display:block;height:100%;background:#a82d64;border-radius:4px}</style>
      <div class="views-controls">
        <label>Listener <select id="in-a">${opts(a)}</select></label>
        <label>Speaker <select id="in-b">${opts(b)}</select></label>
        <button id="in-swap" class="linklike">swap</button>
        <span class="hint">Predicted from the 207 basic words: how many share a source, and how alike the shared ones sound. 50% = follows the gist with effort; 80%+ = dialects of one language; under 5% = strangers.</span>
      </div>
      <div class="views-main">
        <h3>${esc(names[a])} hearing ${esc(names[b])}: ${ab}%</h3>${bar(ab)} <span class="hint">${words(ab)}</span>
        <h3>${esc(names[b])} hearing ${esc(names[a])}: ${ba}%</h3>${bar(ba)} <span class="hint">${words(ba)}</span>
        <div class="hint">They share a source for ${shared[a * n + b]}% of the basic meanings (counted from ${esc(names[a])}'s side).</div>
        <div class="views-split">
          <div><h4>${esc(names[a])} follows best</h4><table class="kv-table">${list(a, true)}</table></div>
          <div><h4>Who follows ${esc(names[a])} best</h4><table class="kv-table">${list(a, false)}</table></div>
        </div>
      </div>`;
    el.querySelector('#in-a').addEventListener('change', (e) => { state.a = +e.target.value; render(el, ctx); });
    el.querySelector('#in-b').addEventListener('change', (e) => { state.b = +e.target.value; render(el, ctx); });
    el.querySelector('#in-swap').addEventListener('click', () => { [state.a, state.b] = [state.b, state.a]; render(el, ctx); });
}
