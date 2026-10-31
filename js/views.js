/**
 * The Views window: the whole world's languages at once.
 *
 * The chart and the panel look at one language at a time. These views compare
 * them all: maps of who speaks what and of typological features, a dashboard
 * of the families, relatedness measured from the words, a word across the
 * whole tree, a name forge, a dictionary, the canon's place names in their
 * own languages and scripts, the web of contact, and snapshots of
 * any year. Opened from the top bar (or V), closed with Esc.
 *
 * Views that compare every language read data/views.json, precomputed by
 * `npm run views` because deriving all families takes half a minute; the
 * window says when it was built and warns when the chart has changed since.
 * The name forge and the dictionary derive the one language you pick, live.
 */

import { voice, setVoice, speed, setSpeed } from './speech.js';
import { render as renderMap } from './views/map.js';
import { render as renderTypology } from './views/typology.js';
import { render as renderFamilies } from './views/families.js';
import { render as renderRelatedness } from './views/relatedness.js';
import { render as renderWords } from './views/words.js';
import { render as renderNames } from './views/names.js';
import { render as renderDictionary } from './views/dictionary.js';
import { render as renderTranslator } from './views/translator.js';
import { render as renderContact } from './views/contact.js';
import { render as renderEras } from './views/eras.js';
import { render as renderHistory } from './views/history.js';
import { render as renderMatrix } from './views/matrix.js';
import { render as renderOrigins } from './views/origins.js';
import { render as renderSounds } from './views/sounds.js';
import { render as renderShapes } from './views/shapes.js';
import { render as renderDistances } from './views/distances.js';
import { render as renderScripts } from './views/scripts.js';
import { render as renderPlaces } from './views/places.js';
import { render as renderProfile } from './views/profile.js';
import { render as renderBiography } from './views/biography.js';
import { render as renderArtefacts } from './views/artefacts.js';
import { render as renderInscriptions } from './views/inscriptions.js';
import { render as renderPeople } from './views/people.js';
import { render as renderCalendar } from './views/calendar.js';
import { render as renderTexts } from './views/texts.js';
import { render as renderPhrasebook } from './views/phrasebook.js';
import { render as renderReroll } from './views/reroll.js';
import { render as renderEtymDict } from './views/etymdict.js';
import { render as renderDialects } from './views/dialects.js';
import { render as renderNameMeanings } from './views/name-meanings.js';

/** The views fall into four groups, shown as a first row; a group's views as the second. */
export const GROUPS = ['Maps', 'Languages', 'Families', 'Contact'];

export const TABS = [
    { id: 'history', label: 'Through time', group: 'Maps', render: renderHistory, needs: ['views'] },
    { id: 'map', label: 'Language map', group: 'Maps', render: renderMap, needs: ['shapes', 'atlas'] },
    { id: 'typology', label: 'Typology maps', group: 'Maps', render: renderTypology, needs: ['shapes', 'atlas', 'views', 'earthShapes', 'earth'] },
    { id: 'families', label: 'Families', group: 'Families', render: renderFamilies, needs: ['views'] },
    { id: 'relatedness', label: 'Measured relatedness', group: 'Families', render: renderRelatedness, needs: ['views'] },
    { id: 'distances', label: 'Distance plots', group: 'Families', render: renderDistances, needs: ['views'] },
    { id: 'shapes', label: 'Tree shapes', group: 'Families', render: renderShapes, needs: [] },
    { id: 'etymdict', label: 'Etymological dictionary', group: 'Families', render: renderEtymDict, needs: [] },
    { id: 'words', label: 'Word across the tree', group: 'Languages', render: renderWords, needs: ['views'] },
    { id: 'biography', label: 'Word biography', group: 'Languages', render: renderBiography, needs: [] },
    { id: 'names', label: 'Name forge', group: 'Languages', render: renderNames, needs: [] },
    { id: 'people', label: "People's names", group: 'Languages', render: renderPeople, needs: [] },
    { id: 'calendar', label: 'Calendar & numbers', group: 'Languages', render: renderCalendar, needs: [] },
    { id: 'texts', label: 'Longer texts', group: 'Languages', render: renderTexts, needs: [] },
    { id: 'phrasebook', label: 'Phrasebook', group: 'Languages', render: renderPhrasebook, needs: [] },
    { id: 'reroll', label: 'Reroll preview', group: 'Languages', render: renderReroll, needs: [] },
    { id: 'dialects', label: 'Living dialects', group: 'Languages', render: renderDialects, needs: [] },
    { id: 'dictionary', label: 'Dictionary', group: 'Languages', render: renderDictionary, needs: [] },
    { id: 'translator', label: 'Translator', group: 'Languages', render: renderTranslator, needs: [] },
    { id: 'contact', label: 'Contact web', group: 'Contact', render: renderContact, needs: [] },
    { id: 'matrix', label: 'Contact matrix', group: 'Contact', render: renderMatrix, needs: ['views'] },
    { id: 'origins', label: 'Word origins', group: 'Languages', render: renderOrigins, needs: ['views'] },
    { id: 'sounds', label: 'Sounds', group: 'Languages', render: renderSounds, needs: [] },
    { id: 'scripts', label: 'Scripts', group: 'Languages', render: renderScripts, needs: [] },
    { id: 'places', label: 'Place names', group: 'Languages', render: renderPlaces, needs: [] },
    { id: 'name-meanings', label: 'Name meanings', group: 'Languages', render: renderNameMeanings, needs: [] },
    { id: 'profile', label: 'Profile sheet', group: 'Languages', render: renderProfile, needs: [] },
    { id: 'eras', label: 'Era snapshots', group: 'Maps', render: renderEras, needs: [] },
    { id: 'artefacts', label: 'Artefacts', group: 'Maps', render: renderArtefacts, needs: [] },
    { id: 'inscriptions', label: 'Inscriptions', group: 'Maps', render: renderInscriptions, needs: [] },
];

