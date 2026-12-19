/**
 * Sign languages (DJ, 19 Dec 2026: "one standard sign language in Lastnu, but
 * some minor ones in like Estijan and a few more nations").
 *
 * Lastnu Sign Language, the standard, and the national sign languages of
 * Emara, Estijan, Dahe, Areoix Lie and Pelugrotoa, and the village sign
 * language of Tvecoca, from data/sim/signs (npm run signs; the generator is
 * js/engine/sign). Each language: its signs as hand diagrams with the
 * parameters in notation and plain words, how iconic each still is and how
 * old, its manual alphabet from its national script, its grammar in outline
 * and its history. Beside them the same forty meanings across all languages,
 * and the school lineages that join them, every date a proposal for DJ.
 *
 * Sign languages are not signed versions of the spoken languages: nothing
 * here derives a sign from a spoken word, and the lineage follows the
 * schools, not the families of the spoken languages.
 */

import { esc, keyColor } from '../views.js';
import { signSvg, handSvg } from '../engine/sign/draw.js';
import { HANDSHAPES } from '../engine/sign/params.js';

const BASE = 'data/sim/signs/';
const cache = {};
async function load(name) {
    if (cache[name]) return cache[name];
    const res = await fetch(`${BASE}${name}.json`, { cache: 'no-store' });
    if (!res.ok) throw new Error(`${BASE}${name}.json is missing: run npm run signs.`);
    return (cache[name] = await res.json());
}

const KIND = { standard: 'the standard, used between nations', national: 'a national sign language', village: 'a village sign language' };
const MODES = [['languages', 'Languages'], ['compare', 'Forty meanings'], ['lineage', 'School lineage'], ['how', 'How sign languages work']];
const pct = (x) => `${Math.round(x * 100)}%`;
const SCRIPT_NAME = { alphabet: 'alphabet', abjad: 'abjad (consonants only)', abugida: 'abugida', hieroglyphic: 'hieroglyphic', logographic: 'logographic (word-signs)' };

let styled = false;
function style() {
    if (styled) return; styled = true;
    const css = document.createElement('style');
    css.textContent = `
      .sg-tabs{display:flex;gap:6px;flex-wrap:wrap;margin-bottom:10px}
      .sg-tabs button.on{border-color:var(--accent);background:var(--accent-soft)}
      .sg-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(250px,1fr));gap:10px}
      .sg-card{border:1px solid var(--border);border-radius:8px;padding:8px;background:var(--surface);font-size:.78rem;display:flex;flex-direction:column;gap:3px}
      .sg-card h4{margin:0;font-size:.9rem;display:flex;justify-content:space-between;gap:6px}
      .sg-card .sign-svg{width:100%;height:auto;color:var(--text)}
      .sg-card code,.sg-note code{font-size:.72rem;color:var(--muted);word-break:break-word}
      .sg-bar{height:5px;border-radius:3px;background:var(--bg-sunken);overflow:hidden}.sg-bar i{display:block;height:100%;background:var(--accent)}
      .sg-table{border-collapse:collapse;width:100%;font-size:.74rem}
      .sg-table td,.sg-table th{border-bottom:1px solid var(--border-soft);padding:3px 5px;vertical-align:middle;text-align:left}
      .sg-cell{display:flex;align-items:center;gap:4px;border-left:4px solid var(--border);padding-left:3px}
      .sg-cell svg{width:34px;height:42px;flex:none;color:var(--text)}
      .sg-sec{margin:14px 0 6px;font-size:.95rem}
      .sg-note{color:var(--muted);font-size:.78rem;max-width:80ch;line-height:1.45}
      .sg-prop{color:var(--accent);font-size:.7rem;border:1px solid var(--accent);border-radius:3px;padding:0 4px;margin-left:4px}
      .sg-fs{display:grid;grid-template-columns:repeat(auto-fill,minmax(74px,1fr));gap:6px}
      .sg-fs div{border:1px solid var(--border-soft);border-radius:6px;text-align:center;font-size:.7rem;padding:2px}
      .sg-fs svg{width:100%;height:58px;color:var(--text)}
      .sg-fs .glyph{height:26px}
    `;
    document.head.appendChild(css);
}

