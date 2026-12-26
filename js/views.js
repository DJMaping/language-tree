/**
 * The Views window: the whole world's languages at once.
 *
 * The chart and the panel look at one language at a time. These views compare
 * them all: maps of who speaks what and of typological features, a dashboard
 * of the families, relatedness measured from the words, a word across the
 * whole tree, a name forge, a dictionary, the canon's place names in their
 * own languages and scripts, the web of contact, and snapshots of
 * any year. Opened from the top bar (or V) on All views, every view by its
 * group with what it shows; closed with Esc.
 *
 * Views that compare every language read data/views.json, precomputed by
 * `npm run views` because deriving all families takes half a minute; the
 * window says when it was built and warns when the chart has changed since.
 * The name forge and the dictionary derive the one language you pick, live.
 */

import { voice, setVoice, speed, setSpeed, engineChoice, setEngine } from './speech.js';
import { render as renderMap } from './views/map.js';
import { render as renderCountry } from './views/countries.js';
import { render as renderCompare } from './views/compare.js';
import { render as renderTypology } from './views/typology.js';
import { render as renderFamilies } from './views/families.js';
import { render as renderRelatedness } from './views/relatedness.js';
import { render as renderWords } from './views/words.js';
import { render as renderNames } from './views/names.js';
import { render as renderDictionary } from './views/dictionary.js';
import { render as renderWordbook } from './views/wordbook.js';
import { render as renderNamegen } from './views/namegen.js';
import { render as renderTranslator } from './views/translator.js';
import { render as renderContact } from './views/contact.js';
import { render as renderEras } from './views/eras.js';
import { render as renderHistory } from './views/history.js';
import { render as renderMatrix } from './views/matrix.js';
import { render as renderIntelligibility } from './views/intelligibility.js';
import { render as renderPidgins } from './views/pidgins.js';
import { render as renderCreoles } from './views/creoles.js';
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
import { render as renderSlang } from './views/slang.js';
import { render as renderProtoTexts } from './views/proto-texts.js';
import { render as renderProverbs } from './views/proverbs.js';
import { render as renderPoems } from './views/poems.js';
import { render as renderPeople } from './views/people.js';
import { render as renderCalendar } from './views/calendar.js';
import { render as renderTexts } from './views/texts.js';
import { render as renderPhrasebook } from './views/phrasebook.js';
import { render as renderSongs } from './views/songs.js';
import { render as renderReroll } from './views/reroll.js';
import { render as renderEtymDict } from './views/etymdict.js';
import { render as renderDialects } from './views/dialects.js';
import { render as renderNameMeanings } from './views/name-meanings.js';
import { render as renderSigns } from './views/signs.js';
import { render as renderDrift } from './views/drift.js';
import { render as renderSpread } from './views/spread.js';
import { render as renderLingua } from './views/lingua.js';
import { render as renderBilingual } from './views/bilingual.js';
import { render as renderRulers } from './views/rulers.js';
import { render as renderGradients } from './views/gradients.js';
import { render as renderRefuges } from './views/refuges.js';
import { render as renderMigrations } from './views/migrations.js';
import { render as renderLiturgical } from './views/liturgical.js';
import { render as renderPlaceLayers } from './views/placelayers.js';
import { render as renderAcademies } from './views/academies.js';
import { render as renderCourt } from './views/court.js';
import { render as renderQuarters } from './views/quarters.js';
import { render as renderClimate } from './views/climate.js';
import { render as renderLessons } from './views/lessons.js';
import { render as renderGuess } from './views/guess.js';
import { render as renderKinship } from './views/kinship.js';
import { render as renderDeadLoans } from './views/deadloans.js';
import { render as renderMisreadings } from './views/misreadings.js';

/**
 * The views by what they are for (DJ, 31 Oct 2026: "there's so many pages and
 * little places everywhere, but it's no longer organized"): the world on maps,
 * the families, the contact between them, one language at a time, its words
 * and names, and its texts and writing. A group's views are its second row;
 * "All views" is a page of every view with what it shows, to find one by.
 */
