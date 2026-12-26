/**
 * A family's etymological dictionary (DJ, 31 Oct 2026), printable, as
 * Pokorny's for Indo-European or Buck's comparative dictionary: each root
 * of the proto-language with its reflex in every living daughter, a meaning
 * that shifted shown beside its word, a word the daughter lost marked †, and
 * the sound laws between. The laws come first, numbered per daughter (its
 * whole line from the proto, oldest first, as the engine applied them);
 * each reflex then names the laws that shaped it, so "Ukhdari xato (3, 7,
 * 12)" can be read off the list. Worked out live from the family as it now
 * is, so a reroll rewrites it.
 */

import { shownGloss } from '../gloss.js';
import { esc } from '../views.js';
import { projectFor, configFor } from '../lang-project.js';
import { spellEntry } from '../engine/phonology/romanise.js';

const PAGE = 60;

/** The rules on a stage's whole line from the proto, oldest first: [{ id, label, year, stage }]. */
function lineLaws(project, st) {
    const out = [];
    let cur = st, until = Infinity;
    while (cur?.changeSet) {
        const rules = cur.changeSet.rules.filter((r) => r.year == null || r.year <= until);
        out.unshift(...rules.map((r) => ({ id: r.id, label: r.label ?? r.template ?? r.id, year: r.year ?? null, stage: cur.node?.name ?? cur.langId })));
        until = cur.node?.born ?? until;
        cur = cur.parentId ? project.stateOf(cur.parentId) : null;   // the proto has no mother: the Rust world refuses to be asked for one
    }
    return out;
}