export async function render(el, ctx) {
    style();
    const state = ctx.state;
    state.mode ??= 'languages';
    el.innerHTML = '<div class="hint">Loading the sign languages\u2026</div>';
    let index;
    try { index = await load('index'); } catch (e) { el.innerHTML = `<div class="hint">${esc(e.message)}</div>`; return; }
    state.lang ??= index.languages[0].id;
    const tabs = `<div class="sg-tabs">${MODES.map(([k, t]) => `<button class="btn${state.mode === k ? ' on' : ''}" data-mode="${k}">${t}</button>`).join('')}</div>`;
    const body = document.createElement('div');
    el.innerHTML = tabs;
    el.appendChild(body);
    el.querySelectorAll('[data-mode]').forEach((b) => b.addEventListener('click', () => { state.mode = b.dataset.mode; render(el, ctx); }));
    if (state.mode === 'languages') await languagesPage(body, index, state, () => render(el, ctx));
    else if (state.mode === 'compare') await comparePage(body, index, state, () => render(el, ctx));
    else if (state.mode === 'lineage') await lineagePage(body, index);
    else howPage(body, index);
}

// ── one language ──────────────────────────────────────────────────────────

async function languagesPage(el, index, state, again) {
    const L = await load(state.lang);
    state.q ??= '';
    const q = state.q.trim().toLowerCase();
    const picks = index.languages.map((l) => `<option value="${l.id}"${l.id === state.lang ? ' selected' : ''}>${esc(l.name)}</option>`).join('');
    const signs = Object.values(L.lexicon).filter((s) => !q || s.gloss.toLowerCase().includes(q) || s.ham.toLowerCase().includes(q) || s.description.toLowerCase().includes(q));
    const st = L.stats;
    el.innerHTML = `<div class="views-controls">
        <label>Language <select id="sg-lang">${picks}</select></label>
        <label>Find a meaning <input id="sg-q" value="${esc(state.q)}" placeholder="water, chin, B hand"></label>
        <span class="hint">${esc(KIND[L.kind])}${L.country ? ` \u00b7 ${esc(L.country)}${L.capital ? `, ${esc(L.capital)}` : ''}` : ''}</span></div>
      ${headerHtml(L)}
      <h3 class="sg-sec">Signs <span class="hint">${signs.length} of ${st.signs}; iconicity is how much of the sign\u2019s coined image it keeps</span></h3>
      <div class="sg-grid">${signs.map((s) => signCard(s, L)).join('') || '<div class="hint">No sign matches.</div>'}</div>
      ${fingerHtml(L)}
      ${grammarHtml(L)}`;
    el.querySelector('#sg-lang').addEventListener('change', (e) => { state.lang = e.target.value; again(); });
    el.querySelector('#sg-q').addEventListener('input', (e) => { state.q = e.target.value; clearTimeout(state._t); state._t = setTimeout(async () => { const pos = e.target.selectionStart; await languagesPage(el, index, state, again); const n = el.querySelector('#sg-q'); n?.focus(); n?.setSelectionRange(pos, pos); }, 200); });
}