let app = null;
let host = null;
let current = 'history';
const data = {};
const tabState = {}; // per-tab remembered choices while the window is open
const lastInGroup = {}; // the view last open in each group, for the group buttons

/**
 * The builds were brought up to date (scripts/refresh.js, run by the server
 * after a change): every view reads views.json, the gazetteer and the rest
 * again when next drawn.
 */
export const BUILDS_CHANGED = 'andah:builds-changed';
window.addEventListener(BUILDS_CHANGED, () => { for (const k of Object.keys(data)) delete data[k]; if (host && !host.hidden) draw(); });

export const esc = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/**
 * Colours for the views. The chart's family colours come from eight CSS slots,
 * so fourteen families repeat; a map needs every family distinct. Hues are
 * spread round the wheel in the order of DJ's family registry.
 */
export function familyPalette(doc) {
    const fams = (doc.families || []).filter((f) => f.kind === 'family');
    const out = new Map();
    fams.forEach((f, i) => out.set(f.name, `hsl(${Math.round((i * 360) / fams.length + 12) % 360} 62% 52%)`));
    out.set('Lastnu', 'hsl(0 0% 45%)');
    return out;
}

/** A stable colour for any key (a cognate set, a branch): golden-angle hues. */
export function keyColor(key, sat = 60, light = 52) {
    let h = 0;
    for (const ch of String(key)) h = (h * 31 + ch.charCodeAt(0)) >>> 0;
    return `hsl(${Math.round((h * 137.508) % 360)} ${sat}% ${light}%)`;
}

/** The family a language belongs to, by name, through the registry. */
export function familyIndex(doc, model) {
    const nameByRoot = new Map((doc.families || []).map((f) => [f.rootId, f.name]));
    return (langId) => nameByRoot.get(model.familyRootOf.get(langId)) ?? null;
}

async function load(key) {
    if (data[key]) return data[key];
    const url = {
        shapes: 'data/canon/country-shapes.json', atlas: 'data/canon/people-atlas-languages.json', views: 'data/views.json',
        earthShapes: 'data/canon/earth-shapes.json', earth: 'data/canon/earth-typology.json',
    }[key];
    const res = await fetch(url, { cache: 'no-store' });
    if (!res.ok) throw new Error(key === 'views' ? 'data/views.json is missing: run npm run views.' : `${url} could not be loaded.`);
    data[key] = await res.json();
    return data[key];
}

