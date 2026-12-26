/**
 * Language academies (Views > Words & names; DJ, 21 Dec 2026): who guards a
 * language's standard, since when, and what they would rule on. The purist and
 * prestige academies' lists are worked out live (lexicon/academy.js); the
 * Raledrian board shows the spelling before and after it, and Taval's lists
 * the old colonies that share its standard. The academies: data/history/academies.json.
 * Changes no word.
 */

import { esc } from '../views.js';
import { projectFor } from '../lang-project.js';
import { rulings } from '../engine/lexicon/academy.js';
import { spellEntry } from '../engine/phonology/romanise.js';
import { sayButton } from '../speech.js';

let DATA = null;
const SHOWN = 40;
const KIND = {
    purist: 'puts its own words in place of foreign ones',
    prestige: 'prefers its own words, and lets a foreign one in where there is none',
    standard: 'keeps one written standard for many countries',
    spelling: 'settles how the language is spelled',
    guardian: 'guards the one standard',
};

const tick = () => new Promise((r) => setTimeout(r, 20));

function ruledTable(model, st, rows, accept) {
    const nameOf = (id) => model.byId.get(id)?.name ?? id;
    const cell = (r) => {
        if (r.ruling === 'own') return `<b>${esc(spellEntry(st, r.entry))}</b> ${sayButton(r.entry.ipa, 'Hear it', st)} <span class="hint">its own older word</span>`;
        if (r.ruling === 'coined') return `<b>${esc(st.romanisation.spell(r.form))}</b> ${sayButton(r.ipa, 'Hear it', st)} <span class="hint">coined: ${esc(r.parts.map((p) => `"${p.gloss}"`).join(' + '))}</span>`;
        return `<span class="hint">${accept}</span>`;
    };
    return `<table class="views-table compact"><tr><th>Meaning</th><th>Foreign word</th><th>From</th><th>Came in</th><th>The academy says</th></tr>${rows.slice(0, SHOWN).map((r) => `<tr><td>${esc(r.foreign.gloss)}</td><td>${esc(spellEntry(st, r.foreign))} ${sayButton(r.foreign.ipa, 'Hear it', st)}</td><td>${esc(nameOf(r.from))}</td><td>${Math.round(r.year)}</td><td>${cell(r)}</td></tr>`).join('')}</table>${rows.length > SHOWN ? `<div class="hint">The ${SHOWN} commonest of ${rows.length}.</div>` : ''}`;
}

function countLine(rows) {
    const n = (k) => rows.filter((r) => r.ruling === k).length;
    return `${rows.length} foreign words: its own word exists for ${n('own')}, a new one can be coined for ${n('coined')}, and ${n('kept')} would stay.`;
}

/** The former colonies whose standard the academy keeps in step with the homeland's. */
function membersTable({ model }, langId) {
    const kids = model.languages.filter((l) => l.parentId === langId && l.generated === 'colonial-daughter').sort((a, b) => a.born - b.born);
    if (!kids.length) return '';
    return `<h3>Its members</h3><table class="views-table compact"><tr><th>Language</th><th>Independent</th></tr>${kids.map((k) => `<tr><td>${esc(k.name)}</td><td>${k.born}</td></tr>`).join('')}</table>`;
}

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    if (!DATA) { el.innerHTML = '<div class="hint">Loading…</div>'; DATA = await (await fetch('data/history/academies.json', { cache: 'no-store' })).json(); }
    const list = DATA.academies.filter((a) => model.byId.has(a.lang));
    state.academy ??= list[0]?.id;
    const none = DATA.without && model.byId.has(DATA.without.lang) ? DATA.without : null;
    const a = list.find((x) => x.id === state.academy);
    el.innerHTML = `<div class="views-controls"><label>Academy <select id="ac-pick">${list.map((x) => `<option value="${esc(x.id)}"${x.id === state.academy ? ' selected' : ''}>${esc(x.name)}, ${x.founded}</option>`).join('')}${none ? `<option value="none"${state.academy === 'none' ? ' selected' : ''}>${esc(none.name)}, which has none</option>` : ''}</select></label></div><div id="ac-out"><div class="hint">Working it out…</div></div>`;
    el.querySelector('#ac-pick').addEventListener('change', (e) => { state.academy = e.target.value; render(el, ctx); });
    const pick = state.academy === 'none' ? none : a;
    if (!pick) return;
    await tick();
    const out = el.querySelector('#ac-out');
    try {
        const lang = model.byId.get(pick.lang);
        const project = projectFor(model, lang.id, presentYear);
        const st = project.stateOf(lang.id);
        let body = '';
        if (pick === none) {
            const rows = rulings(st, none.since).map((r) => ({ ...r, ruling: 'kept' }));
            body = `<div class="hint">${esc(none.note)}</div><h3>Foreign words since ${none.since}</h3>${ruledTable(model, st, rows, 'used as it is')}`;
        } else {
            body = `<div class="card"><b>${esc(pick.name)}</b>, founded c.${pick.founded}. It ${KIND[pick.kind]}.<div class="hint">On Earth: ${esc(pick.earth)}</div></div>`;
            if (pick.kind === 'spelling') {
                const mother = model.byId.get(lang.parentId);
                const mst = project.stateOf(mother.id);
                const was = new Map(mst.entries.map((e) => [e.id, e]));
                const rows = st.entries.filter((e) => e.core && !e.retired && !e.paradigm && was.has(e.id)).sort((x, y) => x.rank - y.rank)
                    .map((e) => ({ e, old: spellEntry(mst, was.get(e.id)), now: spellEntry(st, e) }));
                const changed = rows.filter((r) => r.old !== r.now);
                body += `<h3>Spelling before and after</h3><div class="hint">Until then everyone wrote ${esc(lang.name)} the ${esc(mother.name)} way, more or less. ${lang.spellingSettled ? `Its own spelling settled in ${lang.spellingSettled}. ` : ''}${changed.length} of its ${rows.length} everyday words that both languages kept are now spelled differently.</div>
                  <table class="views-table compact"><tr><th>Meaning</th><th>${esc(mother.name)} spelling</th><th>${esc(lang.name)} spelling</th></tr>${changed.slice(0, SHOWN).map((r) => `<tr><td>${esc(r.e.gloss)}</td><td>${esc(r.old)}</td><td><b>${esc(r.now)}</b> ${sayButton(r.e.ipa, 'Hear it', st)}</td></tr>`).join('')}</table>`;
            } else if (pick.kind !== 'guardian') {
                const rows = rulings(st, pick.since);
                if (pick.kind === 'standard') body += membersTable(ctx, lang.id);
                body += rows.length ? `<h3>Its list of foreign words</h3><div class="hint">Words that came in since ${pick.since}. ${countLine(rows)}</div>${ruledTable(model, st, rows, pick.kind === 'purist' ? 'no word of its own yet' : 'let in')}` : `<div class="hint">No foreign words have come in since ${pick.since}.</div>`;
            } else {
                const words = st.entries.filter((e) => !e.retired && !e.paradigm);
                body += `<div class="hint">It keeps one dictionary of ${words.length} words and one regular grammar for everyone who speaks it.</div>`;
            }
        }
        out.innerHTML = body;
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
