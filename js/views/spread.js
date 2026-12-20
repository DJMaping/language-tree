/**
 * Spread of words: one meaning on the map, with a year slider. Which languages
 * have the word, whether they inherited it, coined it from their own parts,
 * gave an old word the new sense, or took it from another language, from whom
 * and when, with the form in each, and an arrow from donor to borrower.
 *
 * It is Earth's "tea" map for any word: on Earth the word for tea is cha in
 * the languages that had it overland or through Macao and te in those that
 * had it from the Min-speaking port of Xiamen (Dahl 2013, "Tea", WALS chapter
 * 138, in Dryer & Haspelmath eds., wals.info/chapter/138). The same road is
 * drawn here from each language's own derivation.
 *
 * The data is data/sim/word-spread.json (scripts/build-word-spread.js), made
 * from the languages as the engine derives them: each word's loan source, year
 * and form as first taken come from the entry and its derivation history
 * (entry.loan.from / .year, history.protoForm), a coined word's year from
 * lexicon/modern.js. A leaf language has the word at the year its line took or
 * coined it; an inherited word is there from the start. Forms are today's;
 * the form as first taken is in the side panel.
 *
 * A country is coloured by its main language (views/main-lang.js).
 */

import { esc, keyColor } from '../views.js';
import { sayButton } from '../speech.js';
import { countryMap, legend } from './geo.js';
import { makeZoomable } from './zoom.js';
import { mainLanguages, locator } from './main-lang.js';

// [lang, ipa, kind, from, year, donorForm, first, inh, route]
const R = { lang: 0, ipa: 1, kind: 2, from: 3, year: 4, donor: 5, first: 6, inh: 7, route: 8 };

/**
 * What Earth did with some of the same words, for the look of it. Etymologies as
 * Wiktionary and the OED give them; tea after Dahl 2013 (WALS 138).
 */
const EARTH = {
    tea: 'Earth\u2019s own tea map: cha (Mandarin and Cantonese: overland by way of Persian and Russian, and by sea from Macao with the Portuguese) in the east and the south, te (Min Nan, from the port of Xiamen, where the Dutch bought it) in western Europe and Southeast Asia. WALS chapter 138 (Dahl 2013) counts 110 languages with the cha type and 84 with the te type.',
    sugar: 'On Earth: Sanskrit \u015barkar\u0101, Persian shakar, Arabic sukkar, Medieval Latin zuccarum, then Italian zucchero, French sucre and English sugar: one road east to west by way of the sugar trade.',
    coffee: 'On Earth: Arabic qahwa, Turkish kahve, Italian caff\u00e8, Dutch koffie, English coffee, spread outward from Yemen and Istanbul with the trade in the drink.',
    paper: 'On Earth: Greek papyros through Latin to English paper and French papier, while Arabic k\u0101ghad (from Persian) went east and south with the paper itself, which came from China.',
    wine: 'On Earth: Latin vinum, whose cognates are in Germanic (wine), Celtic, Slavic (vino) and Armenian: one of the oldest words of the Mediterranean to travel with its trade.',
    king: 'On Earth: Germanic *kuningaz was taken into Finnish (kuningas) and Slavic (knyaz, knez): a word for a ruler that went to peoples who had their own.',
};

const label = (y) => (y >= 0 ? `${y} AFA` : `${(-y).toLocaleString('en-GB')} BFA`);
const KINDS = {
    native: { label: 'inherited', color: '#6f8fb0' },
    calque: { label: 'coined from its own words', color: '#3aa17e' },
    extension: { label: 'an old word, new sense', color: '#a8b53a' },
    none: { label: 'not yet (or no word)', color: 'var(--bg-sunken)' },
};

let timer = null;

