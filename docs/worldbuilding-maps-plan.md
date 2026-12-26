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
| 3 | Dialect continuums as gradients, through history | **done** (Maps > Dialect gradients) | steered run: each cell's dialect position `d` (four numbers), drawn as a smooth colour |
| 13 | Language refuges (mountains, islands, swamps) | **done** (Maps > Refuges) | steered run: places where an older people outlasted the stocks around it, against height, coast and terrain |
| 14 | Migration arrows: where each family came from | **done** (Maps > Migration arrows) | steered run: each family's centre of mass century by century |
| 19 | Ghost languages in place names | **done** (Words & names > Place-name layers) | `data/sim/steered/lost-languages.json` + the gazetteer's name roots |
| 7 | Liturgical language areas | **done** (Maps > Liturgical languages) | religion maps (`data/canon/religion-map.json`) + holy languages (`data/sim/holy-languages.png`) |
| 18 | Lingua francas by century | **done** (Views > Maps > Lingua francas) | steered run contact + sea trade lanes; Lastnu from its date |
| 12 | Isoglosses for one sound change | **done** (Through time > colour by a sound change) | Through time already draws isoglosses for a feature; add "one sound change" |
| 4 | The word for "bread" (any word) across the world | **done** (Through time > a word) | Through time > colour by one word, and Words & names > Spread of words. Add a one-click world map at 1765 |
| 8 | Word order map | **done** (Typology maps, and Through time by year) | Maps > Typology maps > Basic word order (1765). Extend: through time |
| 16 | Gendered grammar map | exists | Typology maps > Number of genders |
| 20 | Speech speed and syllable length | **done** (Typology maps > Speech speed) | Typology maps > Syllables per basic word; add syllable weight and a "speed" reading |
| 9 | Number systems (base 10, 5, 20) | **done** (Typology maps > Number base) | the engine's numerals (Calendar & numbers); add as a typology map |
| 10 | Colour terms | **done** (Typology maps > Basic colour words) | Typology maps has green/blue and red/yellow; add a count of basic colour words |
| 17 | Politeness levels | **done** (Typology maps > Polite "you"; Court and street maps how each court speaks) | WALS 45A and `lexicon/court.js` |
| 5 | Writing direction | **done** (Through time > Writing) | the scripts lock and script history (another thread is changing these now) |
| 15 | Script family tree on the map | **done** (Through time > by script, with arrows) | the same |
| 6 | Literacy rates by century | **done** (Through time > Writing > readers, an estimate) | states, scripts and printing (with language idea 12) |

## Language ideas

| # | Idea | Status |
|---|---|---|
| 8 | Loanword maps (tea, salt, horse) | exists: Words & names > Spread of words |
| 14 | Pidgins on trade routes | exists: Contact > Trade pidgins |
| 18 | Calendar words (months from gods, harvests, rulers) | **done** (Calendar & numbers, old month names) |
| 1 | City slang and youth speech around 1765 | **done** (Slang & oaths; fast speech in Court and street) |
| 15 | Insults and honour culture by region | **done** (Slang & oaths, with a map of where insults aim) |
| 21 | A language-learning page | **done** (Texts & writing > Lessons) |
| 9 | Place-name layers: one city's name through every language that held it | **done** (Place-name layers' side panel) |
| 22 | Diaspora quarters in foreign ports | **done** (Contact > Foreign quarters) |
| 19 | Dictionary of loans from dead languages | **done** (Loans from dead languages) |
| 4 | Royal and court registers | **done** (One language > Court and street) |
| 17 | Kinship terms by culture | **done** (Words & names > Kinship, and a map) |
| 16 | Idioms tied to local life | **done** (in Proverbs) |
| 20 | Sound maps against climate and terrain | **done** (Maps > Sounds and climate) |
| 13 | Language academies against loanwords | **done** (Words & names) |
| 11 | Writing materials shaping scripts | **done** (Through time > Writing > material) |
| 12 | Calligraphy and print | **done** (Through time > Writing > material: brush, pen, print, modern type) |
| 7 | Famous mistranslations | **done** (Texts & writing) |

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
| Creoles with mostly the coloniser's words, map with both parents | **done** | Views > Contact > Creoles (`js/views/creoles.js`, from `data/sim/creoles/`) |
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

## DJ's answers (21 Dec 2026, 19:11) and what follows from them

- **Sattle**: a Lycroan colony for a decade or two, independent in the Great Imperial War (1661-1666). Done: the Lycroan superstrate on Sattlean runs c.1646-1666 (was a 1525-1675 placeholder). Independent under 150 years before 1765 and with its own language (Sattlean), so no split.
- **Alzuria-Ayuman counts in fives**: done (lang-config `numberBase: quinary`, both engines).
- **Raledrian north and south dialects**: yes. Design below, for DJ.
- **Raledrian national reform**: yes. Design below, for DJ.
- **Evue's native script**: DJ doesn't know; Claude proposed Nemila, DJ said yes on 22 Dec; built, below.
- **Academies**: DJ wants examples; Estijan has one for certain.
- **Mistranslations**: Claude's choice, drop any that are generic.

### Raledrian north and south
On Earth a contact language's loans thin out with distance from the donor: Norse words are thickest in the old Danelaw (northern and eastern England: *kirk*, *bairn*, *beck*). Raledrian's Lycroan loans are the same. Living dialects splits Raledria's canon towns at the middle of their north-south spread; the northern dialect keeps every Lycroan loan and takes a few more (the next Lycroan words the contact would have brought); the southern one says a share of those meanings with the inherited Emaran word instead, the share rising toward the south. Both stay accents of one standard (DJ's end-state rule). Nothing on the chart changes.