export const GROUPS = ['Maps', 'Families', 'Contact', 'One language', 'Words & names', 'Texts & writing'];
/** What each group is for, on the All views page. */
const GROUP_ABOUT = {
    Maps: 'The whole world on the map, in 1765 or any year.',
    Families: 'The families side by side, and how their languages are related.',
    Contact: 'Which languages took words from which.',
    'One language': 'Everything about the language you choose, from its sounds to its dialects.',
    'Words & names': 'Names for people and places, and the calendar, made from a language\u2019s own words.',
    'Texts & writing': 'Translating, longer texts and phrasebooks, and the scripts they are written in.',
};

export const TABS = [
    { id: 'history', label: 'Through time', group: 'Maps', render: renderHistory, needs: ['views'], about: 'What people spoke, century by century from the history simulation, and who ruled, from DJ\u2019s yearly civilisation maps.' },
    { id: 'country', label: 'Countries', group: 'Maps', render: renderCountry, needs: ['shapes', 'atlas', 'views'], about: 'A page for each country: who speaks what, words to hear, cities, money, neighbours and history.' },
    { id: 'map', label: 'Language map', group: 'Maps', render: renderMap, needs: ['shapes', 'atlas'], about: 'Who speaks what in each country in 1765, and its chief cities in its own language.' },
    { id: 'typology', label: 'Typology maps', group: 'Maps', render: renderTypology, needs: ['shapes', 'atlas', 'views', 'earthShapes', 'earth', 'measures', 'earthMeasures'], about: 'Word order, cases, tone, number bases, colour words, speech speed, kinship and more across Andah, with Earth beneath on the same scale.' },
    { id: 'climate', label: 'Sounds and climate', group: 'Maps', render: renderClimate, needs: ['shapes', 'atlas', 'views', 'measures'], about: 'Whether hot, dry and cold lands sound different, as some claim of Earth.' },
    { id: 'drift', label: 'How different are they', group: 'Maps', render: renderDrift, needs: ['shapes', 'atlas', 'views'], about: 'Each living language coloured by how far its basic words and sounds have drifted from its mother or its proto-language, ranked, beside Earth\u2019s rates.' },
{ id: 'bilingual', label: 'Bilingual zones', group: 'Maps', render: renderBilingual, needs: [], about: 'Where people spoke two languages, century by century from 3000 BFA, from the history simulation.' },
    { id: 'lingua', label: 'Lingua francas', group: 'Maps', render: renderLingua, needs: [], about: 'The language strangers spoke to each other in, century by century from 3000 BFA to Lastnu.' },
{ id: 'rulers', label: 'Rulers and ruled', group: 'Maps', render: renderRulers, needs: [], about: 'What the people spoke against what their rulers spoke, and where the borders of rule and of speech disagree, century by century.' },
    { id: 'gradients', label: 'Dialect gradients', group: 'Maps', render: renderGradients, needs: [], about: 'Each people\u2019s speech as a colour from place to place, century by century: dialect chains blend, standards are flat, language edges are lines.' },
    { id: 'refuges', label: 'Refuges', group: 'Maps', render: renderRefuges, needs: [], about: 'Places that kept their language for five hundred years while the land around them changed, and the ground they hold.' },
    { id: 'migrations', label: 'Migration arrows', group: 'Maps', render: renderMigrations, needs: [], about: 'Where each family\u2019s speakers moved, century by century, and which lands they reached by sea.' },
    { id: 'liturgical', label: 'Liturgical languages', group: 'Maps', render: renderLiturgical, needs: ['shapes', 'atlas'], about: 'Each country by the holy language of its faith, and whether that is its people\u2019s own old tongue, a related one or a foreign one.' },
    { id: 'placelayers', label: 'Place-name layers', group: 'Words & names', render: renderPlaceLayers, needs: ['shapes'], about: 'Every town\u2019s 1765 name and where it came from: its own language, an older people it was taken over from, or a ghost from a language now lost.' },
    { id: 'eras', label: 'Era snapshots', group: 'Maps', render: renderEras, needs: [], about: 'The languages and families of any year, and a few of their words as they then stood.' },
    { id: 'families', label: 'Families', group: 'Families', render: renderFamilies, needs: ['views'], about: 'Every family side by side: speakers, languages living and dead, and its character.' },
    { id: 'compare', label: 'Compare two', group: 'Families', render: renderCompare, needs: ['views'], about: 'Any two languages side by side: when they parted, what they still share, grammar, sounds and words.' },
    { id: 'relatedness', label: 'Measured relatedness', group: 'Families', render: renderRelatedness, needs: ['views'], about: 'What the words say about who is related to whom, beside the tree as drawn.' },
    { id: 'distances', label: 'Distance plots', group: 'Families', render: renderDistances, needs: ['views'], about: 'The languages placed by how alike their words are, and the network of their splits.' },
    { id: 'shapes', label: 'Tree shapes', group: 'Families', render: renderShapes, needs: [], about: 'A family drawn as a radial tree, a sunburst and a treemap of its speakers.' },
    { id: 'words', label: 'Word across the tree', group: 'Families', render: renderWords, needs: ['views'], about: 'One meaning in every language, coloured by the word each descends from.' },
    { id: 'etymdict', label: 'Etymological dictionary', group: 'Families', render: renderEtymDict, needs: [], about: 'Each root of a proto-language and what it became in every daughter, with the sound laws.' },
    { id: 'contact', label: 'Contact web', group: 'Contact', render: renderContact, needs: [], about: 'Every borrowing, substrate, superstrate and creole parent, drawn on a circle.' },
    { id: 'matrix', label: 'Contact matrix', group: 'Contact', render: renderMatrix, needs: ['views'], about: 'Every borrower against every donor, by how much basic vocabulary passed between them.' },
    { id: 'intelligibility', label: 'Understanding', group: 'Contact', render: renderIntelligibility, needs: [], about: 'How well a speaker of one living language could follow another, in each direction.' },
    { id: 'quarters', label: 'Foreign quarters', group: 'Contact', render: renderQuarters, needs: ['shapes'], about: 'Which peoples kept a street of their own in whose harbours, century by century, and how they speak there.' },
    { id: 'pidgins', label: 'Trade pidgins', group: 'Contact', render: renderPidgins, needs: [], about: 'Proposed simple mixed languages at busy ports before Lastnu: who spoke them, their words and sentences.' },
    { id: 'creoles', label: 'Creoles', group: 'Contact', render: renderCreoles, needs: [], about: 'Proposed creoles on colonial coasts and their two parents: the colonisers\u2019 language that gave most words, and the local one that gave the rest.' },
    { id: 'origins', label: 'Word origins', group: 'Contact', render: renderOrigins, needs: ['views'], about: 'One language\u2019s vocabulary through time: its inherited words and each layer of loans.' },
    { id: 'profile', label: 'Profile sheet', group: 'One language', render: renderProfile, needs: [], about: 'A printable page: speakers, countries, script, sounds, grammar and its commonest words.' },
    { id: 'dictionary', label: 'Dictionary', group: 'One language', render: renderDictionary, needs: [], about: 'The whole dictionary, searchable, printable, in the language\u2019s letters and script.' },
    { id: 'sounds', label: 'Sounds', group: 'One language', render: renderSounds, needs: [], about: 'Its consonants and vowels as the IPA charts lay them out, and the sound changes behind them.' },
    { id: 'biography', label: 'Word biography', group: 'One language', render: renderBiography, needs: [], about: 'One word on the language\u2019s line, every sound change dated, in each age\u2019s script.' },
    { id: 'dialects', label: 'Living dialects', group: 'One language', render: renderDialects, needs: ['views'], about: 'The language across its country\u2019s towns, the lines between its dialects, and how its colonies overseas speak it.' },
    { id: 'reroll', label: 'Reroll preview', group: 'One language', render: renderReroll, needs: [], about: 'The language beside its next few rolls of sounds, to keep the one that sounds best.' },
    { id: 'names', label: 'Name forge', group: 'Words & names', render: renderNames, needs: [], about: 'Place and personal names coined in a language\u2019s own sounds, for worldbuilding.' },
    { id: 'namegen', label: 'Name generator', group: 'Words & names', render: renderNamegen, needs: [], about: 'People\u2019s, town and river names for any language in any year of its line, with what each means, its script and a voice, and a button to copy the list.' },
    { id: 'wordbook', label: 'Pocket dictionary', group: 'Words & names', render: renderWordbook, needs: [], about: 'A language\u2019s thousand commonest words, both ways, in its own letter order, with script, IPA, origin and irregular forms, ready to print.' },
    { id: 'people', label: "People's names", group: 'Words & names', render: renderPeople, needs: [], about: 'Given and family names by the family\u2019s customs, with what they mean, or a whole squad.' },
    { id: 'spread', label: 'Spread of words', group: 'Words & names', render: renderSpread, needs: ['shapes', 'atlas', 'wordspread'], about: 'One meaning (tea, sugar, paper, gun\u2026) on the map by year: who has the word, from whom, and when, with the form in each.' },
    { id: 'places', label: 'Place names', group: 'Words & names', render: renderPlaces, needs: [], about: 'Every canon city read in its country\u2019s languages and written in their scripts.' },
    { id: 'name-meanings', label: 'Name meanings', group: 'Words & names', render: renderNameMeanings, needs: [], about: 'A country\u2019s canon town names split into a language\u2019s words of place, with wiki lines.' },
    { id: 'calendar', label: 'Calendar & numbers', group: 'Words & names', render: renderCalendar, needs: [], about: 'Months, days, dates and any number, said and written in the language.' },
    { id: 'slang', label: 'Slang & oaths', group: 'Words & names', render: renderSlang, needs: ['shapes', 'atlas'], about: 'What a language swears and talks slang with, in its own words: oaths, insults, minced oaths and street words, placed by Earth\u2019s swearing cultures.' },
    { id: 'court', label: 'Court and street', group: 'One language', render: renderCourt, needs: ['shapes', 'atlas'], about: 'How a language\u2019s ruler is spoken to and of, and the same language said in a hurry.' },
    { id: 'kinship', label: 'Kinship', group: 'Words & names', render: renderKinship, needs: ['measures'], about: 'What a people calls its uncles, aunts and cousins, and which of Earth\u2019s six kinship systems that makes.' },
    { id: 'deadloans', label: 'Words from dead languages', group: 'Words & names', render: renderDeadLoans, needs: ['deadloans'], about: 'For each language no one speaks any more, the words living languages still have from it.' },
    { id: 'academies', label: 'Language academies', group: 'Words & names', render: renderAcademies, needs: [], about: 'Who guards each standard language and since when, the foreign words they would replace, and with what.' },
    { id: 'translator', label: 'Translator', group: 'Texts & writing', render: renderTranslator, needs: [], about: 'English into any language, in its own words, order and script, and read back again.' },
    { id: 'texts', label: 'Longer texts', group: 'Texts & writing', render: renderTexts, needs: [], about: 'A news report, a letter, a folk tale or your own English, printed as a page in the script.' },
    { id: 'guess', label: 'Guess the language', group: 'One language', render: renderGuess, needs: ['shapes', 'atlas', 'views'], about: 'A game: hear and read a few words, then name the language or find it on the map.' },
    { id: 'lessons', label: 'Lessons', group: 'Texts & writing', render: renderLessons, needs: [], about: 'Learn any language in eight short lessons, with questions.' },
    { id: 'phrasebook', label: 'Phrasebook', group: 'Texts & writing', render: renderPhrasebook, needs: [], about: 'A traveller\u2019s phrasebook of any language, with the numbers, ready to print.' },
    { id: 'songs', label: 'Songs', group: 'Texts & writing', render: renderSongs, needs: [], about: 'Your English lyrics translated and sung by the AI voice, to a tune made for the words, over a band.' },
    { id: 'scripts', label: 'Scripts', group: 'Texts & writing', render: renderScripts, needs: [], about: 'The writing systems as a tree over time: each stage\u2019s signs and where they came from.' },
    { id: 'inscriptions', label: 'Inscriptions', group: 'Texts & writing', render: renderInscriptions, needs: [], about: 'A sentence as a people would have set it down in a given year, in that year\u2019s script.' },
    { id: 'proto-texts', label: 'Ancient texts', group: 'Texts & writing', render: renderProtoTexts, needs: [], about: 'A pot or stone text in a proto-language, then in each living daughter, with what became of each word.' },
    { id: 'proverbs', label: 'Proverbs', group: 'Texts & writing', render: renderProverbs, needs: [], about: 'A language\u2019s sayings, built on the frames Earth\u2019s proverbs share and filled with its own land, beasts, crops and faith, with gloss and meaning.' },
    { id: 'misreadings', label: 'Famous mistranslations', group: 'Texts & writing', render: renderMisreadings, needs: [], about: 'Treaties and slogans that turned on one word with two meanings, from the languages as they stood that year.' },
    { id: 'poems', label: 'Old poems', group: 'Texts & writing', render: renderPoems, needs: [], about: 'A short verse in an old language, in the form its sounds give it (tone, length, alliteration, counted syllables, rhyme or parallel couplets), scanned.' },
    { id: 'signs', label: 'Sign languages', group: 'Texts & writing', render: renderSigns, needs: [], about: 'Lastnu Sign and the national sign languages: signs as hand diagrams, fingerspelling from each script, school lineages and forty meanings compared.' },
    { id: 'artefacts', label: 'Artefacts', group: 'Texts & writing', render: renderArtefacts, needs: [], about: 'A country\u2019s banknote, coin, stamp, passport and street sign in its own language.' },
];

