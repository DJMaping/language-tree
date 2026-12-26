# CLAUDE.md

This file guides Claude Code when working in this repository.

## What this is

A standalone local visualizer/editor for **DJ's Andah conlang family trees over
time** — a vertical timeline (oldest at top, Andah years, negatives before the
epoch) drawing languages as boxes: stages chain straight down one column
(Proto-X → Old X → Modern X), daughters branch sideways, creole second parents
and borrowing arrows are dashed overlays. Vanilla HTML/CSS/JS + SVG with a
**zero-dependency** Node server. It is deliberately **not** part of the
andah_games website repo (sibling folder), and must stay dependency-free.

## Run / verify

```bash
npm start            # dev server on http://localhost:4177 (plain, stays running)
npm run validate     # schema-check data/languages.json — RUN THIS AFTER EVERY HAND-EDIT
npm test             # zero-dep unit tests for validate.js + model.js (vitality, structure)
```

DJ launches it via **start.bat** → `scripts/hidden-launch.vbs` runs
`node server.js --open --auto-exit` with no console: `--open` prefers an
Edge/Chrome `--app=` window (desktop-app feel), `--auto-exit` shuts the server
down ~45s after the last SSE client (i.e. the window) disappears. `npm start`
has neither flag, so it behaves like a normal dev server.

