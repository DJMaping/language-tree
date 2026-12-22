/**
 * Creoles (DJ, 21 Dec 2026: "creoles take mostly the coloniser's vocabulary;
 * show a map of creoles with both parents"). The proposed creoles the
 * history run found (data/sim/creoles/, made by sim/src/bin/creoles.rs), each
 * with its two parents: the lexifier, which gives most words (on Earth 80-95%,
 * as Haitian from French and Tok Pisin from English), and the substrate, the
 * local language that gives the rest and much of the noun phrase's order.
 * Map, the share each parent gave by meaning domain, sounds, grammar,
 * sentences and the word list. Proposals only: nothing is on the chart.
 * Trade pidgins have their own view (Contact > Trade pidgins).
 */

import { esc } from '../views.js';
import { sayButton } from '../speech.js';

let SUMMARY = null;
const DOCS = new Map();
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);
const pct = (p) => `${Math.round(p * 100)}%`;

export async function render(el, ctx) {
    const { state } = ctx;
    if (!SUMMARY) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        SUMMARY = await fetch('data/sim/creoles/summary.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => ({ error: true }));
    }
    // the summary also lists the coastal trade pidgins the creole build made; those
    // belong with the other pidgins, so only the colony creoles are listed here
    const list = (SUMMARY.creoles || []).filter((c) => c.kind === 'colony');
    if (SUMMARY.error || !list.length) { el.innerHTML = '<div class="hint">No creoles yet: run sim/target/release/creoles map, sim/node/extract-parents.mjs, then creoles build and render.</div>'; return; }
    state.id ??= list[0].id;
    if (!list.some((c) => c.id === state.id)) state.id = list[0].id;
    if (!DOCS.has(state.id)) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        DOCS.set(state.id, await fetch(`data/sim/creoles/${state.id}.json`, { cache: 'no-store' }).then((r) => r.json()).catch(() => null));
    }
    const d = DOCS.get(state.id);
    if (!d) { el.innerHTML = '<div class="hint">That creole\u2019s file is missing.</div>'; return; }

    const lx = d.parents.lexifier;
    const sb = d.parents.substrate;
    const g = d.grammar;
    const st = d.stats;
    const q = (state.q || '').toLowerCase();
    const words = d.words.filter((w) => !q || w.gloss.toLowerCase().includes(q) || w.spelling.toLowerCase().includes(q));
    const split = (a, b) => `<span class="cre-split" title="${pct(a / (a + b || 1))} from the lexifier"><span style="width:${Math.round((a / (a + b || 1)) * 100)}%"></span></span>`;
    const domains = Object.entries(st.byDomain).sort((a, b) => (b[1].lexifier + b[1].substrate) - (a[1].lexifier + a[1].substrate));
    const sourceName = (s) => (s === 'lexifier' ? lx.standInName : sb.standInName);

    el.innerHTML = `
      <style>
        .cre-split{width:110px;height:8px;background:var(--fam-1);border-radius:4px;display:inline-block;vertical-align:middle;overflow:hidden}
        .cre-split span{display:block;height:100%;background:var(--fam-0)}
        .cre-key{display:inline-block;width:10px;height:10px;border-radius:2px;vertical-align:middle;margin:0 .25em 0 .6em}
        .cre-gl{font-size:.85em;color:var(--muted)}
        .cre-sent td{padding:.2em .6em .5em 0;vertical-align:top}
        .cre-words td{padding:.1em .6em .1em 0}
        .cre-list td{padding:.1em .6em .1em 0;cursor:pointer}
        .cre-list tr.on td{font-weight:600}
      </style>
      <div class="views-controls">
        <label>Creole <select id="cre-id">${list.map((c) => `<option value="${esc(c.id)}"${c.id === state.id ? ' selected' : ''}>${esc(c.name)} (c.${esc(yr(c.born))}-${esc(yr(c.died))})</option>`).join('')}</select></label>
        <label>Find a word <input id="cre-q" type="search" value="${esc(state.q || '')}" placeholder="meaning or word"></label>
        <span class="hint">PROPOSALS for you to approve: nothing here is on the chart. Where and when come from the colonies on your yearly maps; the words from each parent as the engine has it.</span>
      </div>
      <div class="views-main">
        <h3>Every creole and its two parents</h3>
        <p class="hint"><span class="cre-key" style="background:var(--fam-0)"></span>words from the lexifier (the colonisers' language) <span class="cre-key" style="background:var(--fam-1)"></span>words from the substrate (the local language). On Earth the lexifier gives most of a creole's words and the substrate much of its grammar's shape (Haitian: French words, Fon and Gbe noun phrases).</p>
        <table class="cre-list kv-table"><tr><th>Creole</th><th>Years</th><th>Lexifier</th><th></th><th>Substrate</th></tr>
          ${list.map((c) => `<tr data-id="${esc(c.id)}" class="${c.id === state.id ? 'on' : ''}"><td>${esc(c.name)}</td><td>c.${esc(yr(c.born))}-${esc(yr(c.died))}</td><td>${esc(c.lexifier)} <span class="hint">(as ${esc(c.lexifierStandIn)})</span> ${pct(c.lexifierShare)}</td><td>${split(c.lexifierShare, c.substrateShare)}</td><td>${pct(c.substrateShare)} ${esc(c.substrate)}${c.substrateInvented ? ' <span class="hint">(a people the run invented)</span>' : ''} <span class="hint">(as ${esc(c.substrateStandIn)})</span></td></tr>`).join('')}
        </table>
        <img src="data/sim/creoles/map.png" alt="Map of the proposed creoles: a dot where each is spoken, a line to where its lexifier is at home" style="max-width:100%">
        <p class="hint">Red: a colony creole, its dot where it is spoken (the substrate is spoken there too), its line to the ring where the lexifier is at home. Blue: trade pidgins, in their own view.</p>

        <h3>${esc(d.name)}</h3>
        <p>Spoken near <b>${esc(d.near)}</b>, c.${esc(yr(d.bornProposed))} to c.${esc(yr(d.diedProposed))} (dates are placeholders), over about ${Math.round(d.km2).toLocaleString()} km².</p>
        <table class="kv-table">
          <tr><td>Lexifier</td><td><b>${esc(lx.proposalName)}</b>, the ${esc(lx.people)} people; on the chart as <b>${esc(lx.standInName)}</b> <span class="hint">(${esc(lx.how)})</span></td><td>${pct(st.lexifierShare)} of words</td></tr>
          <tr><td>Substrate</td><td><b>${esc(sb.proposalName)}</b>; on the chart as <b>${esc(sb.standInName)}</b> <span class="hint">(${esc(sb.how)})</span></td><td>${pct(st.substrateShare)} of words</td></tr>
        </table>
        <h4>Who gave which words</h4>
        <table class="kv-table">${domains.map(([k, v]) => `<tr><td>${esc(k)}</td><td>${split(v.lexifier, v.substrate)}</td><td>${v.lexifier} + ${v.substrate}</td></tr>`).join('')}</table>
        <h4>Sounds</h4>
        <p>Consonants: ${d.inventory.consonants.map((c) => `<span title="${c.inLexifier ? 'in the lexifier' : ''}${c.inLexifier && c.inSubstrate ? ' and ' : ''}${c.inSubstrate ? 'in the substrate' : ''}">${esc(c.ipa)}</span>`).join(' ')} (${d.inventory.consonants.length}; the lexifier had ${esc(d.inventory.lexifierSize?.consonants ?? '?')}, the substrate ${esc(d.inventory.substrateSize?.consonants ?? '?')})<br>
           Vowels: ${d.inventory.vowels.map((v) => esc(v.ipa)).join(' ')} · Syllable ${esc(d.inventory.syllable)}${d.inventory.codas.length ? `, final ${d.inventory.codas.map(esc).join(' ')}` : ''}</p>
        <h4>Grammar</h4>
        <table class="kv-table">
          <tr><td>Word order</td><td>${esc(g.wordOrder)}</td></tr>
          <tr><td>Endings</td><td>${esc(g.inflection)}</td></tr>
          <tr><td>Adjective</td><td>${esc(g.adjective)}</td></tr>
          <tr><td>Possessor</td><td>${esc(g.possessor)}</td></tr>
          <tr><td>Definiteness</td><td>${esc(g.definiteness)}</td></tr>
          <tr><td>Plural</td><td>${esc(g.plural)}</td></tr>
          <tr><td>To be</td><td>${esc(g.copula)}</td></tr>
          <tr><td>Questions</td><td>${esc(g.questions)}</td></tr>
          <tr><td>Tone</td><td>${esc(g.tone)}</td></tr>
          <tr><td>Serial verbs</td><td>${esc(g.serialVerbs)}</td></tr>
          <tr><td>Pronouns</td><td>${g.pronouns.map((p) => `<b>${esc(p.form)}</b> ${esc(p.gloss)}`).join(' · ')}</td></tr>
          <tr><td>Tense and aspect</td><td>${g.tma.map((t) => `<b>${esc(t.form)}</b> ${sayButton(t.ipa)} ${esc(t.meaning)} <span class="hint">(from ${esc(t.grownFrom)})</span>`).join('<br>')}</td></tr>
        </table>
        <h4>Sentences</h4>
        <table class="cre-sent">${d.sentences.map((s) => `<tr><td><b>${esc(s.creole)}</b><br><span class="cre-gl">${esc(s.gloss)}</span><br>“${esc(s.english)}” <span class="hint">${esc(s.note || '')}</span></td></tr>`).join('')}</table>
        <h4>Words (${d.words.length}${q ? `, ${words.length} shown` : ''})</h4>
        <table class="cre-words kv-table"><tr><th>Meaning</th><th>Word</th><th></th><th>From</th><th>How it changed</th></tr>
          ${words.map((w) => `<tr><td>${esc(w.gloss)}</td><td><b>${esc(w.spelling)}</b> <span class="ipa">/${esc(w.ipa)}/</span></td><td>${sayButton(w.ipa)}</td><td>${esc(sourceName(w.source))} <span class="ipa">${esc(w.from?.ipa || '')}</span></td><td class="hint">${esc((w.steps || []).join('; ') || 'kept as it was')}</td></tr>`).join('')}
        </table>
      </div>`;
    el.querySelector('#cre-id').addEventListener('change', (e) => { state.id = e.target.value; state.q = ''; render(el, ctx); });
    el.querySelector('#cre-q').addEventListener('change', (e) => { state.q = e.target.value; render(el, ctx); });
    for (const tr of el.querySelectorAll('.cre-list tr[data-id]')) tr.addEventListener('click', () => { state.id = tr.dataset.id; state.q = ''; render(el, ctx); });
}