/**
 * The views that show one language at a time share the one you chose: pick
 * Arten in the Dictionary and the Translator, the Phrasebook and the rest open
 * on Arten too, where it is spoken today (each view's own first pick stands
 * until a language is chosen).
 */
const SHARES_LANG = new Set(['profile', 'dictionary', 'biography', 'dialects', 'reroll', 'names', 'namegen', 'wordbook', 'people', 'name-meanings', 'calendar', 'translator', 'texts', 'phrasebook', 'inscriptions', 'slang', 'origins', 'proverbs', 'kinship', 'court', 'lessons']);
let sharedLang = null;

let app = null;
let host = null;
let current = 'home';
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
        wordspread: 'data/sim/word-spread.json', measures: 'data/sim/measures/languages.json', deadloans: 'data/sim/measures/dead-loans.json', earthMeasures: 'data/canon/earth-measures.json',
    }[key];
    const res = await fetch(url, { cache: 'no-store' });
    if (!res.ok) throw new Error(key === 'views' ? 'data/views.json is missing: run npm run views.' : key === 'wordspread' ? 'data/sim/word-spread.json is missing: run node scripts/build-word-spread.js.' : key === 'measures' || key === 'deadloans' ? `${url} is missing: run andah-engine measures.` : `${url} could not be loaded.`);
    data[key] = await res.json();
    return data[key];
}