/** Has the chart changed since views.json was built? Compares a hash of languages.json. */
async function staleness() {
    if (!data.views?.docHash || !crypto?.subtle) return null;
    try {
        const text = await (await fetch('data/languages.json', { cache: 'no-store' })).text();
        const buf = await crypto.subtle.digest('SHA-1', new TextEncoder().encode(text));
        const hex = [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, '0')).join('').slice(0, 12);
        return hex !== data.views.docHash;
    } catch { return null; }
}

export function initViews(appApi) {
    app = appApi;
    host = document.getElementById('views');
    host.addEventListener('click', (e) => {
        const tab = e.target.closest('[data-view-tab]');
        if (tab) { current = tab.getAttribute('data-view-tab'); draw(); return; }
        if (e.target.closest('[data-view-close]')) { closeViews(); return; }
        const go = e.target.closest('[data-focus-lang]');
        if (go) { const id = go.getAttribute('data-focus-lang'); closeViews(); app.focusLanguage(id); }
    });
}

export const isViewsOpen = () => !!host && !host.hidden;
/** Open the Views window, optionally at a view with some of its state set (e.g. { find: languageId }). */
export function openViews(tab, set = null) {
    if (!host) return;
    if (tab) current = tab;
    if (tab && set) Object.assign((tabState[tab] ??= {}), set);
    host.hidden = false;
    draw();
}
export function closeViews() { if (host) host.hidden = true; }

async function draw() {
    const tab = TABS.find((t) => t.id === current) || TABS[0];
    lastInGroup[tab.group] = tab.id;
    host.innerHTML = `<div class="views-window">
      <div class="views-bar">
        <b class="views-title">Views</b>
        ${GROUPS.map((g) => `<button class="views-group${g === tab.group ? ' on' : ''}" data-view-tab="${lastInGroup[g] ?? TABS.find((t) => t.group === g).id}">${esc(g)}</button>`).join('')}
        <span class="views-stamp" id="views-stamp"></span>
        <label class="views-voice" title="The voice ▶ speaks in">voice <select id="views-voice"><option value="low"${voice() === 'low' ? ' selected' : ''}>low</option><option value="high"${voice() === 'high' ? ' selected' : ''}>high</option></select>
          <select id="views-speed" title="How fast ▶ speaks"><option value="normal"${speed() === 'normal' ? ' selected' : ''}>normal</option><option value="slow"${speed() === 'slow' ? ' selected' : ''}>slow</option></select></label>
        <button class="btn btn-icon" data-view-close title="Close (Esc)" aria-label="Close">×</button>
      </div>
      <div class="views-subbar">${TABS.filter((t) => t.group === tab.group).map((t) => `<button class="views-tab${t.id === tab.id ? ' on' : ''}" data-view-tab="${t.id}">${esc(t.label)}</button>`).join('')}</div>
      <div class="views-body" id="views-body"><div class="hint">Loading…</div></div>
    </div>`;
    host.querySelector('#views-voice')?.addEventListener('change', (e) => setVoice(e.target.value));
    host.querySelector('#views-speed')?.addEventListener('change', (e) => setSpeed(e.target.value));
    const body = host.querySelector('#views-body');
    try {
        for (const need of tab.needs) await load(need);
    } catch (err) {
        body.innerHTML = `<div class="views-empty">${esc(err.message)}</div>`;
        return;
    }
    const model = app.getModel();
    const doc = app.getDoc();
    if (!model || !doc) { body.innerHTML = '<div class="views-empty">The chart has not loaded yet.</div>'; return; }
    tabState[tab.id] ??= {};
    try {
        await tab.render(body, {
            model, doc, presentYear: doc.config.presentYear, state: tabState[tab.id],
            shapes: data.shapes, atlas: data.atlas, views: data.views, earthShapes: data.earthShapes, earth: data.earth,
            palette: familyPalette(doc), familyOf: familyIndex(doc, model), saveDoc: (d) => app.saveDoc?.(d),
            rerender: () => draw(),
        });
    } catch (err) {
        body.innerHTML = `<div class="views-empty">This view failed: ${esc(err.message)}</div>`;
        console.error(err);
    }
    if (tab.needs.includes('views') && data.views) {
        const stamp = host.querySelector('#views-stamp');
        const stale = await staleness();
        stamp.textContent = `views built ${data.views.generatedAt.slice(0, 16).replace('T', ' ')}${stale ? ' · the chart has changed since: run npm run views' : ''}`;
        stamp.classList.toggle('warn', !!stale);
    }
}