function headerHtml(L) {
    const st = L.stats;
    const lines = [];
    if (L.kind === 'village') {
        lines.push(`<b>${esc(L.name)}</b>, the sign language of ${esc(L.country)}: about ${esc(L.deafSignersEstimate?.toLocaleString())} Deaf villagers in a population of ${esc(Math.round(L.pop1765 * 1e6).toLocaleString())}, and nearly every hearing villager signs too (${esc(L.allSignersEstimate?.toLocaleString())}). Hereditary deafness, as at Martha\u2019s Vineyard, Al-Sayyid and Bengkala. <span class="sg-prop">proposed: DJ to approve</span>`);
        lines.push(`No school lineage: it began about ${L.origin.year} with a founding family, ${esc(L.village.gen)} ago, and is unrelated to every other language here. Its handshapes are not yet contrastive: each sign keeps free variants within a small set of ${esc(L.village.inventory.join(' '))}.`);
    } else {
        lines.push(`<b>${esc(L.name)}</b>, ${esc(KIND[L.kind])}${L.country ? ` (${esc(L.country)}; capital ${esc(L.capital || '')})` : ''}. About ${esc((L.deafSignersEstimate ?? 0).toLocaleString())} Deaf signers at 1765, estimated from the population <span class="sg-prop">proposed</span>${L.states ? `; the standard of ${L.states.map(esc).join(', ')}` : ''}.`);
        lines.push(`Spoken language of its nation: ${esc(L.spokenLanguage)}, written in ${esc(SCRIPT_NAME[L.fingerspelling?.type] ?? '?')}. The sign language is <i>not</i> derived from it: only ${st.mouthed} signs carry a mouthed word and ${st.initialised} take a handshape from a first letter.`);
    }
    if (L.origin?.note) lines.push(`Origin (${L.origin.year}, proposed): ${esc(L.origin.note)}.`);
    const events = [...(L.schools || []).map((s) => `${s.year} ${esc(s.place)}: ${esc(s.note)}`), ...(L.events || []).map((e) => `${e.year}: ${esc(e.text)}`)];
    return `<div class="sg-note">${lines.map((x) => `<p>${x}</p>`).join('')}
      ${events.length ? `<p><b>History</b> <span class="sg-prop">dates proposed</span></p><ul>${events.map((e) => `<li>${e}</li>`).join('')}</ul>` : ''}
      <p>Of ${st.signs} signs: mean iconicity ${st.iconicity}, ${pct(st.unmarkedHandshapes)} in the unmarked handshapes, ${pct(st.twoHanded)} two-handed, ${pct(st.faceOrNeutral)} at the face or in neutral space, ${st.compounds} compounds, ${st.borrowed} borrowed from Lastnu Sign, mean age ${st.meanAge} years.</p></div>`;
}

function signCard(s, L) {
    const col = keyColor(s.cog);
    const hist = s.history.length ? `<details><summary>${s.history.length} change${s.history.length > 1 ? 's' : ''} since it was coined</summary><ul>${s.history.map((h) => `<li>${h.year}: ${esc(h.detail)}</li>`).join('')}</ul>${s.idealHam !== s.ham ? `<code>was ${esc(s.idealHam)}</code>` : ''}</details>` : '';
    const v = s.variants?.length ? `<div>free variants: ${s.variants.map((x) => esc(x.hs)).join(', ')}</div>` : '';
    return `<div class="sg-card" style="border-top:3px solid ${col}">
      <h4><span>${esc(s.gloss)}</span><span class="hint">${esc(s.stokoe)}</span></h4>
      ${signSvg(s.form)}
      <div>${esc(s.description)}</div>
      <code>${esc(s.ham)}</code>
      <div class="sg-bar" title="iconicity ${s.iconicity}"><i style="width:${Math.round(s.iconicity * 100)}%"></i></div>
      <div class="hint">${esc(s.motive.kind)}: ${esc(s.motive.image)}. Iconic ${s.iconicity}, ${s.age} years old${s.origin === 'borrowed' ? `, borrowed from ${esc(s.from)}` : s.initialised ? ', initialised from a fingerspelled letter' : s.from && s.from !== L.id ? `, from ${esc(s.from)}` : ''}.${s.spoken && s.form.nm.mouthing ? ` Mouthing /${esc(s.form.nm.mouthing)}/ (spoken /${esc(s.spoken)}/).` : ''}</div>
      ${v}${hist}</div>`;
}