/** Has the chart changed since views.json was built? Compares a hash of languages.json. */
async function staleness() {
    if (!data.views?.docHash || !crypto?.subtle) return null;
    try {
        const text = await (await fetch('data/languages.json', { cache: 'no-store' })).text();
        const buf = await crypto.subtle.digest('SHA-1', new TextEncoder().encode(text.replace(/\r/g, '')));
        const hex = [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, '0')).join('').slice(0, 12);
        return hex !== data.views.docHash;
    } catch { return null; }
}

/**
 * A view's remembered choices. For a view of one language its `lang` is the
 * language chosen in any of them: a choice made in a view (a change, not the
 * view's own first pick) becomes everyone's, and a view opens on it where the
 * language is spoken today.
 */
function stateOf(tab) {
    const st = (tabState[tab.id] ??= {});
    if (!SHARES_LANG.has(tab.id)) return st;
    if (!Object.getOwnPropertyDescriptor(st, 'lang')?.get) {
        let own = st.lang ?? null;
        Object.defineProperty(st, 'lang', {
            enumerable: true, configurable: true,
            get: () => own,
            set: (v) => { const was = own; own = v; if (was != null && v != null && v !== was) sharedLang = v; },
        });
    }
    const model = app?.getModel?.();
    const l = sharedLang && model?.byId.get(sharedLang);
    if (l && l.died == null && st.lang !== sharedLang) { const keep = sharedLang; st.lang = keep; sharedLang = keep; }
    return st;
}