export function render(el, ctx) {
    const { wordspread: WS, model, state, shapes, presentYear } = ctx;
    if (timer) { clearTimeout(timer); timer = null; }
    const names = Object.keys(WS.glosses);
    state.gloss = WS.glosses[state.gloss] ? state.gloss : (WS.named.includes('tea') ? 'tea' : names[0]);
    const G = WS.glosses[state.gloss];
    const recs = new Map(G.words.map((w) => [w[R.lang], w]));

    // the span of the slider: from the earliest taking to the present
    const years = G.words.map((w) => w[R.year]).filter((y) => y != null);
    const y0 = years.length ? Math.floor(Math.min(...years) / 10) * 10 : presentYear - 100;
    state.year = state.year == null ? presentYear : Math.max(y0, Math.min(presentYear, state.year));
    const Y = state.year;

    const kids = new Set(model.languages.map((l) => l.parentId));
    const living = (id) => { const l = model.byId.get(id); return !!l && l.died == null && !l.diverged && !kids.has(id); };
    const mainOf = mainLanguages(ctx, living);
    const locate = locator(ctx, mainOf);

    // what a language has at year Y
    const stateOf = (id) => {
        const w = recs.get(id);
        if (!w) return { k: 'none' };
        const kind = w[R.kind];
        if (kind === 'native') return { k: 'native', w };
        if (w[R.year] != null && w[R.year] > Y) return { k: 'none', w, later: true };
        return { k: kind, w };
    };
    const donorColour = (from) => keyColor(from, 62, 55);
    const colourOf = (s) => (s.k === 'loan' ? donorColour(s.w[R.from] ?? '?') : KINDS[s.k].color);
    const nameOf = (id) => model.byId.get(id)?.name ?? id;

    // the legend: donors with what they gave, then the other ways of having the word
    const donors = new Map(), other = new Map();
    for (const [, m] of mainOf) {
        const s = stateOf(m.id);
        if (s.k === 'loan') donors.set(s.w[R.from], (donors.get(s.w[R.from]) || 0) + 1);
        else other.set(s.k, (other.get(s.k) || 0) + 1);
    }
    const lg = [...donors].sort((a, b) => b[1] - a[1]).slice(0, 12).map(([from, n]) => ({ label: `from ${nameOf(from)}`, color: donorColour(from), count: n }))
        .concat(['native', 'calque', 'extension', 'none'].filter((k) => other.has(k)).map((k) => ({ label: KINDS[k].label, color: KINDS[k].color, count: other.get(k) })));

    // arrows: every taking up to the year, brighter the more recent
    const [bx0, by0, bx1, by1] = shapes.bounds;
    const W = 1100, k = W / (bx1 - bx0), H = Math.round((by1 - by0) * k);
    const pt = ([lon, lat]) => [(lon - bx0) * k, (by1 - lat) * k];
    const arrows = [];
    for (const w of G.words) {
        if (w[R.kind] !== 'loan' || w[R.inh] || !w[R.from] || w[R.year] == null || w[R.year] > Y) continue;
        const a = locate(w[R.from]), b = locate(w[R.lang]);
        if (!a || !b || (Math.abs(a[0] - b[0]) < 0.5 && Math.abs(a[1] - b[1]) < 0.5)) continue;
        arrows.push({ w, a: pt(a), b: pt(b), age: Y - w[R.year] });
    }
    const arc = ({ a, b }) => {
        const mx = (a[0] + b[0]) / 2, my = (a[1] + b[1]) / 2, dx = b[0] - a[0], dy = b[1] - a[1];
        const bow = Math.min(120, Math.hypot(dx, dy) * 0.18);
        return `M${a[0].toFixed(1)},${a[1].toFixed(1)} Q${(mx - dy * bow / Math.hypot(dx, dy)).toFixed(1)},${(my + dx * bow / Math.hypot(dx, dy)).toFixed(1)} ${b[0].toFixed(1)},${b[1].toFixed(1)}`;
    };
    const overlay = `<defs><marker id="sp-head" viewBox="0 0 8 8" refX="7" refY="4" markerWidth="5" markerHeight="5" orient="auto"><path d="M0,0 L8,4 L0,8 z" fill="context-stroke"/></marker></defs>
      <g class="sp-arrows">${arrows.map((r) => `<path d="${arc(r)}" fill="none" stroke="${donorColour(r.w[R.from])}" stroke-width="1.3" opacity="${r.age < 60 ? 0.95 : r.age < 200 ? 0.6 : 0.3}" marker-end="url(#sp-head)"><title>${esc(nameOf(r.w[R.from]))} \u2192 ${esc(nameOf(r.w[R.lang]))}, ${label(r.w[R.year])}</title></path>`).join('')}</g>
      <g class="sp-donors">${[...new Set(arrows.map((r) => r.w[R.from]))].map((id) => { const p = locate(id); if (!p) return ''; const [x, y] = pt(p); return `<circle cx="${x.toFixed(1)}" cy="${y.toFixed(1)}" r="4" fill="${donorColour(id)}" stroke="var(--bg)" stroke-width="1"><title>${esc(nameOf(id))}</title></circle>`; }).join('')}</g>`;

    const sel = state.sel && recs.has(state.sel) ? state.sel : null;
    const selCountries = [...mainOf].filter(([, m]) => m.id === sel).map(([c]) => c);
    const formOf = (id) => { const w = recs.get(id); return w ? w[R.ipa] : null; };
    let map = countryMap(shapes, {
        fill: (c) => { const m = mainOf.get(c); return m ? colourOf(stateOf(m.id)) : 'var(--bg-sunken)'; },
        title: (c) => {
            const m = mainOf.get(c);
            if (!m) return `${c}: no language`;
            const s = stateOf(m.id), f = formOf(m.id);
            return `${c}: ${nameOf(m.id)}, ${s.k === 'none' ? (s.later ? `takes it in ${label(s.w[R.year])}` : 'no word for it') : `${f ? `/${f}/ ` : ''}${describe(s)}`}`;
        },
        selected: selCountries[0],
    });
    map = map.replace('</svg>', `${overlay}</svg>`);

    function describe(s) {
        const w = s.w;
        if (s.k === 'loan') return `from ${nameOf(w[R.from])}${w[R.donor] ? ` /${w[R.donor]}/` : ''}${w[R.year] != null ? `, ${label(w[R.year])}` : ''}`;
        if (s.k === 'calque') return `coined from its own words, ${label(w[R.year])}`;
        if (s.k === 'extension') return `an old word given the new sense, ${label(w[R.year])}`;
        return 'inherited';
    }

    // who has it at the year, earliest first
    const have = [...recs].map(([id]) => ({ id, s: stateOf(id) })).filter((r) => r.s.k !== 'none' && living(r.id));
    const listed = have.filter((r) => r.s.k !== 'native').sort((a, b) => (a.s.w[R.year] ?? 0) - (b.s.w[R.year] ?? 0));
    const nNative = have.length - listed.length;
    const rows = listed.slice(0, 60).map(({ id, s }) => `<tr data-lang="${esc(id)}"${id === sel ? ' class="sel"' : ''}>
        <td><button class="linklike" data-pick="${esc(id)}">${esc(nameOf(id))}</button><div class="hint">${esc(describe(s))}</div></td>
        <td class="sp-form">/${esc(s.w[R.ipa])}/ ${sayButton(s.w[R.ipa])}</td></tr>`).join('');

    const group = (names2) => names2.map((g) => `<option value="${esc(g)}"${g === state.gloss ? ' selected' : ''}>${esc(g)} (${WS.glosses[g].loans})</option>`).join('');
    const famous = WS.named.filter((g) => WS.glosses[g]);
    const rest = names.filter((g) => !famous.includes(g)).sort((a, b) => WS.glosses[b].loans - WS.glosses[a].loans || a.localeCompare(b));
    el.innerHTML = `
      <div class="views-controls">
        <label>Meaning <select id="sp-gloss"><optgroup label="Named">${group(famous)}</optgroup><optgroup label="Most borrowed or newly coined">${group(rest)}</optgroup></select></label>
        <button class="btn" id="sp-play">${state.playing ? 'Pause' : 'Play'}</button>
        <input type="range" id="sp-year" min="${y0}" max="${presentYear}" step="1" value="${Y}" aria-label="Year">
        <b class="sp-year">${label(Y)}</b>
        <span class="hint">Number after each meaning: languages that took or coined it. A country is its main language; arrows run from donor to borrower, brighter the more recent. ${have.length} living languages have it at ${label(Y)}: ${listed.length} borrowed or coined, ${nNative} inherited.${WS.missingNamed?.length ? ` Not in the vocabulary yet: ${esc(WS.missingNamed.join(', '))}.` : ''}</span>
      </div>
      <div class="views-split sp-split">
        <div class="views-main">${map}${legend(lg)}
          ${EARTH[state.gloss] ? `<p class="hint sp-earth">${esc(EARTH[state.gloss])}</p>` : ''}</div>
        <div class="views-side" id="sp-side">${side(sel)}
          <h4>Took or coined it by ${label(Y)}</h4>
          <table class="sp-list">${rows || '<tr><td class="hint">No language has taken it yet.</td></tr>'}</table>
          ${listed.length > 60 ? `<div class="hint">and ${listed.length - 60} more</div>` : ''}</div>
      </div>`;

    function side(id) {
        if (!id) return '<div class="hint">Click a country or a language for its word and where it came from.</div>';
        const s = stateOf(id), w = recs.get(id);
        const chain = [];
        let cur = w, guard = 0;
        while (cur && cur[R.kind] === 'loan' && cur[R.from] && guard++ < 4) {
            const d = recs.get(cur[R.from]);
            chain.push(`${esc(nameOf(cur[R.from]))}${cur[R.donor] ? ` /${esc(cur[R.donor])}/` : ''}`);
            cur = d && d[R.kind] === 'loan' && d[R.from] !== cur[R.lang] ? d : null;
        }
        return `<h3>${esc(nameOf(id))}</h3>
          <div><b>/${esc(w[R.ipa])}/</b> ${sayButton(w[R.ipa])} <span class="hint">${esc(describe(s.k === 'none' ? { k: w[R.kind], w } : s))}</span></div>
          ${w[R.first] ? `<div class="hint">as first taken: /${esc(w[R.first])}/</div>` : ''}
          ${w[R.inh] && w[R.kind] !== 'native' ? '<div class="hint">taken by an ancestor of this language and inherited from it</div>' : ''}
          ${w[R.route] && w[R.kind] === 'loan' ? `<div class="hint">by way of: ${esc(w[R.route])}</div>` : ''}
          ${chain.length > 1 ? `<div class="hint">the road: ${chain.join(' \u2190 ')}</div>` : ''}
          <button class="btn" data-focus-lang="${esc(id)}">Show in the tree</button>`;
    }

    const rerender = () => render(el, ctx);
    el.querySelector('#sp-gloss').addEventListener('change', (e) => { state.gloss = e.target.value; state.year = null; state.sel = null; state.playing = false; rerender(); });
    el.querySelector('#sp-year').addEventListener('input', (e) => { state.year = +e.target.value; rerender(); });
    el.querySelectorAll('[data-pick]').forEach((b) => b.addEventListener('click', () => { state.sel = b.dataset.pick; rerender(); }));
    el.querySelector('#sp-play').addEventListener('click', () => {
        state.playing = !state.playing;
        if (state.playing && state.year >= presentYear) state.year = y0;
        rerender();
    });
    makeZoomable(el.querySelector('.views-map'), state, 'spread');
    el.querySelector('.views-map')?.addEventListener('click', (e) => {
        const c = e.target.closest('[data-country]');
        const m = c && mainOf.get(c.getAttribute('data-country'));
        if (m && recs.has(m.id)) { state.sel = m.id; rerender(); }
    });
    if (state.playing) {
        timer = setTimeout(() => {
            timer = null;
            const step = Math.max(2, Math.round((presentYear - y0) / 120));
            state.year = Math.min(presentYear, Y + step);
            if (state.year >= presentYear) state.playing = false;
            if (typeof document !== 'undefined' && document.contains(el)) rerender();
        }, 90);
    }
}