function fingerHtml(L) {
    const fs = L.fingerspelling;
    if (!fs) return `<h3 class="sg-sec">Fingerspelling</h3><div class="sg-note">A village sign language has no manual alphabet: few of its signers read, and the school that brings one has not come. (Kata Kolok likewise has no fingerspelling in daily use.)</div>`;
    const cell = (l) => `<div title="${esc(l.key)}">${l.glyph ? `<svg class="glyph" viewBox="0 0 100 100"><path d="${l.glyph}" fill="currentColor"/></svg>` : `<div style="font-size:1rem;height:26px">${esc(l.key)}</div>`}${signSvg(l.form, { width: 74 })}<div>${esc(l.key)}</div></div>`;
    return `<h3 class="sg-sec">Fingerspelling <span class="hint">${esc(SCRIPT_NAME[fs.type])}, ${fs.handed === 'two' ? 'two-handed' : 'one-handed'}, ${fs.letters.length} manual letters</span></h3>
      <div class="sg-note">${fs.notes.map((n) => `<p>${esc(n)}</p>`).join('')}<p>Taken from the script this nation writes (Scripts window), one shape for each sign of it, the commonest letters given the easiest handshapes. ${fs.handed === 'two' ? 'The signing hand points or taps the other hand; vowels are the fingertips.' : 'One hand spells; later letters reuse a handshape turned another way.'}${fs.tracing ? ' Characters are also traced in the air or on the palm.' : ''}</p>${fs.vowelMods ? `<p>Vowel after a consonant: palm turned ${fs.vowelMods.map((m) => `${esc(m.key)} = ${m.palm}`).join(', ')}.</p>` : ''}</div>
      <div class="sg-fs">${fs.letters.map(cell).join('')}</div>`;
}

function grammarHtml(L) {
    const g = L.grammar;
    return `<h3 class="sg-sec">Grammar in outline</h3>
      <div class="sg-note"><p>Basic order ${esc(g.order)}, topic first (${esc(g.topic)}). Space: ${esc(g.space)}. Verb agreement: ${esc(g.agreement)}${g.agreement === 'full' ? ' (the verb moves between the places set for its subject and object)' : g.agreement === 'none' ? ' (verbs stay put; a pointing sign says who)' : ' (some verbs move, most do not)'}. Time: ${esc(g.timeline)}. Plural: ${esc(g.plural)}. Negation: ${esc(g.negation)}. Content questions: the question sign ${esc(g.whPosition)}, with ${esc(g.nonmanual.wh)}. Numbers: ${esc(g.numbers)}. ${g.roleShift ? 'The signer takes on the role of a character to tell what was said or done (role shift).' : ''}</p>
      <p>Classifier handshapes: ${L.classifiers.map((c) => `${esc(c.class)} <b>${esc(c.hs)}</b>`).join(', ')}.</p>
      ${L.examples.map((e) => `<p>${esc(e.en)} \u2192 <b>${esc(e.gloss)}</b><br><span class="hint">${esc(e.nm)}</span></p>`).join('')}</div>`;
}

// ── forty meanings ────────────────────────────────────────────────────────