export function initViews(appApi) {
    app = appApi;
    host = document.getElementById('views');
    host.addEventListener('click', (e) => {
        const tab = e.target.closest('[data-view-tab]');
        if (tab) { current = tab.getAttribute('data-view-tab'); remember(); draw(); return; }
        const to = e.target.closest('[data-lang-view]')?.getAttribute('data-lang-view');
        if (to) { const id = langOf(current); openViews(to, id ? (to === 'sounds' ? { a: id } : { lang: id }) : null); return; }
        if (e.target.closest('[data-lang-chart]')) { const id = langOf(current); closeViews(); if (id) app.focusLanguage(id); return; }
        if (e.target.closest('[data-view-back]')) { window.history.back(); return; }
        if (e.target.closest('[data-view-close]')) { closeViews(); return; }
        const go = e.target.closest('[data-focus-lang]');
        if (go) { const id = go.getAttribute('data-focus-lang'); closeViews(); app.focusLanguage(id); }
    });
    // Back and forward (the browser's, a phone's gesture, or the ← in the bar)
    // walk the views visited, out to the chart and in again.
    window.addEventListener('popstate', () => {
        const at = parseHash(location.hash);
        if (!at) { host.hidden = true; return; }
        apply(at.tab, at.set);
        host.hidden = false;
        draw();
    });
}

