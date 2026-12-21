# Worldbuilding maps and ideas: plan (21 Dec 2026)

DJ approved twenty map ideas and seventeen language ideas on 21 Dec 2026
(map ideas all twenty; language ideas 1, 4, 7, 8, 9, 11-22). DJ prefers ideas
he can see on a map ("the last type of questions, ones that you can show on
maps, give more like that"). New code is Rust, nothing in `data/` is
overwritten without asking, and nothing here changes a language's words.

Status: **done**, **exists** (the app already has it: say where), **extend**
(an existing view needs a little more), **new**.

## Map ideas, in build order

Order: maps whose data the history simulation already holds come first.

| # | Idea | Status | Where the data comes from |
|---|---|---|---|
| 1 | Bilingual zones | **done** (Views > Maps > Bilingual zones) | steered run: each cell's second speech community and its share |
| 2 | Language borders against political borders | **done** (Views > Maps > Rulers and ruled) | steered run: `ruler` (whose state rules a cell) against `main` (what its people speak) |
| 11 | Prestige: what the elite spoke against what commoners spoke | **done** (the same view: dots in the rulers' family) | the same two layers, side by side; shares a view with 2 |
| 3 | Dialect continuums as gradients, through history | new | steered run: each cell's dialect position `d` (four numbers), drawn as a smooth colour |
| 13 | Language refuges (mountains, islands, swamps) | new | steered run: places where an older people outlasted the stocks around it, against height, coast and terrain |
| 14 | Migration arrows: where each family came from | new | steered run: each family's centre of mass century by century |
| 19 | Ghost languages in place names | new | `data/sim/steered/lost-languages.json` + the gazetteer's name roots |
| 7 | Liturgical language areas | new | religion maps (`data/canon/religion-map.json`) + holy languages (`data/sim/holy-languages.png`) |
| 18 | Lingua francas by century | new | steered run contact + sea trade lanes; Lastnu from its date |
| 12 | Isoglosses for one sound change | extend | Through time already draws isoglosses for a feature; add "one sound change" |
| 4 | The word for "bread" (any word) across the world | exists | Through time > colour by one word, and Words & names > Spread of words. Add a one-click world map at 1765 |
| 8 | Word order map | exists | Maps > Typology maps > Basic word order (1765). Extend: through time |
| 16 | Gendered grammar map | exists | Typology maps > Number of genders |
| 20 | Speech speed and syllable length | extend | Typology maps > Syllables per basic word; add syllable weight and a "speed" reading |
| 9 | Number systems (base 10, 5, 20) | extend | the engine's numerals (Calendar & numbers); add as a typology map |
| 10 | Colour terms | extend | Typology maps has green/blue and red/yellow; add a count of basic colour words |
| 17 | Politeness levels | extend | Typology maps > Polite "you"; add how many registers |
| 5 | Writing direction | new, after the script-map work | the scripts lock and script history (another thread is changing these now) |
| 15 | Script family tree on the map | new, after the script-map work | the same |
| 6 | Literacy rates by century | new, needs a model | states, scripts and printing (with language idea 12) |

## Language ideas

| # | Idea | Status |
|---|---|---|
| 8 | Loanword maps (tea, salt, horse) | exists: Words & names > Spread of words |
| 14 | Pidgins on trade routes | exists: Contact > Trade pidgins |
| 18 | Calendar words (months from gods, harvests, rulers) | extend: Calendar & numbers |
| 1 | City slang and youth speech around 1765 | extend: Slang & oaths |
| 15 | Insults and honour culture by region | extend: Slang & oaths, plus a map |
| 21 | A language-learning page | extend: Phrasebook and Profile sheet into lessons |
| 9 | Place-name layers: one city's name through every language that held it | new (a map: the city's rulers century by century from the run, its name in each) |
| 22 | Diaspora quarters in foreign ports | new (a map: ports from the run's sea contact) |
| 19 | Dictionary of loans from dead languages | new (from each word's `loan` history) |
| 4 | Royal and court registers | new |
| 17 | Kinship terms by culture | new |
| 16 | Idioms tied to local life | new (land from `data/canon/environment.json`, like Proverbs) |
| 20 | Sound maps against climate and terrain | new (a map: sounds per language against `environment.json`) |
| 13 | Language academies against loanwords | new (needs DJ: which countries had one) |
| 11 | Writing materials shaping scripts | new, after the script-map work |
| 12 | Calligraphy and print | new, after the script-map work |
| 7 | Famous mistranslations | new (needs DJ's lore: wars, treaties, splits) |

## Everything else DJ settled (audit, 21 Dec 2026, evening)

Checked against `claude/save-pc-work-2026-12-21` (PR 4) with PR 3 merged in.

| Settled item | State | Where |
|---|---|---|
| Independence splits: 9 Alqiran colonies, Gaeiya Emaran, Raledrian | **done** | chart: `*-alqiran-1350..1585`, `gaeiya-emaran-1545`, `raledrian` (1549, Lycroan loan strength 3) |
| Removed splits (Trian/Ihner Ashani, Easuhuran Emaran) | **done** | not on the chart; marked dropped in the colony proposals |
| Colonial varieties, drift map, dictionaries, proverbs, famous-word spread, old poems, port trade languages, name generator | **done** | Views (Colonial, How different are they, Dictionary/Pocket dictionary, Proverbs, Spread of words, Old poems, Trade pidgins, Name generator) |
| Place names left by dead languages | **partly** | relics in the engine and the lost-languages overlay; no map yet (map idea 19) |
| Dead-language wordlists with a hide toggle | **done** | lost-languages overlay (`js/lost-overlay.js`), off by default |
| One standard Lastnu sign plus minor ones (Estijan) | **done** | Views > Sign languages |
| Colour terms by Berlin & Kay | **done** | `lexicon/colour.js` / `colour.rs`; map is idea 10 |
| Swearing, faith-based only in some cultures | **done** | Slang & oaths reads the religion map |
| Holy languages lend grammar; Srivandha's is Zanalaric | **done** | `holy-grammar.js` / `holy_grammar.rs` |
| Scripts: 130-year rule, colonies write the coloniser's, one script per language per state, Areoix Lie/Ztesh/Dahe keep theirs | **done** | script history and script maps (PR 2, in PR 4) |
| Creoles with mostly the coloniser's words, map with both parents | **partly** | the creoles are built (`data/sim/creoles/`) but shown only as a loose HTML page, not in the app |
| Alzuria-Ayuman counts in fives | **gap** | the engine draws the family as twenty-based (`familyBase("alzuria-ayuman/0001")` = hybrid vigesimal). Fix: a `numberBase` setting in `lang-config.json`, read by both engines. Changes that family's number words, so it needs DJ's yes (data/) |

## Build order for everything still open

Rules for all of it: new computation in Rust (`sim/` for maps from the history
run, `engine/` for word-level features, each with its JS backup only where the
JS engine already has the module); views stay thin JS that draw what Rust wrote.
Nothing changes a language's words unless the line says so. No engine speed
work (another thread owns the 5x speed goal).

### Phase A: close the gaps in settled items (small)
1. **Creoles map in the app** (Contact > Creoles): each creole at its port, a line to each parent, the coloniser's share of its words as a bar. Data already built.
2. **Alzuria-Ayuman base 5**: quinary-decimal six to nine ("five-one" to "five-four", as Khmer and Wolof). *Needs DJ's yes: changes that family's numbers.*

### Phase B: maps the history run already holds (map ideas 3, 13, 14, 19, 7, 18)
Each is an `andah-sim <name> all` subcommand writing `data/sim/<name>/` every century from 3000 BFA (12,000 BFA where the run is detailed), and a Views > Maps tab with a year slider, like Bilingual zones.
- **3 Dialect gradients through time.** Each cell's dialect position drawn as a continuous colour, so a continuum shows as a smooth blend and a standard language as a flat field with a sharp edge. Grounding: dialect continua (Chambers & Trudgill, *Dialectology*, 1998); standardisation flattens them (Earth: Italy, Germany after 1870).
- **13 Refuges.** Cells where an older stock outlasted neighbours by 500+ years, shaded against height, islands and marsh. Grounding: Nichols' residual zones (Caucasus, the Pyrenees' Basque).
- **14 Migration arrows.** Each family's centre of speakers per century, joined as arrows; width = speakers moved.
- **19 Ghost place names.** Where a dead language's place-name roots survive under a living language (relics and the lost-languages file). Grounding: Celtic river names in England (Thames, Avon).
- **7 Liturgical languages.** The religion map, with the holy language each faith uses at that date, against what people speak (Latin over Romance and Germanic, Church Slavonic, Classical Arabic).
- **18 Lingua francas by century.** The most-used second language per region from the run's contact and sea lanes; Lastnu from its date.

### Phase C: extend existing typology maps (ideas 12, 4, 8, 20, 9, 10, 17; 16 done)
- **12** isoglosses for one sound change (pick a change, see its line through time).
- **4** one-click "one word's roots worldwide" at 1765.
- **8** word order through time, not only 1765.
- **20** speech speed: syllables per second and information rate, after Pellegrino, Coupé & Marsico (2011): languages with more information per syllable are spoken slower, so the map shows both.
- **9** number bases map (decimal, vigesimal, quinary).
- **10** number of basic colour terms (Berlin & Kay stage I to VII).
- **17** politeness: T/V pronouns and the number of speech levels (Brown & Levinson; Helmbrecht, WALS 45A).

### Phase D: new word-level features (engine, Rust first)
- **Court registers**: separate vocabulary for royalty and to royalty, as Javanese krama/ngoko, Thai rachasap, Japanese keigo; only where the family's states were monarchies long enough.
- **Kinship terms**: each family gets one of Murdock's six systems (Hawaiian, Eskimo, Sudanese, Iroquois, Crow, Omaha) at Earth's rates, and a map of them.
- **Local idioms** from the land (`environment.json`): sea peoples' sayings from boats, herders' from cattle, as Proverbs does.
- **Calendar words**: month names from gods, harvests or rulers (extend Calendar & numbers).
- **City slang** around 1765 and **insults/honour** by region (extend Slang & oaths; honour cultures among herders, Nisbett & Cohen 1996).
- **Dead-language loan dictionary**: every living word borrowed from a language now dead.
- **Place-name layers**: one city's name under each language that held it, century by century.
- **Diaspora quarters** in foreign ports, from the run's sea contact.
- **Sound maps against climate and terrain** (Everett, Blasi & Roberts 2015 on tone and humidity; Maddieson & Coupé 2015 on sonority and temperature). Shown as a correlation map, labelled as a contested finding.
- **Learning page**: Phrasebook and Profile sheet turned into graded lessons.

### Phase E: writing and society (needs a little lore)
- **5 Writing direction** and **15 Script tree on the map** (the script history is now final, PR 2).
- **Writing materials**: clay gives wedges, palm leaf gives round letters (Odia, Sinhala, Burmese), brush gives strokes; drawn as a map and a note in Scripts.
- **Print simplifying scripts**: after printing reaches a state, ligatures and variant letters drop (Earth: Arabic naskh type, Gutenberg-era Latin).
- **6 Literacy by century**: a model from states, scripts, printing and religion (Protestant-style reading faiths raise it).
- **Language academies** (Académie française 1635, Real Academia 1713, Turkish Language Association 1932). *Needs DJ: which countries had one.* Raledrian "national reform" fits here.
- **Famous mistranslations**. *Needs DJ's lore: which wars, treaties or splits.*

## Open questions (DJ)
1. Sattle: a colony, and of whom? (Phase B colonies and splits.)
2. The native script near Evue: its name and start date? (Phase E script maps.)
3. Raledrian: separate north and south dialects? (Living dialects; the Lycroan north / Emaran south split already sits in its notes.)
4. Raledrian "national reform" (own spelling, deliberate word swaps)? (Phase E, academies.)