async function comparePage(el, index, state, again) {
    const C = await load('comparison');
    const langs = await Promise.all(C.ids.map((id) => load(id)));
    const names = Object.fromEntries(index.languages.map((l) => [l.id, l.name.replace(' Sign Language', '').replace(' Sign', '')]));
    state.show ??= 'hands';
    const head = `<tr><th>Meaning</th>${C.ids.map((id) => `<th>${esc(names[id])}</th>`).join('')}</tr>`;
    const rows = C.rows.map((r) => `<tr><th>${esc(r.gloss)}</th>${C.ids.map((id, i) => {
        const s = langs[i].lexicon[r.concept];
        return `<td title="${esc(s.description)}"><div class="sg-cell" style="border-left-color:${keyColor(s.cog)}">${state.show === 'hands' ? `<svg viewBox="-4 4 68 70" aria-hidden="true">${handSvg(s.form.hs, s.form)}</svg>` : ''}<span>${esc(s.stokoe)}${state.show === 'spoken' ? `<br>/${esc(s.spoken ?? '')}/` : ''}</span></div></td>`;
    }).join('')}</tr>`).join('');
    const matrix = (m, t) => `<table class="sg-table"><tr><th>${t}</th>${C.ids.map((id) => `<th>${esc(names[id])}</th>`).join('')}</tr>${C.ids.map((a) => `<tr><th>${esc(names[a])}</th>${C.ids.map((b) => `<td style="background:rgba(77,142,247,${(m[a][b] * 0.55).toFixed(2)})">${a === b ? '' : pct(m[a][b])}</td>`).join('')}</tr>`).join('')}</table>`;
    el.innerHTML = `<div class="views-controls"><label>Cells show <select id="sg-show"><option value="hands"${state.show === 'hands' ? ' selected' : ''}>handshape and notation</option><option value="notation"${state.show === 'notation' ? ' selected' : ''}>notation only</option><option value="spoken"${state.show === 'spoken' ? ' selected' : ''}>notation and the spoken word</option></select></label>
      <span class="hint">A coloured edge marks a coinage: cells with the same colour are the same sign by descent. Hover for the description.</span></div>
      <div class="sg-note"><p>The same forty meanings in every sign language. Where two languages share a colour the sign descends from one coinage (a school lineage, or Lastnu Sign taking it into its standard); where the notation matches but the colours differ the likeness is chance, in a meaning with one obvious image (pointing to the eye). The village language shares no coinage with any other.</p></div>
      <table class="sg-table"><thead>${head}</thead><tbody>${rows}</tbody></table>
      <h3 class="sg-sec">Shared signs <span class="hint">same coinage by descent</span></h3>${matrix(C.cognate, 'cognate')}
      <h3 class="sg-sec">Alike in form <span class="hint">at most one parameter differs, by descent or chance</span></h3>${matrix(C.similar, 'alike')}
      <h3 class="sg-sec">Iconicity by age <span class="hint">older signs have worn further from their images (Frishberg 1975)</span></h3>
      ${C.byAge.map((b) => `<div style="display:flex;gap:8px;align-items:center;font-size:.78rem"><span style="width:110px">${b.from}\u2013${b.to ?? 'older'} years (${b.n})</span><div class="sg-bar" style="flex:1;max-width:300px"><i style="width:${Math.round((b.iconicity || 0) * 100)}%"></i></div><span>${b.iconicity ?? '-'}</span></div>`).join('')}`;
    el.querySelector('#sg-show').addEventListener('change', (e) => { state.show = e.target.value; again(); });
}

// ── lineage ───────────────────────────────────────────────────────────────