/**
 * A view's address, #views/<tab>?key=value&...: the keys are the view's own
 * state, numbers and booleans read as such. null for any other address.
 */
export function parseHash(hash) {
    const m = /^#views\/([\w-]+)(?:\?(.*))?$/.exec(hash);
    if (!m) return null;
    const set = {};
    for (const [k, v] of new URLSearchParams(m[2] || '')) set[k] = /^-?\d+$/.test(v) ? +v : v === 'true' ? true : v === 'false' ? false : v;
    return { tab: m[1], set };
}

function apply(tab, set) {
    if (tab) current = tab;
    if (tab && set) Object.assign((tabState[tab] ??= {}), set);
    if (set?.lang && SHARES_LANG.has(tab)) sharedLang = set.lang;
}

/** How many steps into the views this browser history entry is; 0 is the chart. */
const depth = () => window.history.state?.views ?? 0;

/** Add the view now showing to the browser's history. */
function remember() {
    const lang = SHARES_LANG.has(current) ? sharedLang ?? tabState[current]?.lang : null;
    const country = current === 'country' ? tabState.country?.country : null;
    const sounded = current === 'sounds' ? tabState.sounds?.a : null;
    const query = sounded ? `?a=${encodeURIComponent(sounded)}` : lang ? `?lang=${encodeURIComponent(lang)}` : country != null ? `?country=${encodeURIComponent(country)}` : '';
    const url = `#views/${current}${query}`;
    if (location.hash !== url) window.history.pushState({ views: depth() + 1 }, '', url);
}