### Raledrian national reform (gradual, settling 1690)
DJ, 21 Dec 2026: not an event of 1549, but slow and in flux until the late 1600s. Built as `spellingSettled: 1690` on the Raledrian box. The word swaps below are not built.

Two Earth models. Spelling: Webster's American spelling (1828) and the Norwegian reforms of 1907 and 1917 wrote the nation's own speech and broke on purpose with the old shared spelling. Words: Turkey's Language Association (1932) and Nynorsk swapped words seen as foreign for native ones or coinages. The reform gives Raledrian (1) its own spelling rules where Emaran's are historical (silent letters dropped, one letter per sound), and (2) a list of everyday words that matched Emaran too closely, swapped for the Lycroan word or a native compound, each swap a dated step in the word's history. Written Raledrian ends further from Emaran than spoken Raledrian, as Bokmål and Danish do.

### Nemila, the native script near Evue (built; DJ, 22 Dec 2026: "Yes, Nemila from about 1150")
Name: **Nemila**, Iainoan *nəmiːla* "writing" (the engine's own word). 96 signs, a logo-syllabary cut in columns in wood and stone for temple and tribute records, as the Maya script and Rongorongo were. Iainoan writes it c.1150 to c.1590 AFA. Kallimethra brings the Passonin script from 1440 and Tavalan rule holds it, so both are written for 150 years (`beside: 1440` in the script history); the Mayan precedent under Spain. Hirvani Iainoan writes Nemila too, from 1325 until Passonin replaces it in 1460.

Built as the stage `nemila` in `scripts/build-scripts.js` (`until` ends a script's use), with `node scripts/build-scripts.js --only nemila`, which leaves every other script as it is. Its signs are locked. No font: only faces of 1765 have one.

### Language academies (built: Views > Words & names)
`js/views/academies.js`, `js/engine/lexicon/academy.js`, `data/history/academies.json`. Rust port: `engine/src/lexicon/academy.rs`.

| Academy | Founded (proposed) | What it does | Earth model |
|---|---|---|---|
| Estijan Academy | c.1670 (DJ: the latter 1600s, once very nationalistic) | purist: coins Estijan words for new things instead of borrowing | The Turkish Language Association (1932) |
| Emaran Academy (South Emara) | c.1400 | the prestige dictionary and grammar; fights Lycroan and later Lastnu loans | Académie française (1635) |
| Tavalan Academy, later the Association of Alqiran Academies | c.1460; colonies' academies after independence | keeps the nine Alqirans one written standard, so they stay mutually intelligible | Real Academia Española (1713) and ASALE (1951) |
| Raledrian Board of the National Tongue | c.1660 | settles the spelling by 1690, after a century of everyone writing their own way | Norway's language boards, the Turkish Language Association |
| Lastnu Academy | c.1700 | guards the one Lastnu standard | Akademio de Esperanto (1905) |
| none in Dahe | | Dahen borrows and lends freely, which is why it keeps lending after 1715 | English, which never had one |

### Famous mistranslations (built: Views > Texts & writing)
`js/views/misreadings.js`, `data/history/misreadings.json`.

Not invented anecdotes: each is found in the languages. For a real war or treaty between two speech communities (Great Imperial War 1661-1666, Red War 1688-1695, Backstab War 1654-1655, the Etirhan and Laseltshen independence wars), the engine looks for a pair of related or borrowed words whose meanings drifted apart (its false friends, `lexicon/semantics.js`) in the vocabulary a treaty uses (protect, rule, land, give, own, peace). The clause is written in both languages, and the gap between the two readings is the story, as in the Treaty of Wuchale (1889: Article 17 "may" in Amharic, "must" in Italian) or Waitangi (1840: *kawanatanga* against "sovereignty"). Pairs that find no telling gap are dropped.

**Found (21 Dec 2026), for DJ.** Each language derived at the year of the treaty (`andah-engine derive <id> --year Y`); the words are the engine's own, the story round them is a proposal.

| Year | Words | The gap |
|---|---|---|
| 1695, Treaty of Freedom (occupation of Dahe) | Dahen *uaqu* is "gift", and since 836 also "tribute"; Easuhuran keeps two words, *mrealëmràr* "gift" and *lărëlurë* "tribute" | Easuhura's text speaks of Dahe's "gifts"; the Dahen text can be read as Dahe owing tribute |
| 1661, Great Imperial War | Easuhuran *manënèh* is "guest, stranger"; the same inherited word in Lycroan, *manënī*, also came to mean "enemy" (950) | Lycroa mobilised in Easuhura's defence (wiki); the Easuhurans' welcome to their guests is heard as a welcome to enemies (Latin *hostis*). Not the Red War: the wiki has the two on opposite sides there |
| 1556, Estijan's conquest of Ikzen | Ikzen *tìp* is three words fallen together: "rule", "truth" and "perhaps" | "Estijan rules" and "Estijan, perhaps" end on the same word. Not the Treaty of Brimasha itself: the wiki has that treaty free Acrana |
| 1549, Raledrian republic | *līk* is both "king" and "abolish" in Emaran and in Lycroan | Not a mistranslation but a slogan: *līk līk*. Taken out 22 Dec 2026 (DJ: no slogan), when the new words parted the two |

Checked and dropped: Emaran against Lycroan in 1549 has no inherited word whose meanings parted, so a treaty between those two gives nothing.

## Open questions (DJ)
1. Sattle: a colony, and of whom? (Phase B colonies and splits.)
2. The native script near Evue: its name and start date? (Phase E script maps.) Answered: Nemila, c.1150-c.1590, built.
3. Raledrian: separate north and south dialects? (Living dialects; the Lycroan north / Emaran south split already sits in its notes.)
4. Raledrian "national reform" (own spelling, deliberate word swaps)? (Phase E, academies.)