export async function render(el, ctx) {
    const { model, presentYear, state } = ctx;
    const roots = [...new Set(model.languages.map((l) => model.familyRootOf.get(l.id)))]
        .filter((r) => r && r !== 'lastnu' && configFor(r, model)).map((r) => model.byId.get(r)).filter(Boolean)
        .sort((a, b) => a.name.localeCompare(b.name));
    state.root ??= model.familyRootOf.get('ukhdari') ?? roots[0]?.id;
    state.q ??= '';
    state.domain ??= '';
    state.core ??= true;
    state.laws ??= true;
    state.page ??= 0;
    state.order ??= 'gloss';
    el.innerHTML = `<div class="views-controls">
        <label>Family <select id="ed-root">${roots.map((r) => `<option value="${esc(r.id)}"${r.id === state.root ? ' selected' : ''}>${esc(r.name)}</option>`).join('')}</select></label>
        <label>Branch <select id="ed-branch"><option value="">all</option></select></label>
        <label>Find <input id="ed-q" value="${esc(state.q)}" placeholder="a meaning or a form" style="width:12em"></label>
        <label>Domain <select id="ed-domain"><option value="">all</option></select></label>
        <label><input type="checkbox" id="ed-core"${state.core ? ' checked' : ''}> basic vocabulary only</label>
        <label><input type="checkbox" id="ed-laws"${state.laws ? ' checked' : ''}> with the laws</label>
        <label>Order <select id="ed-order"><option value="gloss">by meaning</option><option value="form"${state.order === 'form' ? ' selected' : ''}>by root</option></select></label>
        <button class="btn" id="ed-print">Print</button> <button class="btn" id="ed-csv">CSV</button>
      </div><div id="ed-out"><div class="hint">Working out the family (this takes a few seconds)…</div></div>`;
    const again = () => render(el, ctx);
    el.querySelector('#ed-root').addEventListener('change', (e) => { state.root = e.target.value; state.page = 0; state.domain = ''; state.branch = ''; again(); });
    el.querySelector('#ed-q').addEventListener('change', (e) => { state.q = e.target.value.trim(); state.page = 0; again(); });
    el.querySelector('#ed-core').addEventListener('change', (e) => { state.core = e.target.checked; state.page = 0; again(); });
    el.querySelector('#ed-laws').addEventListener('change', (e) => { state.laws = e.target.checked; again(); });
    el.querySelector('#ed-order').addEventListener('change', (e) => { state.order = e.target.value; state.page = 0; again(); });
    const rootNode = model.byId.get(state.root);
    if (!rootNode) return;
    await new Promise((r) => setTimeout(r, 20));
    if (model.byId.get(state.root) !== rootNode) return;   // another family chosen meanwhile: its own render draws it
    const out = el.querySelector('#ed-out');
    try {
        const project = projectFor(model, state.root, presentYear);
        const proto = project.stateOf(state.root);
        // the living daughters: the family's leaves, in the chart's order
        const members = model.languages.filter((l) => model.familyRootOf.get(l.id) === state.root);
        const parents = new Set(members.map((l) => l.parentId));
        // a branch: one of the proto's daughters and everything under it
        const branches = members.filter((l) => l.parentId === state.root);
        const under = (id, anc) => { for (let n = model.byId.get(id); n; n = model.byId.get(n.parentId)) if (n.id === anc) return true; return false; };
        const bsel = el.querySelector('#ed-branch');
        bsel.innerHTML = `<option value="">all</option>${branches.map((b) => `<option value="${esc(b.id)}"${b.id === state.branch ? ' selected' : ''}>${esc(b.name)}</option>`).join('')}`;
        bsel.addEventListener('change', (e) => { state.branch = e.target.value; state.page = 0; again(); });
        const daughters = members.filter((l) => !parents.has(l.id) && l.id !== state.root && !l.generated && (!state.branch || under(l.id, state.branch))).map((l) => {
            const st = project.stateOf(l.id);
            if (!st) return null;
            const laws = lineLaws(project, st);
            const number = new Map(laws.map((r, i) => [r.id, i + 1]));
            return { node: l, st, laws, number, byId: new Map(st.entries.filter((e) => !e.paradigm).map((e) => [e.id, e])) };
        }).filter(Boolean);
        const domains = [...new Set(proto.entries.map((e) => e.domain).filter(Boolean))].sort();
        const sel = el.querySelector('#ed-domain');
        sel.innerHTML = `<option value="">all</option>${domains.map((d) => `<option${d === state.domain ? ' selected' : ''}>${esc(d)}</option>`).join('')}`;
        sel.addEventListener('change', (e) => { state.domain = e.target.value; state.page = 0; again(); });
        const q = state.q.toLowerCase();
        let roots_ = proto.entries.filter((e) => !e.paradigm && e.form?.length && (!state.core || e.core) && (!state.domain || e.domain === state.domain)
            && (!q || e.gloss.toLowerCase().includes(q) || e.ipa.includes(q) || spellEntry(proto, e).toLowerCase().includes(q)
                || daughters.some((d) => { const x = d.byId.get(e.id); return x && (x.ipa.includes(q) || spellEntry(d.st, x).toLowerCase().includes(q)); })));
        roots_ = state.order === 'form' ? roots_.sort((a, b) => a.ipa.localeCompare(b.ipa)) : roots_.sort((a, b) => a.gloss.localeCompare(b.gloss));
        const reflex = (d, e) => {
            const x = d.byId.get(e.id);
            if (!x) return { text: '—', laws: [] };
            const lost = x.retired;
            const laws = state.laws ? [...new Set((d.st.histories.get(e.id)?.steps || []).filter((s) => s.applied && d.number.has(s.ruleId)).map((s) => d.number.get(s.ruleId)))].sort((a, b) => a - b) : [];
            // a word kept beside the one that replaced it is "archaic", not a new meaning
            const archaic = x.gloss === `${e.gloss} (archaic)`;
            return { text: `${lost ? '†' : ''}${spellEntry(d.st, x)}`, ipa: x.ipa, shifted: x.gloss !== e.gloss && !archaic ? shownGloss(x.gloss) : null, archaic, laws, lost };
        };
        const entryHtml = (e) => {
            const from = e.derivedFrom ? proto.entries.find((b) => b.id === e.derivedFrom.base) : null;
            return `<div class="ed-entry"><div class="ed-head"><b>*${esc(spellEntry(proto, e))}</b> <span class="ipa">/${esc(e.ipa)}/</span> ‘${esc(shownGloss(e.gloss))}’ <span class="hint">${esc(e.pos ?? '')}${e.domain ? `, ${esc(e.domain)}` : ''}${from ? `; from *${esc(spellEntry(proto, from))} ‘${esc(from.gloss)}’` : ''}</span></div>
              <div class="ed-reflexes">${daughters.map((d) => { const r = reflex(d, e); return `<span class="ed-r"><span class="hint">${esc(d.node.name)}</span> ${r.lost ? '<span class="hint">' : '<b>'}${esc(r.text)}${r.lost ? '</span>' : '</b>'}${r.shifted ? ` ‘${esc(r.shifted)}’` : ''}${r.archaic ? ' <i class="hint">archaic</i>' : ''}${r.laws.length ? ` <span class="hint">(${r.laws.join(', ')})</span>` : ''}</span>`; }).join('')}</div></div>`;
        };
        const lawsHtml = () => `<details class="ed-laws"${state.laws ? '' : ''}><summary>The laws between ${esc(rootNode.name)} and each daughter, numbered</summary>
            ${daughters.map((d) => `<div class="ed-lawlist"><b>${esc(d.node.name)}</b><ol>${d.laws.map((r) => `<li>${esc(r.label)} <span class="hint">${esc(r.stage)}${r.year != null ? `, ${r.year < 0 ? `${-r.year} BFA` : `${r.year} AFA`}` : ''}</span></li>`).join('')}</ol></div>`).join('')}</details>`;
        const pages = Math.max(1, Math.ceil(roots_.length / PAGE));
        state.page = Math.min(state.page, pages - 1);
        const shown = roots_.slice(state.page * PAGE, (state.page + 1) * PAGE);
        out.innerHTML = `<div class="hint">${roots_.length} roots of ${esc(rootNode.name)} in ${daughters.length} living daughters. † marks a word the daughter lost; a meaning in quotes beside a word is where its sense moved.</div>
          ${state.laws ? lawsHtml() : ''}
          <div class="ed-pager">${state.page > 0 ? '<button class="btn" id="ed-prev">‹ Earlier</button>' : ''} page ${state.page + 1} of ${pages} ${state.page < pages - 1 ? '<button class="btn" id="ed-next">Later ›</button>' : ''}</div>
          <div class="ed-list">${shown.map(entryHtml).join('')}</div>`;
        out.querySelector('#ed-prev')?.addEventListener('click', () => { state.page -= 1; again(); });
        out.querySelector('#ed-next')?.addEventListener('click', () => { state.page += 1; again(); });
        el.querySelector('#ed-print').onclick = () => {
            const w = window.open('', '_blank');
            if (!w) return;
            w.document.write(`<!doctype html><meta charset="utf-8"><title>${esc(rootNode.name)}: an etymological dictionary</title>
              <style>body{font-family:Georgia,serif;margin:28px;color:#111;font-size:12px}h1{font-size:20px}.hint{color:#555}.ipa{color:#444}.ed-entry{break-inside:avoid;margin:8px 0;border-bottom:1px solid #ddd;padding-bottom:4px}.ed-r{display:inline-block;margin-right:14px}details{display:block}summary{font-weight:bold}ol{columns:2;font-size:11px}</style>
              <h1>${esc(rootNode.name)}: an etymological dictionary</h1><p class="hint">${roots_.length} roots, ${daughters.length} living daughters${state.domain ? `, ${esc(state.domain)}` : ''}${state.core ? ', basic vocabulary' : ''}.</p>
              ${state.laws ? lawsHtml().replace('<details class="ed-laws">', '<details class="ed-laws" open>') : ''}${roots_.map(entryHtml).join('')}`);
            w.document.close();
            w.focus();
            setTimeout(() => w.print(), 400);
        };
        el.querySelector('#ed-csv').onclick = () => {
            const cell = (s) => `"${String(s ?? '').replace(/"/g, '""')}"`;
            const rows = [['root', 'ipa', 'meaning', 'pos', 'domain', ...daughters.map((d) => d.node.name)].map(cell).join(',')];
            for (const e of roots_) rows.push([`*${spellEntry(proto, e)}`, e.ipa, e.gloss, e.pos, e.domain, ...daughters.map((d) => { const r = reflex(d, e); return `${r.text}${r.shifted ? ` '${r.shifted}'` : ''}`; })].map(cell).join(','));
            const a = document.createElement('a');
            a.href = URL.createObjectURL(new Blob([`﻿${rows.join('\n')}`], { type: 'text/csv' }));
            a.download = `${rootNode.name.replace(/\W+/g, '-')}-etymological-dictionary.csv`;
            a.click();
            setTimeout(() => URL.revokeObjectURL(a.href), 2000);
        };
    } catch (err) {
        out.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        console.error(err);
    }
}