export const isViewsOpen = () => !!host && !host.hidden;
/** Open the Views window, optionally at a view with some of its state set (e.g. { find: languageId }). */
export function openViews(tab, set = null) {
    if (!host) return;
    apply(tab, set);
    host.hidden = false;
    remember();
    draw();
}
export function closeViews() {
    if (!host || host.hidden) return;
    host.hidden = true;
    // a new step, so Back returns to the view just left
    if (parseHash(location.hash)) window.history.pushState(null, '', location.pathname + location.search);
}

/** The views opened last, newest first (kept in this browser). */
const RECENT_KEY = 'andah-recent-views', RECENT_MAX = 4;
function recentViews() {
    try { return JSON.parse(localStorage.getItem(RECENT_KEY) || '[]').map((id) => TABS.find((t) => t.id === id)).filter(Boolean); } catch { return []; }
}
function noteRecent(id) {
    try { localStorage.setItem(RECENT_KEY, JSON.stringify([id, ...recentViews().map((t) => t.id).filter((x) => x !== id)].slice(0, RECENT_MAX))); } catch { /* private window: no memory of it */ }
}

/** The views of one language offered at the foot of each other one, so it can be followed across groups. */
const LANG_LINKS = [['profile', 'Profile'], ['dictionary', 'Dictionary'], ['sounds', 'Sounds'], ['biography', 'Word history'], ['translator', 'Translator'], ['phrasebook', 'Phrasebook'], ['lessons', 'Lessons'], ['people', 'People\u2019s names'], ['proverbs', 'Proverbs'], ['dialects', 'Dialects']];
const langOf = (tab) => (tab === 'sounds' ? tabState.sounds?.a : tabState[tab]?.lang);
const langStrip = (tab) => (SHARES_LANG.has(tab) || tab === 'sounds'
    ? `<div class="views-langbar"><span class="hint">Same language:</span>${LANG_LINKS.filter(([id]) => id !== tab).map(([id, label]) => `<button class="views-tab" data-lang-view="${id}">${esc(label)}</button>`).join('')}<button class="views-tab" data-lang-chart>Show on chart</button></div>`
    : '');

/** The All views page: every group with what it is for, and each view with what it shows. */
function renderHome(body) {
    const st = (tabState.home ??= {});
    const q = (st.q || '').trim().toLowerCase();
    const hit = (t) => !q || `${t.label} ${t.about} ${t.group}`.toLowerCase().includes(q);
    const groups = GROUPS.map((g) => [g, TABS.filter((t) => t.group === g && hit(t))]).filter(([, ts]) => ts.length);
    const card = (t) => `<button class="views-card" data-view-tab="${t.id}"><b>${esc(t.label)}</b><span>${esc(t.about || '')}</span></button>`;
    const recent = q ? [] : recentViews();
    body.innerHTML = `<div class="views-home">
      <div class="views-home-find"><input id="vh-find" type="search" placeholder="Find a view: map, names, dictionary, script…" value="${esc(st.q || '')}" aria-label="Find a view"></div>
      ${recent.length ? `<section class="views-home-group"><h3>Recently used</h3><div class="views-recent">${recent.map((t) => `<button class="btn" data-view-tab="${t.id}">${esc(t.label)}</button>`).join('')}</div></section>` : ''}
      ${groups.length ? groups.map(([g, ts]) => `<section class="views-home-group">
        <h3>${esc(g)} <span class="hint">${esc(GROUP_ABOUT[g] || '')}</span></h3>
        <div class="views-home-cards">${ts.map(card).join('')}</div>
      </section>`).join('') : '<div class="views-empty">No view matches that.</div>'}
    </div>`;
    const find = body.querySelector('#vh-find');
    find.addEventListener('input', () => { st.q = find.value; const at = find.selectionStart; renderHome(body); const f = body.querySelector('#vh-find'); f.focus(); f.setSelectionRange(at, at); });
    find.addEventListener('keydown', (e) => { if (e.key === 'Enter') { const first = body.querySelector('.views-card'); if (first) first.click(); } });
    // not on a touch screen, where focusing raises the keyboard over the page
    if (!q && !window.matchMedia('(pointer: coarse)').matches) setTimeout(() => find.focus(), 0);
}

