/**
 * Kinship (Views > Words & names; DJ's language idea 17, 21 Dec 2026): which
 * of Murdock's six systems a people sorts its relatives by, and what it calls
 * each one, in its own words. Relatives who share a word share a colour, so
 * the system can be seen in the family tree. Worked out by the Rust engine
 * (engine/src/lexicon/kinship.rs) into data/sim/measures/languages.json; the
 * map of the systems, beside Earth's, is in Typology maps. Changes no word.
 */

import { esc } from '../views.js';

const ABOUT = {
    Hawaiian: ['Everyone of your parents\u2019 age is a father or a mother, and every cousin is a brother or a sister.', 'Hawaiian, Maori'],
    Eskimo: ['Your own household has its words; uncles, aunts and cousins are lumped together, whichever side they are on.', 'English, French, Inuit'],
    Iroquois: ['Your father\u2019s brother is a father and your mother\u2019s sister a mother, so their children are your brothers and sisters. Only the other uncle and aunt have words of their own, and their children are cousins.', 'Iroquois, Tamil, Navajo'],
    Crow: ['As Iroquois, but the line runs through mothers: everyone in your father\u2019s mother\u2019s line is a \u201cfather\u201d or an \u201caunt\u201d, whatever their age.', 'Crow, Akan, Hopi'],
    Omaha: ['As Iroquois, but the line runs through fathers: everyone in your mother\u2019s father\u2019s line is an \u201cuncle\u201d or a \u201cmother\u201d, whatever their age.', 'Omaha, Dinka'],
    Sudanese: ['Every relative has a name of their own, built from the ones before.', 'Latin, Arabic, Chinese, Turkish'],
};
const ORDER = Object.keys(ABOUT);
const SIDES = [
    ['Father\u2019s side', ['father\'s brother', 'father\'s sister'], ['father\'s brother\'s son', 'father\'s brother\'s daughter', 'father\'s sister\'s son', 'father\'s sister\'s daughter']],
    ['Mother\u2019s side', ['mother\'s brother', 'mother\'s sister'], ['mother\'s brother\'s son', 'mother\'s brother\'s daughter']],
];

export function render(el, ctx) {
    const { model, measures, state } = ctx;
    const M = measures.languages;
    const langs = model.languages.filter((l) => M[l.id]?.kin?.length).sort((a, b) => a.name.localeCompare(b.name));
    state.lang = M[state.lang]?.kin ? state.lang : M.lycroan ? 'lycroan' : langs[0]?.id;
    const m = M[state.lang];
    if (!m) { el.innerHTML = '<div class="views-empty">No language has been measured yet.</div>'; return; }
    const kin = new Map(m.kin.map(([who, meaning, word]) => [who, { meaning, word }]));
    // relatives called by one word take one colour; a word only one of them has stays plain
    const uses = new Map();
    for (const { word } of kin.values()) uses.set(word, (uses.get(word) ?? 0) + 1);
    const shared = [...uses].filter(([, n]) => n > 1).map(([w]) => w);
    const tint = (word) => { const i = shared.indexOf(word); return i < 0 ? '' : ` style="border-left:4px solid var(--fam-${i % 8});padding-left:8px"`; };
    const cell = (who, label = who) => { const k = kin.get(who); return `<td${k ? tint(k.word) : ''}><span class="hint">${esc(label)}</span><br><b>${k ? esc(k.word) : '?'}</b>${k ? ` <span class="hint">"${esc(k.meaning)}"</span>` : ''}</td>`; };
    const [about, earth] = ABOUT[m.kinship];
    const by = new Map(ORDER.map((s) => [s, []]));
    for (const l of langs) by.get(M[l.id].kinship)?.push(l);
    el.innerHTML = `<div class="views-controls"><label>Language <input id="kn-lang" list="kn-langs" value="${esc(model.byId.get(state.lang).name)}"></label>
        <datalist id="kn-langs">${langs.map((l) => `<option value="${esc(l.name)}">`).join('')}</datalist></div>
      <div class="card"><h3>${esc(m.kinship)} system</h3><p>${esc(about)}</p><div class="hint">On Earth: ${esc(earth)}.</div></div>
      <table class="views-table"><tr>${cell('father')}${cell('mother')}</tr></table>
      ${SIDES.map(([side, elders, cousins]) => `<h3>${side}</h3><table class="views-table"><tr>${elders.map((w) => cell(w)).join('')}</tr><tr>${cousins.slice(0, 2).map((w) => cell(w)).join('')}</tr>${cousins.length > 2 ? `<tr>${cousins.slice(2).map((w) => cell(w)).join('')}</tr>` : ''}</table>`).join('')}
      <div class="hint">Relatives with the same coloured edge are called by the same word. Your mother\u2019s sister\u2019s children go by the same words as your father\u2019s brother\u2019s${m.kinship === 'Sudanese' ? ' only in the other systems; here each is said in full' : ''}.</div>
      <h3>Who uses which</h3><table class="views-table compact"><tr><th>System</th><th>Languages</th><th></th></tr>${ORDER.map((s) => `<tr><td>${s}</td><td>${by.get(s).length}</td><td class="hint">${by.get(s).slice(0, 12).map((l) => esc(l.name)).join(', ')}${by.get(s).length > 12 ? '\u2026' : ''}</td></tr>`).join('')}</table>`;
    el.querySelector('#kn-lang').addEventListener('change', (e) => { const l = langs.find((x) => x.name.toLowerCase() === e.target.value.trim().toLowerCase()); if (l) { state.lang = l.id; render(el, ctx); } });
}