async function lineagePage(el, index) {
    const T = await load('lineage');
    const rows = ['old-shabiran-sign', 'emaran-sl', 'estijan-sl', 'arten-sl', 'dahen-sl', 'pelugrotoan-sl', 'lastnu-sl', 'lurvani-sign'];
    const y0 = 1350, y1 = 1790, W = 900, H = 42 * rows.length + 40;
    const X = (y) => 150 + ((y - y0) / (y1 - y0)) * (W - 160), Y = (id) => 28 + rows.indexOf(id) * 42;
    const node = Object.fromEntries(T.nodes.map((n) => [n.id, n]));
    const L = await Promise.all(index.languages.map((l) => load(l.id)));
    const schools = Object.fromEntries(L.map((l) => [l.id, l.schools || []]));
    let svg = `<svg viewBox="0 0 ${W} ${H}" width="100%" role="img" aria-label="School lineages of the sign languages" style="color:var(--text)"><defs><marker id="lg" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="6" markerHeight="6" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="var(--muted)"/></marker></defs>`;
    for (let y = 1400; y <= 1750; y += 50) svg += `<line x1="${X(y)}" x2="${X(y)}" y1="14" y2="${H - 10}" stroke="var(--border-soft)"/><text x="${X(y)}" y="10" font-size="9" text-anchor="middle" fill="var(--muted)">${y}</text>`;
    rows.forEach((id, i) => {
        const n = node[id]; if (!n) return;
        const col = n.kind === 'village' ? 'var(--fam-3)' : n.kind === 'standard' ? 'var(--fam-0)' : n.kind === 'ancestor' ? 'var(--faint)' : 'var(--fam-' + ((i + 1) % 8) + ')';
        svg += `<text x="6" y="${Y(id) + 4}" font-size="11" fill="currentColor">${esc(n.name.replace(' (before the school)', ''))}</text>`;
        svg += `<line x1="${X(n.year)}" x2="${X(id === 'old-shabiran-sign' ? 1567 : y1 - 14)}" y1="${Y(id)}" y2="${Y(id)}" stroke="${col}" stroke-width="5" stroke-linecap="round" ${n.kind === 'ancestor' ? 'stroke-dasharray="2 6"' : ''}><title>${esc(n.name)}: ${n.year} (proposed). ${esc(n.note)}</title></line>`;
        for (const s of schools[id] || []) svg += `<rect x="${X(s.year) - 4}" y="${Y(id) - 9}" width="8" height="8" fill="var(--bg)" stroke="${col}" stroke-width="1.6"><title>${s.year}, ${esc(s.place)} (proposed): ${esc(s.note)}</title></rect>`;
    });
    for (const e of T.edges) {
        if (!rows.includes(e.from) || !rows.includes(e.to)) continue;
        const x = X(e.year), a = Y(e.from), b = Y(e.to);
        svg += `<path d="M${x},${a} C${x + 18},${a} ${x - 18},${b} ${x},${b}" fill="none" stroke="var(--muted)" stroke-width="${e.type === 'borrowing' ? 0.9 : 1.6}" ${e.type === 'borrowing' ? 'stroke-dasharray="3 3"' : ''} marker-end="url(#lg)"><title>${esc(e.type)} ${e.year} (proposed), weight ${Math.round(e.weight * 100)}%: ${esc(node[e.from]?.name ?? e.from)} to ${esc(node[e.to]?.name ?? e.to)}</title></path>`;
    }
    svg += '</svg>';
    const listed = T.edges.filter((e) => e.type !== 'borrowing').map((e) => `<li>${e.year}: ${esc(node[e.from]?.name ?? e.from)} \u2192 ${esc(node[e.to]?.name ?? e.to)} (${e.type}, ${Math.round(e.weight * 100)}%)</li>`).join('');
    el.innerHTML = `<div class="sg-note"><p>The school lineage of the sign languages. A thick bar is a language from its first signing community; a square is a school for the Deaf; an arrow is descent, a koine, or (dashed) the later spread of Lastnu Sign into a national language. <span class="sg-prop">every date and link is a proposal for DJ to change</span></p>
      <p>The dates follow Earth\u2019s Deaf-school history less 250 years: the Paris school (1760) is 1510, Hartford (1817) is 1567, the Milan congress (1880) is 1630, the World Federation of the Deaf (1951) is 1701, the year Lastnu is born, and Gestuno (1975) is 1725.</p>
      <p>The lineage does not follow the spoken families. Emaran and Estijan are in one spoken family and one sign line; Arten is spoken in another family entirely, yet Arten Sign descends from Emaran Sign, as ASL descends from French Sign Language and not from English; Dahen and Pelugrotoan Sign are independent of all of them, as BSL is of ASL though both are signed among English speakers.</p></div>
      ${svg}<ul class="sg-note">${listed}</ul>`;
}

// ── how they work ─────────────────────────────────────────────────────────

