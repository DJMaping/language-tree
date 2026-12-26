/**
 * Trade pidgins: the simple mixed languages proposed for busy ports before
 * Lastnu (data/sim/pidgins/, made by `target/release/pidgins` with the word
 * engine's pidgin maker, engine/src/contact/pidgin.rs). Each one's port and
 * years, the languages spoken there and how many words each gave, its
 * sounds and grammar, sample sentences with a gloss line, the word list,
 * and the loans it would leave. Proposals only: nothing is on the chart.
 */

import { esc } from '../views.js';
import { sayButton } from '../speech.js';

let INDEX = null;
const DOCS = new Map();
const yr = (y) => (y < 0 ? `${-y} BFA` : `${y} AFA`);

export async function render(el, ctx) {
    const { state } = ctx;
    if (!INDEX) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        INDEX = await fetch('data/sim/pidgins/index.json', { cache: 'no-store' }).then((r) => r.json()).catch(() => ({ error: true }));
    }
    if (INDEX.error || !INDEX.pidgins?.length) { el.innerHTML = '<div class="hint">No trade pidgins yet: run target/release/pidgins ports, sim/node/extract-pidgin-inputs.mjs, then pidgins build and render.</div>'; return; }
    const list = INDEX.pidgins;
    state.id ??= list[0].id;
    if (!list.some((p) => p.id === state.id)) state.id = list[0].id;
    if (!DOCS.has(state.id)) {
        el.innerHTML = '<div class="hint">Loading…</div>';
        DOCS.set(state.id, await fetch(`data/sim/pidgins/${state.id}.json`, { cache: 'no-store' }).then((r) => r.json()).catch(() => null));
    }
    const d = DOCS.get(state.id);
    if (!d) { el.innerHTML = '<div class="hint">That pidgin\u2019s file is missing.</div>'; return; }
    const names = new Map(d.inputs.map((i) => [i.id, i.name]));
    const q = (state.q || '').toLowerCase();
    const words = d.words.filter((w) => !q || w.gloss.toLowerCase().includes(q) || w.form.toLowerCase().includes(q) || w.senses.some((s) => s.toLowerCase().includes(q)));
    const g = d.grammar;
    const stepText = (s) => (s.kind === 'sound' ? `${s.from} > ${s.to}` : s.kind === 'homophony avoided' ? 'taken from another language: the first choice sounded like another word' : s.kind === 'clipped' ? `clipped from ${s.syllables} syllables to ${s.kept} (lost ${s.lost})` : `${s.kind} (${s.v ?? ''})`);
    const bar = (p) => `<span class="pid-bar"><span style="width:${Math.round(p * 100)}%"></span></span>`;
    el.innerHTML = `
      <style>
        .pid-bar{width:110px;height:8px;background:var(--border-soft);border-radius:4px;display:inline-block;vertical-align:middle}
        .pid-bar span{display:block;height:100%;background:var(--accent);border-radius:4px}
        .pid-gl{font-size:.85em;color:var(--muted)}
        .pid-sent td{padding:.2em .6em .5em 0;vertical-align:top}
        .pid-words td{padding:.1em .6em .1em 0}
      </style>
      <div class="views-controls">
        <label>Pidgin <select id="pid-id">${list.map((p) => `<option value="${esc(p.id)}"${p.id === state.id ? ' selected' : ''}>${esc(p.name)} (c.${esc(yr(p.from))}-${esc(yr(p.until))})</option>`).join('')}</select></label>
        <label>Find a word <input id="pid-q" type="search" value="${esc(state.q || '')}" placeholder="gloss or form"></label>
        <span class="hint">PROPOSALS for you to approve: nothing here is on the chart. Ports and years come from the sea contacts on your yearly maps; the words from each language as the engine has it at the port\u2019s middle year.</span>
      </div>
      <div class="views-main">
        <h3>${esc(d.name)}</h3>
        <p>Spoken at the port of <b>${esc(d.port.city)}</b> (${esc(d.port.nation)}), c.${esc(yr(d.from))} to c.${esc(yr(d.until))}: ${d.years} years, a <b>${esc(d.stage === 'jargon' ? 'jargon' : d.stage === 'stable' ? 'stable pidgin' : 'expanded pidgin')}</b>; lexicon ${esc(d.lexiconType)}. It ends when ${esc(d.port.endsBecause)}.</p>
        ${d.laterCreole ? `<p>Its later stage: <b>${esc(d.laterCreole.name)}</b> (c.${esc(yr(d.laterCreole.born))}), the creole proposal on the same coast with the same lexifier, as Tok Pisin and Hawaiian Pidgin became creoles.</p>` : ''}
        ${(d.creolesNearby || []).filter((c) => !c.laterStage).length ? `<p class="hint">Creole proposals on the same coast, not its later stage: ${(d.creolesNearby || []).filter((c) => !c.laterStage).map((c) => `${esc(c.name)} (${esc(c.why)})`).join('; ')}.</p>` : ''}
        <table class="kv-table"><tr><th>Language</th><th></th><th title="Presence at the port: its coastal towns by distance to the port, and a trader's sea contact; not its people at home">Share at the port</th><th>Words given</th><th>Order</th></tr>
          ${d.inputs.map((i) => `<tr><td>${esc(i.name)} <span class="hint">${esc(i.family || '')}${i.host ? ', the host' : ''}</span></td><td>${bar(i.share)}</td><td>${Math.round(i.share * 100)}%</td><td>${i.words}</td><td>${esc(i.order)}</td></tr>`).join('')}
        </table>
        <h4>Sounds</h4>
        <p>Consonants: ${d.inventory.consonants.map(esc).join(' ')} (${d.inventory.consonants.length}; the lexifier had ${d.inventory.lexifierSizes.consonants} consonants and ${d.inventory.lexifierSizes.vowels} vowels)<br>
           Vowels: ${d.inventory.vowels.map(esc).join(' ')} · Syllable ${esc(d.inventory.syllable)}${d.inventory.codas.length ? `, final ${d.inventory.codas.map(esc).join(' ')}` : ''}</p>
        <h4>Grammar</h4>
        <table class="kv-table">
          <tr><td>Word order</td><td>${esc(g.order)} (${esc(g.orderWhy)})</td></tr>
          <tr><td>Endings</td><td>${esc(g.inflection)}</td></tr>
          <tr><td>Negation</td><td>${esc(g.negation)}</td></tr>
          <tr><td>Time</td><td>${esc(g.tense)}</td></tr>
          <tr><td>Plural</td><td>${esc(g.plural)}</td></tr>
          <tr><td>Possession</td><td>${esc(g.possession)}</td></tr>
          <tr><td>To be</td><td>${esc(g.copula)}</td></tr>
          <tr><td>Questions</td><td>${esc(g.questions)}</td></tr>
          <tr><td>Pronouns</td><td>${g.pronouns.map((p) => `<b>${esc(p.form)}</b> ${sayButton(p.ipa)} ${esc(p.gloss)}`).join(' · ')}</td></tr>
          ${g.multifunctional.length ? `<tr><td>One word, many jobs</td><td>${g.multifunctional.map((m) => `<b>${esc(m.word)}</b> = ${esc(m.senses.join(', '))}`).join(' · ')}</td></tr>` : ''}
          ${g.reduplication ? `<tr><td>Doubling</td><td>${g.reduplication.examples.map((e) => `<b>${esc(e.form)}</b> ${sayButton(e.ipa)} “${esc(e.meaning)}”`).join(' · ')}</td></tr>` : '<tr><td>Doubling</td><td>none (true pidgins almost never double words)</td></tr>'}
        </table>
        <h4>Sentences</h4>
        <table class="pid-sent">${d.sentences.map((s) => `<tr><td>${sayButton(s.ipa)}</td><td><b>${esc(s.form)}</b><br><span class="pid-gl">${esc(s.gloss)}</span><br>“${esc(s.english)}”</td></tr>`).join('')}</table>
        <h4>What it would leave</h4>
        <p class="hint">Trade words its users could take home when it died (as Chinook Jargon left skookum and potlatch in the English of the Pacific Northwest). Proposals; none is added to any language.</p>
        <table class="kv-table">${d.leaves.filter((l) => l.loans.length).map((l) => `<tr><td>${esc(names.get(l.lang) || l.lang)}</td><td>${l.loans.map((w) => `<b>${esc(w.form)}</b> ${esc(w.gloss)} <span class="hint">(from ${esc(names.get(w.origin) || w.origin)})</span>`).join(' · ')}</td></tr>`).join('')}</table>
        <h4>Words (${d.words.length}${q ? `, ${words.length} shown` : ''})</h4>
        <table class="pid-words kv-table"><tr><th>Meaning</th><th>Word</th><th></th><th>From</th><th>How it changed</th></tr>
          ${words.map((w) => `<tr><td>${esc(w.senses.join(', '))}</td><td><b>${esc(w.form)}</b> <span class="ipa">/${esc(w.ipa)}/</span></td><td>${sayButton(w.ipa)}</td><td>${esc(names.get(w.from) || w.from)} <span class="ipa">${esc(w.source.ipa)}</span></td><td class="hint">${esc(w.steps.map(stepText).join('; ') || 'kept as it was')}${w.homophoneOf ? `; sounds like the word for ${esc(w.homophoneOf)}` : ''}</td></tr>`).join('')}
        </table>
        <h4>Where</h4>
        <img src="data/sim/pidgins/map.png" alt="Map of the proposed trade-pidgin ports and the homes of their languages" style="max-width:100%">
      </div>`;
    el.querySelector('#pid-id').addEventListener('change', (e) => { state.id = e.target.value; state.q = ''; render(el, ctx); });
    el.querySelector('#pid-q').addEventListener('change', (e) => { state.q = e.target.value; render(el, ctx); });
}
