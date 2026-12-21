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