const backButton = () => (depth() > 1 ? '<button class="btn btn-icon" data-view-back title="Back to the view before" aria-label="Back">←</button>' : '');

async function draw() {
    if (current === 'home') {
        host.innerHTML = `<div class="views-window">
      <div class="views-bar">
        ${backButton()}<b class="views-title">Views</b>
        <button class="views-group on" data-view-tab="home">All views</button>
        ${GROUPS.map((g) => `<button class="views-group" data-view-tab="${lastInGroup[g] ?? TABS.find((t) => t.group === g).id}">${esc(g)}</button>`).join('')}
        <span class="views-stamp"></span>
        <button class="btn btn-icon" data-view-close title="Close (Esc)" aria-label="Close">×</button>
      </div>
      <div class="views-body" id="views-body"></div>
    </div>`;
        renderHome(host.querySelector('#views-body'));
        return;
    }
    const tab = TABS.find((t) => t.id === current) || TABS[0];
    lastInGroup[tab.group] = tab.id;
    noteRecent(tab.id);
    host.innerHTML = `<div class="views-window">
      <div class="views-bar">
        ${backButton()}<b class="views-title">Views</b>
        <button class="views-group" data-view-tab="home" title="Every view, with what it shows">All views</button>
        ${GROUPS.map((g) => `<button class="views-group${g === tab.group ? ' on' : ''}" data-view-tab="${lastInGroup[g] ?? TABS.find((t) => t.group === g).id}">${esc(g)}</button>`).join('')}
        <span class="views-stamp" id="views-stamp"></span>
        <label class="views-voice" title="The voice ▶ speaks in">voice <select id="views-voice"><option value="low"${voice() === 'low' ? ' selected' : ''}>low</option><option value="high"${voice() === 'high' ? ' selected' : ''}>high</option></select>
          <select id="views-engine" title="Which voice ▶ speaks in: the AI voice (where it is set up), each language with speakers of its own or one voice for all, or the classic built-in one"><option value="ai"${engineChoice() === 'ai' ? ' selected' : ''}>AI</option><option value="ai-one"${engineChoice() === 'ai-one' ? ' selected' : ''}>AI, one voice</option><option value="classic"${engineChoice() === 'classic' ? ' selected' : ''}>classic</option></select>
          <select id="views-speed" title="How fast ▶ speaks"><option value="normal"${speed() === 'normal' ? ' selected' : ''}>normal</option><option value="slow"${speed() === 'slow' ? ' selected' : ''}>slow</option></select></label>
        <button class="btn btn-icon" data-view-close title="Close (Esc)" aria-label="Close">×</button>
      </div>
      <div class="views-subbar">${TABS.filter((t) => t.group === tab.group).map((t) => `<button class="views-tab${t.id === tab.id ? ' on' : ''}" data-view-tab="${t.id}">${esc(t.label)}</button>`).join('')}</div>
      <div class="views-body" id="views-body"><div class="hint">Loading…</div></div>
      ${langStrip(tab.id)}
    </div>`;
    host.querySelector('#views-voice')?.addEventListener('change', (e) => setVoice(e.target.value));
    host.querySelector('#views-speed')?.addEventListener('change', (e) => setSpeed(e.target.value));
    host.querySelector('#views-engine')?.addEventListener('change', (e) => setEngine(e.target.value));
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
    const state = stateOf(tab);
    try {
        await tab.render(body, {
            model, doc, presentYear: doc.config.presentYear, state,
            shapes: data.shapes, atlas: data.atlas, views: data.views, earthShapes: data.earthShapes, earth: data.earth, wordspread: data.wordspread, measures: data.measures, deadloans: data.deadloans, earthMeasures: data.earthMeasures,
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