If port 4177 is busy the app is already running (the server exits politely).
API for programmatic checks: `GET /api/data` → `{rev, doc}`, `PUT /api/data`
with `{baseRev, doc}` (409 on stale rev, 400 with `{errors:[{path,message}]}`),
`GET /api/version`, `GET /api/events` (SSE; fires on external file edits),
`POST /api/open-polyglot {id}` → `{ok:true}` or `{error}` (launches PolyGlot).
The Scripts window's own calls: `POST /api/scripts/own` (DJ's drawn signs, marks, numerals and picked hands into `data/scripts-own.json`, then `scripts/patch-own.js` or, when a drawing is carried down, the full build and `lock-scripts.js --keep --only`, then the fonts) and `GET`/`PUT /api/scripts/vetoes` (the script history's struck switches, then `build-script-history.js`; 409 `noMap` where no religion map is).

## File map

| Path | Purpose |
|---|---|
| `data/languages.json` | **The single source of truth.** Everything else renders it. |
| `server.js` | Static + versioned data API + atomic writes + rolling backups + SSE watch + `/api/open-polyglot`. Zero-dep — keep it that way. |
| `js/validate.js` | Shared schema validation (browser + server + CLI all import it). |
| `js/model.js` | Indexes over the doc (children, stage chains, family colors) + `lineageOf`/`siblingsOf` (highlight + keyboard nav) + `borrowingById`/`eventById`. |
| `js/layout.js` | Column layout: chains share a column, branch subtrees pack rightward; a `collapsed` Set folds subtrees and yields `hiddenCounts` for the +N badges. |
| `js/view.js` | SVG renderer (semantic zoom). Also draws the interaction overlays, borrowing kinds, timeline events, collapse badges, lineage-highlight/scrub classes. Typed `selected` ({type,id}). |
| `js/axis.js` | Adaptive year ticks (century → decade → year by zoom) + the draggable year-scrubber chip. |
| `js/main.js` | State owner + all gestures, context menus, typed selection, undo/redo, collapse, scrub, keyboard nav, search/export/polyglot wiring, save/reload/SSE flow. |
| `js/menu.js` | Generic context-menu component (`showMenu`/`closeMenu`). |
| `js/search.js` | Ctrl+K language finder overlay (jumps via `focusLanguage`). |
| `js/export.js` | PNG/SVG image export (re-renders the tree into a standalone, self-styled SVG). |
| `js/panel.js` / `js/forms.js` | Stateless detail panel / `<dialog>` edit forms (languages, borrowings-with-kind, events, settings). |
| `start.bat` + `scripts/hidden-launch.vbs` | Invisible-server launcher for the app-window experience. |
| `docs/schema.md` | Canonical schema reference. |
| `js/engine/lexicon/semantics.js` | Attested semantic-shift paths (metaphor, metonymy, broadening, narrowing, pejoration, amelioration, bleaching). Constrains replacement's neighbour strategy and produces false friends. Every path carries a real example — **an unattested path is a fabrication and does not belong in the table.** |
| `js/engine/morphology/analogy.js` | Analogical levelling: stem levelling, class absorption, syncretism extension. The accelerator that gives morphological erosion a fast tail. Frequency is the only thing that resists. |
| `js/engine/morphology/grammaticalisation.js` | Content word → bound morpheme along attested clines, plus outright category loss. The only mechanism that can give a daughter a category its proto lacked. |
| `js/engine/phonology/tidy.js` | The counter-pressure that runs alongside the ruleset: neutralises contrasts with no functional load, caps the vowel cross-product, collapses impossible triple segments, and reduces over-long high-frequency words. A sound only the wider vocabulary has, in 0.2% of the words or fewer, becomes the nearest sound of the older words (`planStrays`): those strays had put a third of the living languages at 34 consonants or more. Functional load is measured in **minimal pairs, not token counts** — a segment occurring twice is not marginal if those two words are "you (pl)" and "five". Paradigm cells are excluded from reduction: morphology erodes through the ruleset, not here. |
| `scripts/lang-correspond.js` | The comparative method, run blind. Throws away the derivation histories, aligns cognates from surface forms alone, and prints the sound-correspondence table a linguist would build — then scores whether the family is reconstructible at all. Reconstructs against the compared languages' **most recent common ancestor**, and conditions each correspondence on its environment; without both, the numbers are meaningless. Validated on a 200-year split, which must score near-perfect (it gives 91.9%). |
| `js/engine/contact-time.js`, `js/engine/lexicon/settle.js` | **Borrowing over generations** (DJ, 22 Dec 2026): when each loan of a contact arrives (a curve over 300 years for a superstrate, 250 for trade, nouns first; a contact that outlasts a language goes on lending to its next stage), loans too like the native word dropped (`dropTwins`), and, 30 to 180 years after a loan arrives, which of two rival words stays, narrows or becomes formal, fashionable or rustic (`settled` on the entry). Rust ports `engine/src/contact/time.rs`, `engine/src/lexicon/settle.rs`. |
| `js/engine/lexicon/therapy.js` | Repair of homonymic clash (Gilliéron's gat/cattus). Decides which collisions a language will not tolerate — closed classes above all — and rebuilds the rarer member as a compound. Without it, 87% of languages had two closed-class meanings on one form and 10% had two homophonous pronouns. Not every clash is repaired, and modelling that is the point. |
| `scripts/lang-scorecard.js` | `npm run scorecard`: the table every review gate looks at. Every family over its living leaves against Earth bands: vowelless words, homophony, irregular words (read off the derivations), blind regularity, inventories on one ruler, the marked-series ratchet, frozen living parents. `--save`/`--compare` for before/after. Counting lives in `scripts/measures.js` so both sides of a comparison use one ruler. |
| `scripts/lang-pin.js` | `npm run pin -- <root>`: pin an approved family (frozen evidence names + pinned sound changes) to `data/lang/<root>.lang.json`, listed in `data/lang/index.json`; `--unpin`, `--check`. A pinned family survives renames, new boxes and drags (which only re-time). Unpinned families regenerate freely. |
| `scripts/check-generated-quiet.js` | Proof that generated languages (old dialects, colonial daughters; not the drafted `made-up` ones) change no other language: derives the chart with and without them (temporary copies, `ANDAH_CHART`, cache off with `ANDAH_NO_CACHE=1`, both honoured by `scripts/world.js` and the Rust world) and compares every other state at its birth, midway and end. `--colonies` (default, the included branch proposals) or `--dialects` (both sides read without the dialects' relics and map contact, which are meant to reach their neighbours); `--fam`/`--all`. The rule is `ownKids` in project.js: a generated daughter neither ends her mother's life nor takes her out of the living leaves. Minutes per family. |
| `data/lang/` | Pin files, one per pinned family, plus `index.json`. Written only by `lang-pin.js`. |
| `js/views.js` + `js/views/*.js` | The **Views window** (top-bar Views, or V; Esc closes): fifty-seven views in six groups by what they are for (Maps, Families, Contact, One language, Words and names, Texts and writing; `GROUPS` and `TABS`, each view with an `about` line), opening on **All views**, a page of every view with what it shows and a box to find one. The views of one language share the language chosen in any of them (`SHARES_LANG`), where it is spoken today. Map outlines from `data/canon/country-shapes.json` (DJ's map via andah-atlas). |
| `js/views/history.js`, `sim/src/timeline.rs`, `data/sim/timeline/` | **Through time**: a language map with a year slider (play; ONE layer at a time, people or rulers, never merged (DJ)). The people's layer is the simulation's, a map a century from 12,000 BFA with 1765 and Ayuma 1565 as DJ's own maps: `andah-sim timeline steered` writes it (reads sim/cache, changes no language; rerun after a new steered run). The rulers' layer is DJ's 657 yearly civilisation maps, and "people, the old method" is what `npm run years` works out. All of them: colour by language, family, any typology feature or one word; isoglosses; contact arrows), and tables for civilisation -> language, border/sea/sea-trade/superstrate/substrate suggestions (approve -> borrowings with `until` and `strength`), date clashes, Paint.NET keyframes. Rulers, the old method and the tables come from `data/cache/years/` (in git since 15 Oct 2026, except ocr/ and kf/). |
| `scripts/build-years.py` + `scripts/build_years_languages.py` | `npm run years` (all; ~4 min) / `npm run years-languages` (~2 min; after editing civs, keyframes, shift dials or the chart). Stage 1 reads `Documents/Andah Hisotry/Every Year` (AFA+BFA folders) into 4000x2000 frames (palette PNGs; the working grid for shift, areas, borders and names is every other pixel, 2000x1000), reading legends with Windows OCR (`scripts/ocr.ps1`). Stage 2: civ -> language (name, else what its own people spoke on the commoners' map), rulers' layer, the commoners' layer from KEYFRAMES ONLY (`scripts/build_years_commoners.py`: 1765 = DJ's family map by country, `data/canon/family-map-legend.json`; starter keyframes every 100 years worked out backwards, 'earlier rulers, else lost'; between keyframes a place switches once its new family has ruled it ~300 years; dials in `data/history/shift.json`; OLD DIALECTS (`npm run dialects`: scripts/build_years_dialects.py proposes into `data/history/dialects.json`, scripts/build-dialects.js adds them to the chart as `"generated": "old-dialect"` branches named "<City> <Language>" from `data/canon/cities.json` or an engine-forged region, and the build carves each standard's land among them; generated languages are NOT evidence for a family's character, so adding them never changes existing words); `data/language-maps/starters.json` records the app's own files, an edited one is DJ's and never overwritten), borders, sea, sea trade (`data/canon/sea-lanes.json`), clashes, continuum colours, permanent paint key (`data/language-maps/key.json`). DJ's choices: `data/history/civs.json`, `decisions.json`; his keyframes: `data/language-maps/<year> - rulers|commoners.png`. Needs Python with numpy, scipy, Pillow. |
| `js/views/drift.js`, `js/views/drift-measure.js`, `js/views/spread.js`, `js/views/main-lang.js`, `scripts/build-word-spread.js` | **How different are they** (Views > Maps): each living language coloured by its drift from its mother or its proto, on the 207 basic words from views.json (share of meanings no longer said with the mother's root, plus normalised Levenshtein over the kept ones; as a rate per thousand years beside Earth's, Bergsland & Vogt 1962, Swadesh, Lees), with a ranking. `drift-measure.js` is the DOM-free measure (tested in `scripts/test.js`). **Spread of words** (Views > Words & names): one meaning on the map with a year slider, each language's form, donor, year and arrows, read from `data/sim/word-spread.json`, which `node scripts/build-word-spread.js` derives (about the cost of `npm run views`; writes only that file) from each entry's `loan` and derivation history. `main-lang.js` gives a country's main language and a language's place on the map, shared by both. |
| `js/views/{matrix,origins,sounds,shapes,distances}.js` | Contact matrix; word origins (vocabulary layers through time); sounds (IPA charts, comparison, sound-change timeline); tree shapes (radial, sunburst, treemap); distance plots (MDS, splits network). |
| `scripts/build-earth.js` | `npm run earth-map`: the Earth side of the typology maps from Natural Earth (andah-atlas copy) + WALS CSVs (`data/earth-src/wals/`, not in git) + `data/canon/earth-main-languages.json`; shared bands in `js/views/typology-bins.js`. |
| `scripts/typology-score.js`, `scripts/assign-cases.js` | `npm run typology`: Andah's living languages against WALS per feature, one vote per branch as WALS samples (`--raw` for one per language); the scorecard for Earth-likeness (DJ, 15 Oct 2026: tune toward Earth). `assign-cases.js --write`: stratified case systems per family at Earth's rates into lang-config.json (`casesBy` marks them; hand-set cases are left alone). Each family's `consonantTarget` (lang-config; Claude's picks 15 Oct, DJ: "you pick"; `assign-consonants.js` can redo them by stratified draw) sizes its proto inventory and pulls its lineages back to that size. The engine's typology gate is in `soundchange/generate.js` (WALS 1A/2A/11A frequencies). |
| `scripts/render-view.js`, `scripts/render-years.py` | A view to HTML/PNG (headless Edge; it stubs `window` and a `fetch` of the repo's files, and loads the families' configs), and yearly maps to PNG or GIF, for sending to DJ's laptop. |
| `scripts/build-views.js` | `npm run views`: precomputes `data/views.json` (every language's features and 207 basic words with cognate ids, each family's measured distances and UPGMA tree) for the views that compare all languages; about 30 s. Rerun after editing the chart; the window warns when stale. |
| `scripts/build-evidence.js`, `scripts/world.js`, `js/engine/character.js` | Each family's evidence corpus (canon city names, `data/evidence.json`), the shared inputs every script passes to `createProject`, and the inference of a family's character from that evidence (`npm run character` reports it). `world.js` derives **exactly as the app does** (one step of contact: a donor from another family without its own foreign contact, as `js/lang-project.js`); `test-panel.js` checks the two give the same words. |
| `js/views/glyph-editor.js`, `js/views/script-hands.js` | The Scripts window's **Draw** and **Hands** tabs: draw or trace a sign, pick a script's hand from four. They save through `POST /api/scripts/own` (server.js), which writes `data/scripts-own.json`, then `scripts/patch-own.js` (seconds; the full `npm run scripts` only when a drawing is carried down) and the fonts (docs/writing-systems-plan.md, step 9). |
| `js/engine/script/own.js`, `js/engine/script/trace.js` | DJ's own hand: signs keyed by what they write (as the lock keys them), the signs that came from one, a hand change that keeps letters on their line; and a drawing traced into strokes. Shared by the browser and the build. |
| `js/views/script-switches.js` | The Scripts window's **Switches** tab: the script history's proposed switches to veto; `PUT /api/scripts/vetoes` saves `data/history/script-vetoes.json` and rebuilds the history (needs the religion map: andah-atlas or `data/canon/religion-map.json`, which `build-script-history.js` keeps). |
| `js/views/places.js`, `js/engine/text/places.js`, `scripts/build-gazetteer.js` | **Place names** (Views > Words & names): every canon city (`data/canon/cities-by-state.json`) read in its country's official languages (the atlas's), by each language's own spelling, a letter it never writes heard as its nearest sound; written in the language's 1765 script; and the living language each name looks most like (letter trigrams, bits per letter). `npm run gazetteer` (minutes; `--max-old-space-size`) writes `data/gazetteer.json`; rerun after editing the chart or the canon cities. Changes no word. Any typed name can be read in any language in the view. |
| `js/views/profile.js`, `js/views/biography.js`, `js/views/script-specimens.js` | **Profile sheet** (one printable page per language: its line, speakers, countries, script and letters, sounds, grammar, Swadesh's hundred and four sentences written in its script, its countries' cities), **Word biography** (one word on the line's timeline, every sound change dated, shown as said and written in each age's script; the panel's etymology links to it, "Watch it change"), and the Scripts window's **Specimens** tab (every face printed in 1765, the same meanings in each, from `data/views.json`). Sounds has **Vowels through time** (`js/views/sounds.js`; the panel's vowel space links to it). |
| `engine/src/speech/synth.rs`, `js/rust.js`, `js/speech.js` | **Hearing the languages**: a built-in formant synthesizer (Klatt-style) that speaks any IPA, and the ▶ (`sayButton(ipa)`, any `data-say` element) beside pronunciations across the app. A voice with jitter, shimmer and breath; each sentence falls on its own and a question ("?" at its end) rises; the Views bar's "voice" picks low or high (`VOICES`, `speak(text, { pitch, scale })`), kept in localStorage. |
| `js/views/reroll.js`, `js/reroll-worker.js` | **Reroll preview** (Views > One language; "Preview rolls" in the panel): the language derived at its next few `reroll` counts in a worker, sounds, sample sentence and everyday words side by side with ▶; "Keep this roll" saves the count on the box via `ctx.saveDoc`. |
| `js/engine/text/phrasebook.js`, `js/views/phrasebook.js` | **Phrasebook** (Views > Texts & writing): a traveller's phrases by section and the numbers, in any language's letters, script and IPA, printable; set with `views/texts.js setterFor` so canon names are read in the language's sounds. |
| `engine/src/text/readback.rs` | **Reading back**, the translator the other way round (Views > Texts & writing > Translator, "Way"; a "Read it back" button on each translation): text in a language, by its spelling, read word by word into each word's meaning and form from an index of every form the language has (each paradigm cell made as the translator makes it), likeliest first (grammar words, the core word, a form only an ending makes, a verb in each clause and in each relative clause or clause said), with the sentence deciding between spellings (beside an article a noun, a verb agreeing with its subject), and the sentence said back in plain English in the language's order. |
| `engine/src/text/translate/`, `engine/src/text/english_data.rs` | **The translator**: English analysed into clauses and rendered in any language's own words, endings and order. `english.rs`/`english_data.rs` hold the English it reads beyond the lexicon (DJ, 31 Oct 2026, "like a proper translator"): senses ("everyone" is "all people"), ~1,700 synonyms, and English derivation read back to the language's own ("leader" its "one who leads"), a derived word it never made coined with its own affix (`coinDerived`). Measured against wordfreq's commonest English: 93.2% of the first 1,000 words, 81.9% of the first 5,000 (2,380 concepts, the third wave the wiki's own words, and some 1,950 synonyms and senses). The wiki's own sentence shapes are read too (1 Nov 2026): a name and the English words after it ("Areoix Lie", "the Lurimah Field"), every way a country page gives its neighbours (`bordersEach`), "X, officially the Y, is", rankings ("the 85th largest"), lists between commas, a participle after a comma (never a command), the World Cup pages' shared sentences. Rust only: rebuild js/engine.wasm after a change (the app calls it through js/rust.js). Measure a change with the scratchpad sweeps: lost words (`anafuzz.mjs`), names dropped silently (`namedrop.mjs`), and every changed reading against HEAD in a worktree; then translate whole wiki paragraphs into two or three languages and read the glosses, which finds what the counts miss (a past read as present, an apposition read as a list, a passive turned the wrong way). |
| `js/engine/text/proverbs.js`, `js/views/proverbs.js` | **Proverbs** (Views > Texts & writing): six sayings per language on frames Earth's proverbs share (Mieder; Kuusi's types: X does not Y, no X without Y, if X then Y, the X of Y is Z, better A than B), each with its Earth parallels, filled with what the language's own words show of its herds, crops and faith and with its land (`data/canon/environment.json`, else an ancestor's), and said by the translator: spelling, script, IPA, interlinear gloss, literal and idiomatic meaning, ▶. Its own `derive(seed, 'proverbs', …)` streams. Rust port `engine/src/text/proverbs.rs` (tables `proverbs_data.json` from `scripts/engine-parity/gen-verse-data.mjs`). |
| `js/engine/text/poetry.js`, `js/views/poems.js` | **Old poems** (Views > Texts & writing): a short poem in each old language (protos, and stages and branches before 1000 AFA that have ended), in the device its sounds give it as on Earth (Hanson & Kiparsky 1996: a metre regulates a prominence the language makes distinctive): tone gives tonal verse, contrastive length quantitative (a śloka), initial stress alliterative long lines, fixed stress or open syllables counted syllables, moving stress beats; rhyme only where codas allow and endings vary; otherwise parallel couplets (Lowth, Fox), also a seeded 25% draw. Lines are chosen from what the translator says to fit the form; scansion marks, staves, rhymes, gloss, translation, script, ▶. Rust port `engine/src/text/poetry.rs`; parity `scripts/engine-parity/export-verse.mjs` (proverbs and poetry). |
| `js/views/{calendar,people,texts,dialects,name-meanings,etymdict,artefacts,inscriptions}.js` | Views made live from the languages as they now are (a reroll changes them at once; nothing stored): **Calendar & numbers** (`lexicon/calendar.js`), **People's names** (`lexicon/people.js`), **Longer texts** (`text/texts.js`: four texts or your own, printed in the script as a page), **Living dialects** (`lexicon/dialects.js`: the language's own next changes spread across its country's canon towns as isoglosses), **Name meanings** (`text/name-meanings.js`: canon town names split into the language's words of place, with wiki lines), the family **Etymological dictionary** (every proto-root's reflexes in each living daughter, with the numbered sound laws), **Artefacts** and **Inscriptions**. The plan and what each does: docs/expansion-plan.md. |
| `js/engine/lexicon/regional.js`, `engine/src/lexicon/regional.rs`, `data/history/regional-layers.json` | **Regional word layers** (DJ, 21 Dec 2026, Raledrian): each town's share of its words from a donor people (Raledria: Lycroan north, Emaran south, New Misos' Alqiran in the west; DJ-approved maps in `docs/raledrian/`). In Living dialects a town says the donor's word of a doublet with its share, and above the standard's share takes the donor's own basic word (data/views.json) for some native meanings, core words half as readily; one draw per meaning (`derive(seed, 'regional', layer, gloss)`) so the layers nest. Shown as "Whose words each town uses" and "Words that part the towns". Changes no word of the standard. |
| `js/engine/lexicon/colonial.js`, `js/colonies.js` | **Colonial varieties** (DJ, 20 Dec 2026): each colony on the maps that stayed its mother's language (independent after ~1615 or still held in 1765; `data/sim/steered/colonies.json`) is the mother's 1765 language with colonial lag (some of her changes and word replacements since the colony's founding never reached it: Marckwardt 1958, Görlach 1987), two changes of its own (her next candidates, Trudgill 2004) and a few words: kept old words (US "fall"), home names moved to new animals and trees, compounds for new things. Live, nothing stored, changes no existing word; Rust port `engine/src/lexicon/colonial.rs` (parity `export-colonial.mjs`). Shown in the panel ("Colonial varieties") and in Living dialects ("Overseas"), with ▶. |
| `scripts/colony-branch-proposals.js`, `scripts/apply-colony-branches.js` | **Independence splits** (DJ, 20 Dec 2026): colonies independent before 1615 as proposed daughters at their independence year (`data/sim/colonies/branch-proposals.json`: one per mother, map group and year; parent = the mother's chart language alive then; `generated: "colonial-daughter"`, names are labels; `flags` for DJ). The apply script adds the `include: true` ones to data/languages.json (through the app if it is running, else atomically with a backup) and validates; ask DJ before running it. Adding them changes existing words of the mothers (measured 20 Dec 2026, though they are `generated`; the cause is not pinned down). |
| `scripts/build-lastnu.js`, `data/lastnu.json`, `data/lastnu-origins.json` | **Lastnu**, the language everyone uses (DJ: Esperanto-like, based on Lycroan, its `lexifier` on the chart): a full dictionary and a regular grammar, built once (`npm run lastnu`, runs itself twice when a modern word's birthplace is new; a rebuild keeps every word the last build made whose source word is unchanged, the new meanings taking the roots left) and opened by the app as built (`js/lang-project.js`), never derived. Every family borrows its modern words from it; a word born elsewhere (the origins file) is coined by its birthplace, which never borrows it back. |
| `scripts/fingerprint.js`, `scripts/refresh.js` | **Rerolls are cheap**: each family's fingerprint of everything it is derived from; `npm run refresh` rebuilds only what changed (views `--changed`, the gazetteer from its cache in `data/cache/builds/`, the scripts, lock and fonts), and the server runs it by itself 90 s after a change (`--no-refresh` to stop it). A box's `reroll` count rolls its sounds anew (docs/schema.md). |
| `scripts/build-families.js`, `scripts/rust-world.js`, `scripts/{views,gazetteer}-family.js` | **Rerolling everything, fast** (DJ, 21 Dec 2026): `npm run refresh` first works every changed family out once, with the Rust engine (`js/engine.wasm` in Node processes, one per core, at most one per 4 GB of memory, below normal priority), a branch of up to 12 languages at a time; each language gives the views' and the gazetteer's share at once, kept in `data/cache/builds/{views,gazetteer}/<family>.json` under the family's fingerprint, and `build-views.js` and `build-gazetteer.js` only put them together. A family it cannot do, they derive themselves with the JS engine. The processes hand each other the trade languages' words for modern things (`world.tradeWords`) and the sound changes they make (`world.freshEdges`). The whole world: 3 min 20 s where the JS builds took 70 min (four cloud cores). A project without a `resolve` (a donor) must never read those: it is derived without its own foreign contact. |
| `data/scripts-own.json` | DJ's drawn signs, vowel marks and numerals, and picked hands. They win over the engine and over `data/scripts-lock.json`; written only through the app. |
| `docs/overhaul-plan.md` | The language-tree overhaul plan (Oct 2026): findings, phases, review gates and what each phase delivered. |
| `engine/src/lexicon/world_names.rs`, `js/rust.js` | **Names on Rust**: people, naming customs, place names and the archaic layer. The screens send a state's words (`namingFor`, `peopleIn`, `placesOf`, `nameLayer`, `nameIn`); the builds ask the Rust world by language id (`names.*` in wasm/src/lib.rs, `scripts/export-victoria.js`). |
| `js/engine.wasm`, `js/engine-wasm.js`, `wasm/` | The Rust engine as committed WebAssembly for the app (no build step for DJ): `wasm/` (`andah-wasm`) is a hand-written JSON ABI over `engine/`, `engine-wasm.js` the zero-dependency loader (`loadEngine()` -> `writeWord`, `wordSvg`, `syllabify`, `spell`, `call`). Its maths come from the host's `Math`, so it agrees with the JS beside it (Edge's V8 maths differ from Node's). Rebuild and `npm run test:wasm` after engine changes: engine/README.md, "WebAssembly". No view uses it yet. |
| `js/rust-project.js` (finished-state store), `js/rust-warm.js`, `js/rust-warm-worker.js` | **Speed** (DJ, 21 Dec 2026: ~5x faster): a language's state as Rust gave it is kept in `data/cache/rust/states/<stamp>/<id>@<year\|end>/<part>.json.gz` (server.js `rustStateApi`, `GET`/`PUT /api/rust/state`) and read back instead of evolved again; the stamp hashes every family's fingerprint, the `js/engine.wasm` build (`x-engine-wasm`) and the browser's maths (`mathPrint`), newest two kept. Background workers open every language as the panel does, every section open, a while after the chart settles (`?warm=0` off, `warmInfo()`); they run in the browser because the engine takes the host's maths. Rust also writes `data/cache/changesets` (`world.storeUpdates`). Panel HTML is byte for byte the same kept or not. |
| `engine/src/contact/pidgin.rs` | **Trade pidgins** (`makePidgin`): from a port's languages (sounds, words, word order) a pidgin with its lexifier (by presence at the port), the common core of the sounds, words clipped to one to three syllables, multifunctional words, a grammar with no endings, sample sentences and the loans it would leave; every word keeps its steps. Earth sources in the module note. Check a change with `target/release/pidgins build` and `git diff data/sim/pidgins`. |
| `sim/src/bin/pidgins.rs`, `sim/node/extract-pidgin-inputs.mjs`, `data/sim/pidgins/` | `target/release/pidgins ports` (busy ports before Lastnu from the sea contacts; each language weighed by its presence at the port: its coastal towns by distance, a trader's sea contact), the extractor (each language at the port's middle year, read-only), `pidgins build` (each pidgin, and a creole proposal on the same coast, later, with the same lexifier recorded as its later stage in both outputs) and `pidgins render` (map.png). Proposals only; method in sim/README.md, "Trade pidgins". |
| `js/views/bilingual.js`, `sim/src/bilingual.rs`, `data/sim/bilingual/` | **Bilingual zones** (Views > Maps; DJ's map idea 1, 21 Dec 2026): every century from 3000 BFA, the places where at least 15% of people speak a second language (the steered run's second speech community per cell), in stripes of the two families, with who speaks what as a second language and the share over time. `target/release/andah-sim bilingual steered all` writes the maps and index.json (seconds; reads sim/cache, changes no language); `andah-sim bilingual steered <year> <out.png>` one labelled map. The 1765 snapshot is drawn to DJ's hard-bordered 1765 map, so it shows far fewer mixed places than 1700. |
| `js/wiki-history.js`, `data/history/wiki-events.json` | **Wiki history** (toolbar button, on by default): the wiki's 32 dated conquests, occupations and settlements and 110 colonies' years of independence as marks beside the languages they touched, and the panel's "What happened to its speakers". Hand-kept data; `when` is the date as the page gives it. When colonial rule began is not recorded, so it is never shown. The engine does not read it, so it changes no word. |
| `js/views/sim-map.js` | The simulation's maps made clickable, shared by Bilingual zones, Rulers and ruled, Dialect gradients, Refuges, Migration arrows and Lingua francas: `mapHtml` + `mountMap` give zoom, country/language/town names of the century, and a card for the place clicked (people's language, country, rulers' language, nearest town, what was spoken there every century from 3000 BFA), read from `data/sim/timeline/` and `data/cache/years/`. A new simulation map should use it rather than a bare `<img>`. |
| `js/views/rulers.js`, `sim/src/rulers.rs`, `data/sim/rulers/` | **Rulers and ruled** (Views > Maps; DJ's map ideas 2 and 11): every century from 3000 BFA, each place's people's family (strong inside a state, pale outside) with dots in the rulers' family where the state ruling it speaks another family's language, and dark lines where rule changes hands, so the borders of rule and of speech can be compared. `andah-sim rulers steered all` (seconds; reads sim/cache, changes no language); `andah-sim rulers steered <year> <out.png>` one labelled map. |
| `js/views/gradients.js`, `sim/src/gradients.rs`, `data/sim/gradients/` | **Dialect gradients** (Views > Maps; DJ's map idea 3, 21 Dec 2026): every century from 3000 BFA, each place's dialect position `d` within its own stock as a colour (the family colour turned in hue and lightness along the stock's two principal directions, on an absolute scale of the language radius), dark lines where neighbours are past `edge` (never one language), grey past half of it; per family its spread, share of language edges and of isogloss bundles through time. `andah-sim gradients steered all` (reads sim/cache, changes no language); `andah-sim gradients steered <year> <out.png>` one labelled map. |
| `js/views/refuges.js`, `sim/src/refuges.rs`, `data/sim/refuges/` | **Refuges** (Views > Maps; DJ's map idea 13): every century from 3000 BFA, places whose people speak what they spoke 500 years before while at least half the lived land within about 330 km changed speech (summed-area tables over the 1000x500 grid), outlined in the family colour; pockets (connected refuge land of one stock) and each kind of ground's share of refuges over its share of land (highland band >= 4, island landmass < 400 cells, forest or jungle, desert, open lowland), the test against Nichols' residual zones. `andah-sim refuges steered all`. |
| `js/views/migrations.js`, `sim/src/migrations.rs`, `data/sim/migrations/` | **Migration arrows** (Views > Maps; DJ's map idea 14): each family's population-weighted centre on each landmass (circular mean east-west; landmasses with at least 5% of the family), joined century to century, a new landmass joined to the nearest earlier centre as a dashed sea crossing; each map draws the last 1,500 years of tracks, index.json holds every track and each century's biggest moves. `andah-sim migrations steered all`. |
| `js/views/lingua.js`, `sim/src/bin/lingua.rs`, `data/sim/lingua/` | **Lingua francas** (Views > Maps; DJ's map idea 18): every century from 3000 BFA, the language towns with no mother tongue in common would have used, by de Swaan's model (the foreign language that opens the most conversations; towns weighed by people and distance; a ruling language worth more, but a small conquering people's little; half of a century's second speakers kept), Lastnu everywhere in 1765. `target/release/lingua build` (seconds; reads data/sim/steered/city-languages.json, data/cache/years and the chart, so it runs without sim/cache). Changes no language. |
| `js/views/liturgical.js`, `js/engine/faiths.js` | **Liturgical languages** (Views > Maps; DJ's map idea): 1765, each country's largest faith (DJ's religion colours, `FAITH_COLOUR`), the holy language it worships in (`SACRED` in `lexicon/faith.js`) and whether that is the people's own old tongue, a related people's or a foreign one (Ferguson 1959, diglossia). `faiths.js` holds `DENOMINATION` (shared with `build-script-history.js`) and the colours. Changes no word. |
| `js/views/placelayers.js`, `sim/src/placelayers.rs`, `data/sim/place-layers.json` | **Place-name layers** (Views > Words and names; DJ's map ideas 19 and place-name layers): every canon city's 1765 name by where it came from (`own`: the 1765 language or an ancestor; `older`: taken over from another chart people, a substrate name; `ghost`: coined in or carried through a lost language, data/sim/lost `placeNames.left`), with each name's layers oldest first. `andah-sim placelayers` (seconds; reads data/sim/city-names.json and data/sim/lost only, so it runs without sim/cache). Changes no name. |
| `js/views/{academies,misreadings}.js`, `js/engine/lexicon/academy.js`, `data/history/{academies,misreadings}.json` | **Language academies** (Views > Words & names) and **Famous mistranslations** (Views > Texts & writing; DJ, 21 Dec 2026): what each academy would rule on, worked out live (`rulings`: its own older word, a compound of its own words by `MODERN`'s calques, or the foreign word stays), and stories that turn on one word with two meanings, read from the languages in the story's year (`oneWordFor`), marked as not holding if a reroll parts the words. Changes no word. |
| `js/views/lessons.js`, `js/engine/text/lessons.js` | **Lessons** (Views > Texts & writing; DJ's idea 21): eight graded lessons in any language, rules read off its own grammar (syntax, paradigm categories), words, sentences said by the translator, and four-answer questions on their own `derive(seed, 'lessons', …)` streams. Live, nothing stored. |
| `js/views/court.js`, `js/engine/lexicon/court.js`, `js/engine/text/land-sayings.js` | **Court and street** (Views > One language): words for and to the ruler and the same language said fast; and the sayings a land gives its people, shown in Proverbs. Old month names are `oldMonths` in `lexicon/calendar.js`. Changes no word. |
| `js/views/quarters.js`, `sim/src/bin/quarters.rs`, `sim/src/towns.rs`, `data/sim/quarters.json` | **Foreign quarters** (Views > Contact): traders' quarters in foreign ports. `target/release/quarters build` (seconds, no sim/cache). `towns.rs` holds the chart and town loaders it shares with `lingua`. |
| `js/views/writing-layers.js` | The **Writing** colours of Through time: direction, material, kind of script and share who read (an estimate), from the script history. |
| `engine/src/measures.rs`, `engine/src/lexicon/kinship.rs`, `data/sim/measures/` | `andah-engine measures`: every living language's number base, colour words, kinship system, information per syllable and vowel share (`languages.json`), its words from dead languages (`dead-loans.json`) and every dated sound change on a living line (`sound-changes.json`). About half an hour: twelve languages to a process, two at once, 5 GB each; run it again and it carries on from the parts in `data/cache/measures/`. Rerun after editing the chart. Feeds Typology maps, Kinship, Words from dead languages, Sounds and climate. Earth's side is `data/canon/earth-measures.json` (`scripts/build-earth-measures.mjs`). |
| `js/views/{change-map,climate,kinship,deadloans}.js` | **A sound change** as a colour of Through time (a language has it if it made it, or was born of one that had); **Sounds and climate** (Everett 2015 and Maddieson & Coupé 2015 tested by language and by family); **Kinship**; **Words from dead languages**. |
| `js/views/guess.js`, `js/views/guess-pick.js` | **Guess the language** (Views > One language): six everyday words of a living main language, heard, in IPA and in its script, to name out of four (from different families, or the same one) or to find on the map, with how to tell it from the wrong answer. Words from `data/views.json`; the choosing and marking are in `guess-pick.js`, DOM-free and tested. Changes no language. |
| `js/views/creoles.js` | Views > Contact > **Creoles** (DJ, 21 Dec 2026: a map of creoles with both parents): every proposed colony creole from `data/sim/creoles/` (summary.json, one file each; built by `sim/src/bin/creoles.rs`), the lexifier's and substrate's share as a split bar, the map with both parents, and one creole's share by meaning domain, sounds, grammar, sentences and words. Proposals only; the creole build's coastal trade pidgins stay in Trade pidgins. |
| `js/views/pidgins.js` | Views > Contact > **Trade pidgins**: each proposed pidgin's port, shares, sounds, grammar, sentences, word list with each word's steps, loans it leaves, its creole stage. |
| `scripts/export-victoria.js`, `data/victoria/` | **Victoria 3 names** (`npm run victoria`, about 3 minutes): people's and town names for the 42 Ayuma cultures of DJ's mod, from the chart language each speaks in 1586 (`ayuma-cultures.json`). The mod is only ever read; `data/victoria/README.md` says how the output goes into it. Only Ayuma is finished in the mod. |
| `backups/` | Server-managed rolling backups. **Never edit, never commit** (gitignored). |

## The data file (condensed — full rules in docs/schema.md)

```json
{
  "config": { "title": "…", "presentYear": 1776, "axis": { "zeroLabel": "1" } },
  "languages": [
    { "id": "proto-demovian", "name": "Proto-Demovian", "born": -800, "died": -350 },
    { "id": "old-demovian", "name": "Old Demovian", "born": -350, "died": 450,
      "parentId": "proto-demovian", "relation": "stage" },
    { "id": "brelvic", "name": "Brelvic", "born": -420, "died": 900,
      "parentId": "proto-demovian", "relation": "branch" },
    { "id": "portside-creole", "name": "Portside Creole", "born": 1500,
      "parentId": "demovian", "relation": "branch", "secondaryParentId": "tessic" }
  ],
  "borrowings": [
    { "id": "b1", "fromId": "brelvic", "toId": "old-demovian", "year": -200,
      "label": "sea-trade loanwords", "kind": "loan" }
  ],
  "events": [
    { "id": "ev1", "label": "The Long Winter", "year": 800, "endYear": 950, "color": "#b32424" }
  ]
}
```

Key rules (all machine-enforced; violations block the save and name the path):

- `id`: lowercase slug, unique. **Auto-tracks `name`**: renaming a language (F2 inline
  or the edit form) reslugs the id and cascades the change through every reference
  (`parentId`, `secondaryParentId`, borrowings' `fromId`/`toId`) in one validated save.
  Don't hand-rename an id without cascading, and don't rely on an id staying stable
  across a rename (external bookmarks/localStorage collapse-state for the old id are dropped).
- `born`/`died` integers; `died ≥ born`; omit `died` for living languages. A `died`
  WITH a stage successor is a hand-over year (no †), without one it's an extinction (†).
- `diverged` (optional bool): the language evolved away into its descendants
  (e.g. a proto-language), not a death — no † and **no end marker** at all (the
  descendants carry the line onward). `died` is optional here: if omitted, the end
  year is auto-derived from the last successor's birth — a branch daughter OR a stage
  successor (`model.diedOf`/`divergenceYearOf`); set `died` to override. Needs a
  `died` or ≥1 successor (daughter or stage). Use this rather than an extinction †
  for proto-languages — no death date required.
- `relation` `"stage"` = same language renamed (max ONE stage child per language;
  stage born strictly > parent born). `"branch"` = daughter (born ≥ parent born).
- `secondaryParentId` (creoles) requires and must differ from `parentId`. No ancestry cycles.
- Optional language fields: `order` (sibling sort, lower = left), `color` (subtree
  override), `notes`, `polyglotFile` (path to its `.pgd`; drives the panel's *Open in
  PolyGlot* button).
- Attestation/certainty flags (optional booleans): `reconstructed` (unattested — dashed
  box + leading `*`), `bornCirca`/`diedCirca` (approximate endpoint — label reads `c.<year>`,
  and `bornCirca` feathers the box's top edge). All proto-* roots are marked reconstructed.
- `populationSeries` (optional): a few `{year, count}` speaker points. Drives an
  **endangerment badge** (colored dot, top-right of the box) derived by `model.vitalityOf`
  on the UNESCO scale — EX Extinct / CR Critically / SE Severely / DE Definitely
  Endangered / VU Vulnerable / NE Safe (peak-relative ratio, so scale-independent;
  recovering promotes one step, capped at VU) — plus a sparkline in the panel. While
  scrubbing/playing the badge reflects the population AT the play-head year
  (`model.vitalityAt`). Opt-in: no series → no badge.
- `region` (optional string): a geographic area, independent of ancestry. The overview's
  **Regions** section (and the detail panel) offer a `focus-region` that dims other regions
  (a `state.filter` of `{kind:'region', region}`, alongside living/family). The edit form
  autocompletes existing region names. Regions are deliberately unpopulated in the demo data —
  they're DJ's worldbuilding to fill in.
- `borrowings[].kind` ∈ `loan` (default, may be omitted) / `substrate` / `superstrate`
  / `areal`; `year`/`label` optional.
- `events[]` are a separate historical layer: `id`, `label`, `year` required;
  `endYear` (spanning band), `notes`, `color` optional. Not part of ancestry.
- `config.polyglotPath` (optional): full path to `PolyGlot.exe`/`.jar` for the
  launch feature; the `ANDAH_POLYGLOT_PATH` env var overrides it.

## Reading DJ's maps and history (DJ, 18 Dec 2026)

DJ's own account of what his maps mean and what the language history should
be. He said the through-time simulation "has been shit every time"; these are
the reasons he gave. Read this before touching `scripts/build_years_*.py`,
`js/views/history.js` or `js/engine/contact.js`.

- **Colour is a civilisation, not a language and not kinship.** "There isn't
  directly a connection in colours of cultures. For example, two cultures next
  to each other could have completely different colours, or the same colour and
  be different cultures, or the same culture. You kind of just have to guess."
  Colour groups are a loose hint only: in Ayuma the peoples from Alzuria, from
  Estijan and from Vestoria each look alike, but Taval (pink) "has barely any
  similarities, even though all of the alzurian colours are like the purpley
  pinks".
- **Grey and white mean lack of knowledge, not lack of language.** Advanced
  Culture, Embryonic Civilisation and Homo sapiens areas are where Andah's own
  historians don't know what happened. People lived and spoke there. Simulate
  what really happened and keep it apart from what the world knows: "when I
  write it and document it, I will pretend I don't have the knowledge."
- **Read the words on the maps, not only the colours** (Claude's finding; DJ
  picked "only colours are read" as one of the faults): country names, bracket
  tags such as (Ta) and (Em) that mark whose colony or possession a place is,
  and the event boxes along the bottom.
- **No hard edges before modern times.** "It's not like there was a boundary
  where one language just stops and another one begins." There were chains of
  dialects and many small in-between languages that later died (he named
  Occitan, and the Balkans in the 1700s: "every other town was a different
  language"). The app's maps are "too simple".
- **Peoples spread differently.** The app "treats all cultures the same".
  Latin and Arabic spread across their empires; Mongolian mostly stayed in
  Mongolia.
- **Invention is wanted, at scale.** "I like that they're inventing languages
  ... it's physically impossible for a human to do the amount of work necessary
  to make this in depth." (The rule below still stands: never invent history
  or dates for his real lore names without asking.)
- **Words should build up slowly from many sources.** "Most of words in English
  come from all different languages. Meanwhile, an English equivalent would be
  like 90% stuff that has existed for 100,000 years in this sort of format that
  you have. And also, the words all appear in one big go instead of slow
  additions."
- **Sound and word change:** "it seems good to me, but I don't know enough to
  know if it's good." He wants an honest check against Earth's families.
- **No more maps from DJ.** "I won't be able to paint more maps." His only
  language maps are `data/language-maps/sources/1565 AFA - Ayuma (DJ).png` and
  his edit of `data/language-maps/AFA/commoners/1765 AFA - commoners.png`.
  Everything else has to come from a method, tested against those two.
- **Religion is a guide.** `Documents/Andah Hisotry/Relisogus history` (about
  31 maps, 3,000 BFA to 1765 AFA) is "more or less accurate"; languages "will
  kind of follow those ... only if they do on earth". The wiki copy is at
  `Documents/miraheze-local/Andah-Wiki`.
- **Measured the same day** (from `data/cache/years/frames.json` and
  `data/languages.json`): 47 of the 50 commoners keyframes are the app's own
  starters; on the rulers layer a language over 100,000 km2 halves or doubles
  in one 5-10 year step 670 times (commoners layer 359); 83 of 543 languages
  are born in 650 AFA, 70 in 800 and 308 on a round century;
  `scripts/build_years_commoners.py` has 30 commits, many from 20-22 Oct 2026,
  each adjusting the spread rules. Claude's reading, not DJ's words: replace
  the method instead of adjusting it again.

## When DJ asks you to generate languages/families

- Edit `data/languages.json` directly, then run `npm run validate`. If the app is
  open it refreshes itself (SSE) — no need to touch the server or restart anything.
- Andah years: negative = before the epoch; present is `config.presentYear`
  (lore: Andah year = Earth year − 250). Keep dates plausible against parents.
- The **Demovian + Tessic families are disposable demo content** — replaceable
  wholesale when real families arrive.
- DJ's **real** lore names live on his Andah wiki (e.g. Lastnu, Inanian, Ocunese,
  Shie Dahen, Qai Dahen, Verstian, Praesian; families Casa-Mahean, Kuhn,
  Dahen-Kino, Zanalaric, Alzuria-Ayuman). **Never invent history/dates for those
  real names without asking him** — invented placeholder families are fine, lore
  pollution is not.
- Alternatively use the API (`GET /api/data` for `{rev, doc}`, `PUT` back with
  `baseRev`), but direct file editing is simpler and equivalent.

## Interaction model (v2 — don't regress these)

Direct manipulation is the primary authoring path; the side panel and dialogs are
secondary. All of it flows through the same `applyEdit`/`saveFromUi` pipeline
(clone doc → mutate → validate → PUT), so every gesture is validated, backed up,
and undoable:

- Right-click canvas → "New language here (born N)"; right-click box → full action menu.
- Creates are **instant + inline-named**: a ghost box + name input appear in place
  (`state.pending`); Enter commits, Esc discards. Nothing is saved until the name lands.
- Dragging a box vertically changes `born` (Ctrl = whole subtree shifts, `died`
  included; a language glued to a stage successor moves `born` only). Illegal drops
  are clamped live or rejected by validation with a toast + snap-back.
- Dragging the ● bottom handle off a box creates a daughter at the drop year.
- Ctrl+Z/Ctrl+Y = in-session undo/redo (doc snapshots). The history is **cleared on
  external file changes** so undo can never clobber VS Code/Claude edits.
- Ctrl+S is intercepted and only flashes "All changes saved ✓" — saving is always automatic.
- Selection is **typed**: `state.selection = {type: 'lang'|'borrowing'|'event', id}`.
  A plain left-click selects: a box selects via the pointer gesture (single tap =
  select, double tap = edit form), a borrowing arrow / event band via `onClick`;
  clicking empty canvas clears it. The panel branches on the type. `Del`/`Backspace`
  delete the selection (any type); `Esc` clears it. Deleting a single language
  **splices**: its children reattach to its parent (a stage child stays a stage
  if the chain slot is free), dangling second-parent links/borrowings are
  cleaned up — descendants are only ever deleted by the rubber-band multi-delete. Box selection lives in the
  `box`-gesture `!moved` branch of `onPointerUp` because native `dblclick` fires
  unreliably once a pointer is captured — don't move it back onto the DOM `dblclick`.
- **Collapse** (`state.collapsed` Set, persisted to localStorage; `c` key or badge)
  folds a subtree → `computeLayout(model, collapsed)`; **scrub** (`state.scrub.year`)
  dims languages not alive that year; **lineage highlight** follows hover/selection
  via `model.lineageOf`. These are view-only — none of them touch the data file.
- **Search** (Ctrl+K, `js/search.js`) and **arrow-key nav** move the selection via
  `focusLanguage` (expands collapsed ancestors + centers). **Export** (`js/export.js`)
  re-renders a clean, self-styled SVG → PNG/SVG download.

## Invariants to preserve

- `server.js` stays zero-dependency (Node built-ins only); the whole repo has no
  npm dependencies and no build step.
- Never bypass `writeDocAtomic` semantics: backup → tmp write → rename.
- Don't touch `backups/`; don't commit it.
- The visual theme mirrors DJ's site (andah_games/css/style.css tokens); keep new
  UI on the CSS custom properties, never hardcoded colors. Family palette slots
  `--fam-0..7` are a validated colorblind-safe set — don't reorder or "improve" them.
- **Anything that rewrites a word form must push a step into its derivation
  history.** The lexicon and the etymology have to agree; `scripts/lang-check.js`
  enforces it and has caught two silent rewrites (degemination, frequency
  reduction) that between them left 77,000 words whose recorded history ended on
  a form the lexicon no longer showed.
- **A new draw must come from its own derived RNG stream**
  (`derive(seed, …, purpose)`), never from a stream something else is already
  consuming. Taking one value from a shared stream shifts every draw after it:
  adding one `rng.bool()` inside `buildPhonotactics` reshuffled the ruleset on all
  255 edges. That is what the per-purpose streams in `rng.js` exist to prevent.
- **A rule that changed nothing is not necessarily a bug** — it may have been
  bled by an earlier rule on the same edge, which is one of the four ordering
  interactions the engine exists to reproduce.