function howPage(el, index) {
    const hs = Object.entries(HANDSHAPES).map(([id, h]) => `<div title="${esc(h.name)}"><svg viewBox="-4 4 68 78" style="width:100%;height:64px;color:var(--text)">${handSvg(id)}</svg><div>${esc(id)}${h.core ? ' \u2605' : ''}</div></div>`).join('');
    el.innerHTML = `<div class="sg-note">
      <h3 class="sg-sec">What a sign is made of</h3>
      <p>A sign is not a gesture and not a spoken word spelled in the air. Stokoe (1960) showed that ASL signs are built from a small set of meaningless parts: a <b>place</b> (location), a <b>handshape</b> and a <b>movement</b>. Battison (1978) added <b>orientation</b> of the palm and fingers; Brentari (1998) and Liddell and Johnson (1989) showed that handshape and movement play the roles consonants and vowels play in speech, and that signs have syllables, though the parts are made at once and not in a row. The <b>non-manual markers</b> (eyebrows, head, mouth and body) belong to the grammar, as intonation does to speech.</p>
      <p>Two constraints govern signs made with two hands (Battison 1978): <i>symmetry</i> (if both hands move they share a handshape, location and movement) and <i>dominance</i> (if only one moves, the other\u2019s handshape is one of the unmarked set A S B 5 1 C O, marked \u2605 below). The generator repairs any sign that breaks them, and a test checks none does.</p>
      <p>Notation: <code>ham</code> is a simplified, ASCII form of HamNoSys (Hanke 2004); <code>stokoe</code> is a simplified Stokoe (1960) place-handshape-movement string, such as <code>MoCn</code>, a C hand at the mouth, bending.</p>
      <h3 class="sg-sec">The handshapes</h3></div><div class="sg-fs">${hs}</div>
      <div class="sg-note">
      <h3 class="sg-sec">Not derived from the spoken language</h3>
      <p>BSL and ASL are not mutually intelligible, though both communities speak English. ASL descends from French Sign Language, brought to Hartford in 1817 by Laurent Clerc, and from the sign of Martha\u2019s Vineyard, where hereditary deafness made signing a village habit (Groce 1985); Woodward (1978) found about three in five of its signs shared with French Sign Language. Families of sign languages follow <b>schools</b>, so here Arten Sign descends from Emaran Sign by a teacher\u2019s journey, whatever the spoken families. Only two things ever pass from speech to sign, and they pass late: <b>fingerspelling</b> copies the written alphabet, letter by letter, and <b>mouthings</b> shape a spoken word on the lips; each can then seed an <i>initialised sign</i> (ASL WATER is made with a W).</p>
      <h3 class="sg-sec">Iconicity and its wearing away</h3>
      <p>New signs are usually iconic: a hand shows how a thing is held, what it looks like or where it is. Frishberg (1975) set 19th-century ASL signs beside modern ones and found them less iconic, more symmetrical, nearer the face and neutral space, with movements smaller and moved from the arm to the wrist, and compounds fused into single signs. The generator applies those tendencies a generation (25 years) at a time and measures iconicity as the strength of the original image times the share of the coined form that is left, so an older sign is less iconic. Frequent signs wear first.</p>
      <h3 class="sg-sec">Village sign languages</h3>
      <p>Where deafness is common and hereditary a village may sign as a whole: Martha\u2019s Vineyard (Groce 1985), Al-Sayyid Bedouin Sign Language (Sandler, Meir, Padden and Aronoff 2005; a consistent word order within a generation or two), and Kata Kolok of Bengkala in Bali (Marsaja 2008, hearing and deaf villagers together). Sandler (2011) found handshapes there not at first contrastive, which is why Lurvani Sign keeps free variants.</p>
      <h3 class="sg-sec">One standard for all</h3>
      <p>Spoken Lastnu is the language everyone uses; Lastnu Sign is made the same way International Sign and Gestuno were: delegates of the national Deaf communities agree a common vocabulary, preferring signs that are transparent to others, and a dictionary fixes it (McKee and Napier 2002 on International Sign). Its signs record which national language each came from, and the national languages later borrow some back.</p>
      <h3 class="sg-sec">Sources</h3>
      <ul>${(index._sources || []).map((s) => `<li>${esc(s)}</li>`).join('')}</ul>
      <p>Which nations, which dates, the village and every population figure are proposals for DJ. The chart (data/languages.json) is untouched.</p></div>`;
}
