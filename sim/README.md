# andah-sim: where Andah's languages were spoken, 12,000 BFA to 1765 AFA

A new method, built December 2026 to replace the through-time language maps
(`scripts/build_years_*.py`), which DJ said "has been shit every time". It is in
Rust (DJ's choice for all new code; the JavaScript word engine stays as it is).
It writes only to `sim/cache/` (not committed) and `data/sim/` (a new folder).
Nothing else in `data/` is touched.

This file is for whoever picks the work up next, person or model. It records
what DJ said, what was decided and why, and what is still a guess.

## Run it

```
cd sim
cargo build --release
../target/release/andah-sim prep            # read DJ's maps into sim/cache (about 30 s, once)
../target/release/andah-sim targets         # read the test maps (DJ's 1565 Ayuma, 1765 commoners, family map)
../target/release/andah-sim run             # the blind run: scores printed, nothing written
../target/release/andah-sim run --steer --export   # the steered run, written to data/sim/steered
../target/release/andah-sim run --export --seed 7 --name blind-7   # another independent run
../target/release/andah-sim timeline steered       # the steered run as Views > Maps > Through time, into data/sim/timeline (after every new steered run)
../target/release/andah-sim who 1765 392,229       # who rules a grid cell in a year
../target/release/andah-sim ayuma-cmp steered      # the run's Ayuma languages beside DJ's, as a picture
../target/release/andah-sim colonies               # the colonies read off the yearly maps' bracket tags
../target/release/andah-sim framecmp a.bin b.bin   # what changed between two readings of the yearly maps
py ocr_labels.py; py find_tags.py                  # the words on the yearly maps 1100-1765 (once; see Colonies)
```

A whole run takes about 15 seconds. Needs DJ's source folders under
`Documents/` (yearly maps, religion maps, the Victoria 3 mod's climate map).


**Reproducible.** The same seed gives byte-identical `run-*.bin`, `langs-*.bin`
and `data/sim/` JSON. This was fixed on 19 Dec 2026: before then, the tracker
and the export iterated HashMaps, so language ids and invented names changed
from one run to the next. If you add a loop that creates languages or picks
a "best" item, iterate in a fixed order and break ties by id. To check:

```
andah-sim run --name a
andah-sim run --name b
cmp cache/langs-a.bin cache/langs-b.bin
```

## The method

The world is a grid of 1000 x 500 cells, about 40 km each, the same frame as
DJ's maps. Each land cell holds:

- **people**, growing toward what the land can feed. Climate comes from DJ's
  Koppen map and ground from the terrain cost. Farmers feed far more people than
  foragers, a state feeds more again, and DJ's white land feeds nobody;
- **up to three speech communities ("stocks")** with their shares. A stock is
  one of DJ's 14 families, or one of about 420 **older peoples** invented for
  the time before the families (foragers everywhere people lived, placed by
  fertility);
- **a dialect position** (four numbers) for the main stock.

Every 10 years:

1. **People grow** (`sim.rs`, population). Farming starts at DJ's **five
   centres of civilisation** (`config/families.json` "centres"; his map is in
   `sources/`; he compares them to China, the Indus, the Middle East, Mexico and
   Peru). From there it spreads over the ground at about 1 km a year, and a
   place takes 500 years to farm fully. Alzuria's start (10,000 BFA) is from the
   wiki; the other four start years are guesses.
2. **Speech spreads** between neighbours in proportion to the people pushing
   from each side, weighted by the ground between. Rivers and coasts are easy;
   mountains, desert and sea are hard; sea crossings run up to about six cells.
   A young family pushes harder (its "mobility", fading over about 3000 years).
   Farmers also outgrow foragers inside a place, so farming moves as a wave.
3. **Rulers shift speech.** DJ's yearly maps say who rules each cell. Each state
   has a style:
   - **L** (Latin-like) spreads to ordinary people over centuries;
   - **M** (Mongol-like) rules but leaves the people's speech;
   - **S** (settlers) replaces the locals;
   - **T** (traders) reaches ports only.

   The shift speeds up the longer a state rules, is faster where the religion
   matches the rulers' (DJ's religion maps) and is slower on poor land. A state's
   overseas holdings after 1350 are colonies (S). The rulers' speech is the
   family of the civilisation's chart language (`data/history/civs.json`, DJ's
   choices), or else whatever is spoken at its capital.
4. **Dialects drift and level.** Each place changes a little; innovations start
   in an area and spread (smooth noise on an 8-cell lattice). Neighbours of the
   same stock pull together, twice as hard inside one state and less across a
   border. The places of an L, S or M state also pull toward the capital's
   speech. This makes dialect chains, and splits where contact is weak.

**Languages are found, not stored** (`langs.rs`). A language is a connected
area of one stock whose dialects stay within `radius` of its mean. It splits
when its dialects spread too far or fall into two clear halves. Look-alike
neighbours merge. Languages are tracked century to century, so each one gets:

- a birth: `split` from a parent, `arrived` (spread from the nearest language of
  its own people), `founded` (a family's first speakers, or colonists far from
  home), or `first` (there at the start);
- a death;
- a parent.

**Two runs, two purposes:**

- **Blind:** nothing is nudged toward DJ's maps. This is the honest test of the
  method.
- **Steered** (`--steer`): the product. From 1300 the Ayuma cells are pulled
  toward DJ's 1565 Ayuma map, and from 1550 every cell toward his 1765 map,
  language by language. Each place is pulled to the family of the language DJ
  drew there (or the family map's family), and its dialect to an anchor for that
  language. Anchors start from the run's own dialects there and are pushed apart
  until neighbouring languages are clearly different. Before that, only a
  weak **family pull** (below, "Early family pull") acts; the languages,
  borders and dates before 1300 are still the run's own.

**What Andah's historians know.** A cell inside a named state on DJ's map is
"known". Grey and white land is unknown, but people still lived and spoke there.
The maps hatch unknown land, and `knownToHistorians` gives each language's
share of known centuries.

## Outputs (`data/sim/<run>/`)

- `languages.json`: every language that lasted (at least 300 years, or still
  alive in 1765, and at least 8,000 km2). Each has dates, parent, family or
  people, largest extent and speakers, where it was, and how much of it
  historians could see. Names:
  - `chart`: matched to one of DJ's chart languages on his maps;
  - `ancestor`: "Pre-X", the run's ancestor of chart language X;
  - `invented`: two words in the family's own speech, taken from the nearest
    chart relative's 207 basic words (`data/views.json`) and romanised. The
    first word is for the land it sat on (river, mountain, sea, forest, sand,
    grass, snow, earth) or "old", "red", "white", "black" or "far"; the second
    is "man", "tongue", "say", "mouth" or "name". A lost language therefore
    sounds like its family. Names are never reused, and hard-to-say ones are
    skipped (`Namer` in `export.rs`).
  - `placeholder`: "<nearest canon town> speech", for older peoples outside
    DJ's families, which have no words in the engine.
  - `stage` (in `how`, not a name source): the language is its parent's own
    speech, moved a long way, like Old English to Middle English.
  - `accentOf` (1765 only): an accent of that state's national language.
- `contact.json`: dated contact, one batch per century per pair of languages.
  Kinds are substrate (people who shifted), superstrate (rulers) and areal (a
  lasting minority). This is meant to feed the word engine as many small loan
  layers instead of one big batch (DJ: words should "build up slowly from many
  sources"). It is **not yet wired in**: the engine's contact input is
  `data/history/contact.json`, and overwriting it needs DJ's go-ahead.
- `contact-for-engine.json`: the same contact between chart languages, in
  `data/history/contact.json`'s "map" shape. Not wired in.
- `loan-layers.json`: per chart language, its loan layers century by century
  and each donor's share. Only 96 chart languages have layers, because batches
  under 2% of a language's speakers are dropped and both ends must be on a
  chart line.
- `lost-languages.json`: languages of 50,000 km² or more at their peak that
  died leaving no living descendant, each line reported once at its last
  stage. There are about 2,200 in each run. In the steered run, languages
  born from 1300 or dying from 1550 on are left out, because there the
  steering made them, not history. Each gives when its line began, its
  peak, and what ended it:
  - merged into a kindred language, levelled away like Occitan into French
    (about 1,700 to 1,850);
  - replaced by another people's language (about 300 to 370).

  `maps/lost/` holds maps at 4000 and 2000 BFA, 1000 BFA, 0, 500, 1000 and
  1400 AFA. On these, only languages that will be lost are named, each with
  the year it died.
- `canon-dates.json`: proposals only. **Checked 19 Dec 2026, and not yet
  usable.** Of 103 chart languages whose date comes from the run itself:
  - the run's line begins a median 2,400 years before the chart's date;
  - 80 are more than 300 years earlier, and only 20 are within 300 years.

  For example, the run has Trian's line separate from 5800 BFA, against the
  chart's 690 AFA. The cause is that the run's regional speech never fully
  merges again: a region stays its own line from the first time it differs.
  The chart instead dates the moment a standard split off. The two measure
  different things, so these numbers should not replace chart dates.

  **Tried and dropped (19 Dec):** I tried dating each chart language by the
  last time its 1765 land and a chart sister's land spoke within half a
  language-width of each other. Averaging over whole territories washes the
  difference out, and many pairs came out "still one language in 1765".

  **The deeper limit:** before 1550 nothing in the run knows DJ's chart. The
  steering starts at 1550, so the run's own regional lines cannot land on the
  chart's dates except by chance. Dates the run could really give are those
  of events on DJ's maps: a state forming, a conquest, a migration. A future
  version could propose "this language's standard begins when state X takes
  its land" from the yearly maps, and leave the chart's dates as they are.

  **That was tried too (`andah-sim standards`, 19 Dec).** It writes
  `data/sim/standard-dates.json` from DJ's maps alone. For each chart
  language's land on the 1765 map, it records:
  - when half of the land first came under states;
  - which state ruled it in 1765, and since when;
  - which state ruled it longest.

  Against the chart's dates, 35 of 164 languages have one of these three
  within 150 years. Shuffling the chart's dates gives 29, so this is barely
  better than chance. DJ's chart dates do not follow the state events on his
  maps either. The file is kept as a list of candidate years to show DJ, not
  as evidence. For each chart language the run matched,
  it gives when the language's own line began in the run, beside the chart's
  date. Late splits (1550 on) are mostly the steering drawing DJ's 1765 borders,
  so they are not real dates.
- `maps/`: labelled maps every 1000 years, every 500 from 3000 BFA, and at
  1200 BFA, 1560 and 1765; `maps/century/` has one half-size map per century
  from 2000 BFA. Colour is family (DJ's family-map colours), shaded
  by dialect, with language borders drawn.

## City names through time (DJ, 19 Dec 2026)

DJ: "All names of cities will change with the languages changed, don't worry
about canon names for the cities." Three steps, in this order:

```
../target/release/andah-sim run --steer --export     # also writes steered/city-languages.json
node --max-old-space-size=32000 scripts/build-city-names.mjs steered   # npm run city-names; about 11 min
../target/release/andah-sim run --steer --export     # again: the century maps now name the bigger cities
```

- `sim/src/cities.rs` (`andah-sim cities <run>` alone, one second): for each of
  the 591 canon cities and each century from when its cell first held 200
  people (1 where it never did), the run language there and the chart language
  stage it stands for (matched / ancestor / nearest family relative, `via`;
  `rule` for Raledria, six colonies and 19 more countries whose language the run
  has not got or guessed wrong:
  `data/history/city-language-rules.json`, `cityrules.rs`),
  and `cont`, whether the people are the same as the century before.
- `scripts/build-city-names.mjs` coins a name at the first century in that
  language, wears it with the language's dated sound changes, and where a
  different language takes the place borrows it (contact.js `adapt`) or
  renames it (the shares and their sources are in the script's header).
  Writes `data/sim/city-names.json`. A flicker to another language for one
  century and back is not a change of people.
- `export.rs` reads that file and draws up to 50 of the bigger cities on each
  map under their name of that century (`cities::labels`; no overlaps).
- Limits: where the chart has one undated proto-language over thousands of
  years (Alzuria-Ayuman before 1000 BFA) nothing wears a name; 13% of named
  cities keep one name 3,000 years or more. Older peoples have no chart
  language, so a place is named only from the century a family reaches it.

## What DJ said (18 Dec 2026), and where it is used

The full record is in the thread; the essentials:

- **Colour on the yearly maps is a civilisation**, not a language. Grey and
  white mean unknown to historians, not empty, except **pure white**, which is
  nobody. Gaeiya (Atirha) was empty until colonised around 1500.
  (`prep.rs`: Kind)
- **Test maps:** his whole 1765 commoners map ("quite accurate, especially
  where colonised"), Ayuma 1565 exactly, and by the end the **family map**
  (`sources/1765 AFA - major language families (DJ).png`). Before 1765 "you can
  do whatever the hell you want". Wiki languages stay. (`chart.rs`, steering)
- **Spread styles** (`config/styles.json`, with "dj" or "guess" on every entry):
  - L: Areoix Lie/Arten, Ukhdari, Ealdorii/Yethran, Vestorian, Dahe/Dahlii,
    Sivoso;
  - M: Trian, Inanian, Miden/Vermmiaq/Creau;
  - S: Vesozara, Taval (in the middle continent and beyond), Emara's colonies;
  - T: Passonians, Kuwana;
  - Ast-Desaki/Ast-Kauria: M in the north, S/L in the south.
- **Family homelands and age** (`config/families.json`): from his marked map.
  - Isu-Omelic is very old: an Indo-European-like conquest of the middle
    continent, later mostly replaced by Taval's colonists, surviving on the
    south coast.
  - Alzuria-Ayuman starts with farming around 10,000 BFA in Alzuria.
  - A large migration into West Ayuma around 1200 BFA; the original peoples die
    out "like the Celts".
  - Arten "does a China".
  - Irasumi spreads along the island chain.
- **Religion is a guide** ("only if they do on Earth"). It is used as a modest
  speed-up or slow-down of language shift.
- **The Culture maps are outdated: ignore them.**
- **Code:** Rust, modular, easy for a later model to improve. Tell DJ before
  any script overwrites files in `data/`.

## Guesses still open (ask DJ)

- Start years of all families except Isu-Omelic and Alzuria-Ayuman, and the
  homeland positions DJ only described ("roughly where they are now").
- Styles for civilisations DJ did not name (Easuhuran, Elaian, Huan, Aksalshai,
  Sursian, Valossians: the "guess" entries).
- Where Kuwana, Miden/Vermmiaq/Creau and Ast-Kauria are: no canon city places
  them, so their styles do not apply yet.
- The west edge of the 1200 BFA migration area (x 668 on the grid).
- How strongly religion matters.
- Start years of four of the five centres of civilisation (all but Alzuria).

## Results (19 Dec 2026, about 02:00; Params::default)

Generated by `sh report.sh` (fixed seeds, reproducible), 19 Dec 2026 (all rows regenerated 20 Dec, after the yearly-map colour fix and colonies), at
the final settings of the night. Regenerate it after any change instead of
editing numbers by hand.

| run | family match 1765 | Ayuma: land / languages | world 1765: land / languages | languages 1765 |
|---|---|---|---|---|
| blind seed 1 | 58.4% | 21.6% / 11 of 60 | 26.4% / 46 of 192 | 2155 languages |
| blind seed 2 | 58.3% | 21.7% / 16 of 60 | 27.5% / 52 of 192 | 2147 languages |
| blind seed 3 | 58.3% | 22.1% / 18 of 60 | 28.0% / 55 of 192 | 2061 languages |
| steered seed 1765 | 92.2% | 97.9% / 57 of 60 | 73.8% / 166 of 192 | 1144 languages |
| steered seed 11 | 92.1% | 97.7% / 57 of 60 | 75.1% / 164 of 192 | 1175 languages |

- **Runs barely differ from seed to seed.** The rulers on DJ's yearly maps
  decide most of the spread; the seed moves the dialects and borders.
- **Two independent histories compared** (`andah-sim compare blind blind2`).
  They give the same family or older people on this share of the land:

  | year | same family |
  |---|---|
  | 8000 BFA | 5% |
  | 0 AFA | 50% |
  | 1765 | 78% |

  About half the land is in matching languages at every date. Families
  converge on what DJ's rulers dictate. The individual languages are the run's
  own invention and differ from run to run; before 1765 DJ allows this ("you
  can do whatever the hell you want").
- **Blind family fit:**
  - Alzuria-Ayuman 83%.
  - Arten is low: DJ's Arten speakers sit under Amarrans, an isolate's state,
    so nothing in the maps sends Arten there.
  - Ankusano-Elaian and Tainabide are low too.

### Ground, rivers and climate (DJ, 19 Dec 2026: "the topography, maybe some rivers, especially the climate")

- **Read from DJ's own maps.** `prep land` reads these from the Victoria 3 mod's
  `paint/` folder:
  - `topography.png`: eight height bands;
  - `climate.png`: his Köppen map, sorted into ten kinds of climate
    (`prep::Biome`: jungle, savanna, desert, steppe, Mediterranean, temperate,
    continental, boreal, tundra, ice);
  - `rivers.png`: the rivers.
- **The 1765 population no longer leaks into travel.** Before this, travel
  cost came from `data/cache/years/terrain.npz`, which multiplies in 1765
  population density, the very answer the run is tested against. Now only
  height, climate and rivers set it.
- **Travel on foot** costs:
  - by height: the same as the old script;
  - by climate (`BIOME_COST`): steppe 0.7 and savanna 0.9 are easy, the old
    script slowed the steppe instead; jungle 1.6, boreal 1.4 and tundra 1.6
    are hard; desert 2.5; ice 6;
  - by river: a river cuts the cost by 40%.
- **Food:** rough ground feeds fewer people. A river through dry land feeds
  like good farmland (the Nile, the Indus).
- **The farming wave** (`BIOME_FARM`) moves fast along rivers and stalls at
  steppe (3x slower), desert (5x), the cold forest (4x) and tundra (8x). On
  Earth, farming took millennia to cross the steppe's edge.
- **Grain by place** (Nichols' spread and residual zones). Dialects drift in
  blocks; the block size follows the place:
  - rich farmland and mountains drift in blocks about 200 km across, and break
    into many small languages (New Guinea, the Caucasus, West Africa);
  - thin land drifts in blocks about 800 km across, and levels up to 6 times
    more strongly: bands range far and marry far (Pama-Nyungan, Inuit,
    Evenki).

  Median size of the language a place speaks, 0 AFA, blind run (`earth`):

  | climate | median size (1000 km²) |
  |---|---|
  | jungle | 40 |
  | temperate | 41 |
  | Mediterranean | 49 |
  | desert | 69 |
  | steppe | 73 |
  | boreal | 78 |
  | highland | 38 |
  | lowland | 56 |

  Before this change, steppe and desert languages came out *smaller* than
  jungle ones, the opposite of Earth.
- **Effect on the scores:**
  - blind world 1765 rose from 21–24% to 28–34% of DJ's land in its matched
    language, with family fit unchanged at 59%;
  - steered 1765 rose from 161 to 170 of DJ's 192 languages matched, with
    about 800 languages tracked.
- **The cost and farming factors are first guesses,** shaped by Earth but not
  fitted to anything.

### Refuges: older families that survive (DJ, 19 Dec 2026)

DJ was asked whether small, unnamed older families may survive into 1765
inside his families' land, the way Basque survives in Spain. He answered:
"Add more 100%".

In the steered run, when the world steering starts in 1550, a place becomes a
refuge if an older people outside DJ's families still holds at least 80% of
it, and either:
- the ground is rough (topography band 4 or higher; 6 until 21 Dec 2026, see
  below); or
- states came late (development under 0.2).

Ayuma is never a refuge, because DJ drew it exactly. A refuge is never
steered afterwards. The thresholds are `refuge_share`, `refuge_band` and
`refuge_dev` in `Params`.

| setting (share / band / development) | families in 1765 | family match | world 1765 |
|---|---|---|---|
| no refuges | 14 | 96.8% | 171 of 192 |
| 0.9 / 7 / 0.1 | 43 | 94.7% | 167 |
| 0.8 / 6 / 0.1 | 50 | 94.0% | 167 |
| **0.8 / 6 / 0.2 (chosen)** | **67** | **91.0%** | **164** |
| 0.6 / 5 / 0.4 | 99 | 84.2% | 156 |

Earth has about 420 families, counting isolates. Reaching that in Andah would
take a fifth of DJ's land away from his families. The chosen middle setting
gives up about 6% of his family map for 53 surviving older families.

**Band 4 (21 Dec 2026).** The refuge maps showed highland changing speech more
than lowland. Most of that is the late pull toward DJ's 1765 maps: in 1200, 67%
of highland did not yet speak its 1765 family, against 40% of lowland. But the
run also protected older peoples only from band 6, about 16% of the highland the
refuge map counts (band 4 up). DJ chose more old mountain languages, even if the
1765 match drops a little, so `refuge_band` is now 4:

| | band 6 | band 4 |
|---|---|---|
| family match 1765 | 92.2% | 90.3% |
| older peoples alive in 1765 | 38 | 53 |
| highland's kept ratio, 1200-1700 | 0.83 | 0.88 |
| Pyrru-Kanqer's 1765 land right | 72.7% | 59.9% |
| Ayuma 1565, DJ's land in its matched language | 97.9% | 97.5% |

(The tables above are from before the early family pull, 20 Dec.) The city-names
script needs more memory than it did: the chart has grown, and 16 GB ran out, so
`npm run city-names` now allows 32 GB (it takes about 11 minutes).

### Early family pull (20 Dec 2026)

DJ, twice: the steered run "suddenly changes towards where my map is". On
the 600 AFA script map, the land that is all Arten on his 1765 map (Acrola:
Arten, Terressin, Bayudaiar, Sattlean, Jathuan, ...) was held by Alzurian and
older peoples, writing Kaalsite, and became Arten only when the world
steering began in 1550. DJ: "should be arten stuff". The yearly maps there
are grey in 600 (unknown to Andah's historians), so the run was free there
and chose wrong.

**Earth:** a language family mostly stays where it is for centuries to a few
millennia. Families move in documented expansions (Bantu, Austronesian,
Indo-European, Arabic, Turkic), mostly from farming or states (Bellwood &
Renfrew 2002, the farming/language dispersal hypothesis), and spread zones
alternate with residual zones that keep old diversity (Nichols 1992). So a
place's 1765 family is, on that evidence, usually there long before.

**The pull** (`family_pull_at`, `target_family` in `sim.rs`; steered run only;
the blind run is unchanged byte for byte):

- **Target:** each place's family on DJ's maps: his 1565 Ayuma map, else his
  1765 commoners map, else his family map (the steering's own targets). A
  language outside his families gives no pull.
- **Strength:** nothing before max(the family's start, `family_pull_from` =
  2000 BFA), rising linearly to `family_pull` = 1 at 1550 and held after.
- **Never at a distance.** Two parts, both local:
  - spread: F's push into the place counts `1 + family_pull_spread x
    strength` times; others' push into it counts less the more of it F
    already holds (1 / (1 + strength x F's share));
  - shift: where F is already spoken in the place (main or minority), a slow
    shift toward it, `family_pull_shift` = 0.003 a year at full strength.

  So a family whose 1765 land is much larger than its early land still
  spreads there over the ground, century by century (Arten from its
  homeland in north Acrola southward), and never appears everywhere at once.
- **DJ's maps stand.** The rulers' shift on his yearly maps is unchanged.
  Under a state of another family the pull's shift is weaker
  (`family_pull_ruled` = 0.3). His 1565 Ayuma map is still set exactly.
- **Refuges stay possible.** An older people on refuge ground (rough, or
  development under `refuge_dev`) is left to the run's own spread; rough
  ground gets 0.3 of the pull (`family_pull_rough`); refuges, once fixed in
  1550, are never pulled.
- The pull's shift is recorded as substrate contact, like a rulers' shift,
  so it feeds `contact.json` and the loan layers.

**Measured** (seed 1765, printed by `run --steer`; "before" is
`--family-pull 0`):

| | before | after |
|---|---|---|
| north Acrola (grid x 705-820, y 165-214) Arten in 600 / 1200 | 39% / 57% | 61% / 78% |
| south Acrola (y 215-280): Alzuria-Ayuman (Passonin) in 600 / 1200 / 1550 | 52% / 55% / 55% | 53% / 51% / 46% |
| DJ's family land already in its 1765 family: 600 / 1200 / 1550 | 34% / 38% / 58% | 43% / 53% / 72% |
| Arten's 1765 land already Arten: 600 / 1550 | 22% / 38% | 32% / 54% |
| land changing family or people in 50 years from 1300 / 1550 | 1.3% / 4.1% | 1.7% / 3.5% |
| from 1000 (for scale) | 0.7% | 1.5% |
| a family or people over 100,000 km2 halving or doubling in one 10-year step, from 0 AFA / from 1300 | 34 / 32 | 24 / 22 |
| family match 1765 | 91.1% | 92.2% |
| Ayuma 1565: land / languages | 97.0% / 56 of 60 | 97.9% / 57 of 60 |
| world 1765: land / languages | 73.3% / 166 of 192 | 73.8% / 166 of 192 |
| refuges fixed in 1550 | 8.1 M km2, 57 peoples | 6.6 M km2, 44 peoples |
| older peoples spoken somewhere in 1765 | 49 | 38 |

- The change is spread over time instead of bunched at the steering: more
  land changes family slowly through the centuries, and the jump from 1550
  is smaller. It is not gone: the world steering still moves 3.5% of the
  land in the 50 years from 1550 (south Acrola, where DJ likes Passonin,
  turns Arten mostly after 1550).
- **Passonin** (DJ, 20 Dec 2026: "i like the idea of passonin being in south
  acroola") is kept: the run's Alzuria-Ayuman people in south Acrola hold
  about half its land until 1550 as before; the cities there read as
  Passonin until 700 in both runs (city-languages.json); the Old Passonin
  script along the west coast and in south Acrola is unchanged on the script
  maps (`data/sim/steered/family-pull-passonin-scripts.png`). Its written
  land: 600 5.7 to 6.9 M km2, 1200 5.5 to 5.7, 1500 9.2 to 6.0, 1765 5.8
  to 5.7. The 1500 drop is the middle continent's coast, not Acrola: the
  colonists there (1400-1700) were named "Pre-Isarian" (a Passonin daughter)
  only because the export matched a small coastal language to DJ's 24 pixels
  of Isarian; in this run that line is "Pre-Aplasian Creole", which writes
  Saetnde. Which script those colonists wrote is open (the script maps are
  moving to follow DJ's rulers maps).
- **A matching fix that came with it** (`export::MATCH_MIN_SHARE` = 5%): a
  run language matches a chart language only if at least 5% of its people
  live on DJ's drawing of it. With the pull, the 7.9 M km2 language of the
  Nia colony first came out named Isarian, for those 24 pixels at its tip,
  and its script map turned Passonin. With the rule it is "Nia Alqiran"
  again; 204 chart languages are still named, and the scores are unchanged
  (they use their own matching, `score.rs`).
- **Cost:** fewer refuges (6.6 against 8.1 M km2) and 38 against 49 older
  peoples alive in 1765. A stronger pull (shift 0.006, spread 1.5) brought
  Arten's 1550 land to 92% but cost 8 of DJ's languages (158 of 192) and
  more refuges, so it was not taken.
- Pictures: `data/sim/steered/family-pull-before-after.png` (600 and 1200 AFA,
  Acrola, unknown land not faded: `render <run> <year> <png> --plain`).
- Dials on the command line: `--family-pull`, `--family-pull-shift`,
  `--family-pull-spread`, `--family-pull-from`.

## How 1765 is made uniform (DJ, 18 Dec 2026)

- **Rule: a modern map shows national languages with accents.** Inside a
  modern state, regional differences are accents of the one national
  language. A patchwork of small languages belongs to maps from a couple of
  centuries earlier. DJ: 1765 Andah looks like Earth in 2015; the more
  developed a place, the more uniform; small languages survive mainly in less
  developed and uncolonised land.
- **Modern states** (both runs): from 1600 (`modern_from`), every state pulls
  its people's speech toward its capital's, rising to `modern_pull` by 1765.
  Speech also levels less across a state border, falling from 0.6 to 0.15 of
  the usual rate, so chains break at borders as the Dutch-German chain did.
- **Years under civilisation** (DJ's idea): each place counts its years under
  any state, whichever one ruled it (`civ_years`). It counts as fully
  civilised at 1,500 years (`civ_mature_years`). Long-civilised land:
  - levels its speech up to twice as fast;
  - shifts to its rulers' language faster;
  - takes the national language fully.
- **Settled and colonised land counts as developed:**
  - land that was empty when a state first took it (Gaeiya before 1500);
  - land under a settler (S) state;
  - land ruled from another landmass (a colony).

  DJ: colonised regions are uniform; diversity stays mainly in uncolonised
  ones. Grey land counts half: an Advanced Culture is unknown to historians,
  not undeveloped.
  Settlers bring their language whole, as in the Americas and Australia. 200
  years of settlement makes a place fully developed (`settled_years`,
  `development()` in `sim.rs`).
- **Steered run:** each place is pulled to DJ's 1765 language, more strongly
  the more developed it is. Developed land is held to his language exactly;
  the least developed is pulled at 80% strength (`world_dialect_pull`), so
  more of its own small languages survive.
- **Accents** (export): a living language gets `accentOf`, and is drawn
  without a border inside the national language, when all three hold:
  - it lies 60% or more inside one 1765 state;
  - it is of the same family as that state's biggest language;
  - its land is 60% or more developed.

  Languages of other families stay languages, like Basque in Spain.
- **Result** (steered 1765): the north continent comes out uniform.
  Languages per million km² by development:

  | development | languages per million km² |
  |---|---|
  | lowest third | 15 |
  | middle third | 13 |
  | top third | 11 |
  | fully developed | 7 |

- **These factors are first guesses**, to be checked against maps of Earth:
  0.7 + 0.6m on shift, 1 + m on levelling, 0.7 + 0.3m on capital pull,
  0.5 + 0.5m on the modern pull, and 200 years to settle.

### Against Earth

Earth figures are from Glottolog (`glottolog-cldf` languages.csv, fetched
19 Dec 2026). They count languages only: sign, artificial, unattested,
unclassifiable and bookkeeping entries are left out, and living and extinct
languages are counted together. Land areas per macroarea are rounded.

| Earth (Glottolog) | languages | per million km² | families incl. isolates |
|---|---|---|---|
| Africa | 2224 | 73 | 54 |
| Eurasia | 1770 | 33 | 39 |
| Papunesia | 2136 | about 700 | 127 |
| Australia | 355 | 46 | 34 |
| North America | 693 | 28 | 76 |
| South America | 622 | 35 | 109 |
| all | 7800 | 57 (42 without Papunesia) | 421 |

| Andah (blind run, `andah-sim earth blind`, after the ground change) | 0 AFA | 1500 | 1765 |
|---|---|---|---|
| languages per million km² | 33 (27 with drift 0.025) | see `earth` | see `earth` |
| languages under 10,000 speakers | 54% | 43% | 43% |
| biggest ten languages' share of people | 12% | 20% | 34% (steered: 37%) |
| families spoken (DJ's + older peoples) | 12 + 322 | 13 + 205 | 13 + 146 |

- **Density before modern times is like Eurasia's.**
  - Andah has 33 per million km² in 0 AFA, against Earth's 33 in Eurasia and
    73 in Africa.
  - The ground change first lowered it to 27. Raising `drift` from 0.025 to
    0.028 restored it.
  - This cost some fit with DJ's 1765 map: blind world 28% instead of 34%;
    steered 167 of 192 instead of 170 at that step (171 at the night's final settings). Before 1765 DJ leaves the choice open,
    so Earth-likeness won.
  There is no hotspot like New Guinea, because the run has no place where
  people stay put in small valleys for 40,000 years.
- **Big languages:** in 1765 the biggest ten hold 26% of people in the blind
  run and 35% in the steered run. On Earth today, the ten biggest by
  first-language speakers (Mandarin to Vietnamese) hold about 38%
  (Ethnologue-style figures from memory). The blind run fell from 34% when
  `drift` went up to 0.028.
- **Families: the steered run keeps only DJ's 14.**
  - The blind run keeps 150 to 330 older families and isolates. Earth has
    about 420.
  - The steered run keeps only DJ's 14, because his family map gives every
    place one of his families.
  - On Earth, about 400 small families survive in the same less developed land
    where small languages survive. A question for DJ: may some unnamed older
    families survive into 1765 inside his big families' land?
- **Dialect chains:** at borders between languages of the same stock, the step
  in speech is under half a language's width at 53–55% of borders before 1500.
  The median step across a border is only about 1.4 times the step inside a
  language. This makes them chains, like pre-national Romance, West Germanic,
  Slavic and Arabic.
- **State borders sharpen in modern times.** This is the step in speech across
  a state border, divided by the step between neighbours inside a state:

  | year | ratio |
  |---|---|
  | 2000 BFA | 1.8 |
  | 0 AFA | 1.9 |
  | 1000 | 2.2 |
  | 1500 | 2.0 |
  | 1700 | 2.5 |
  | 1765 | 4.4 |

  Before 1600 a border is a soft seam in a chain. By 1765 it is a clear
  break, as between Dutch and German today.
- **Lifespans and stages.** A language whose speech has moved three
  language-widths from where it began becomes a new stage of itself, as Old
  English became Middle English (`LangParams::stage`, `how: "stage"` in
  `languages.json`). Before stages, the larger half of a split kept its name
  forever, and mid-sized languages lived a median 3,800 years. With stages,
  languages that ended lived a median of:

  | size at peak | median life | middle half |
  |---|---|---|
  | under 20,000 km² | 800 years | 500–1300 |
  | 20,000–200,000 km² | 1,400 years | 900–2100 |
  | bigger | 1,000 years | 500–1800 |

  Earth's Latin to Old French took about 800 to 1,000 years, and Old to Middle
  English about 400 years. The factor 3 was chosen from these lifespans.
  Stage births rise in the 1700s (about 250 to 385 a century, against about
  200 before). This is the modern national pull moving whole languages at
  once, like Earth's "Modern X" stages.

### The sound and word change (JavaScript engine, read-only check)

`npm run scorecard`, 19 Dec 2026, nothing changed. Living leaves per family:

| family | core homophony % (Earth ≤ 15) | all-word homophony % (≤ 20) | irregular core % (≤ 20) | blind regularity % |
|---|---|---|---|---|
| Dahen-Kino | 32.1 | 32.8 | 5.4 | 72.3 |
| Alzuria-Ayuman | 22.6 | 24.5 | 14.7 | 60.8 |
| Arten | 33.4 | 35.2 | 10.3 | 48.6 |
| Casa-Mahean | 29.5 | 24.7 | 5.9 | 66.1 |
| Zanalaric | 37.2 | 37.4 | 13.8 | 84.2 |
| Tabber-Nij | 19.0 | 22.2 | 5.1 | 68.3 |
| Kuhn | 30.9 | 20.7 | 8.3 | 89.7 |

- **Fails: homophony.** Every family is at 19–38%, against Earth's 15% or
  less. Words are short: about 2 syllables, and 16–47% are one syllable. The
  homonym repair (`therapy.js`) does not do enough.
- **Passes:**
  - irregular core words (1–15%);
  - inventory sizes (Earth's WALS bulk is 20–37, PHOIBLE-style).
- **Marked sounds pile up.** 22 of 180 family-and-series cells are at 80% or
  more of the leaves.
  - Dahen-Kino: palatal affricates 88%, schwa 91%, h 95%, tone 100%.
  - Tone is gained 34 times and lost 7 times (4.9 : 1, against 0.7–3).
- **Integrity:** there are no frozen living parents. Alzuria-Ayuman has 5,860
  learned words identical to the native word (target 0).
- **Blind regularity** is the comparative method on four leaves. The scorecard
  gives about 52% as its ceiling here, so it is for information only.

## Self-review (19 Dec 2026): what went wrong and why

Written for whoever improves this next.

1. **The 1765 map came out too fragmented, and I asked DJ instead of
   reasoning.**
   - The language finder cut the dialect field into pieces of a fixed width
     (`radius`) at every date, and had no idea of standard languages. So 1765
     looked like a medieval map.
   - Earth answers this outright: modern states make one language everyone
     learns, and what differs inside them are accents. I offered DJ "many minor
     languages inside yours" as an option, and he rightly rejected it.
   - **Lesson:** when Earth answers a question, apply Earth and say so. Ask DJ
     only what is his lore.
2. **The development change briefly undid DJ's fix.** Adding "development"
   with `world_dialect_pull` 0.35 raised the steered 1765 from about 790
   languages to about 1,550 (135 of 192 matched). Colonies counted as
   undeveloped, which is the opposite of what DJ said. Counting colonies and
   settled land as developed, and pulling the least developed land at 0.8,
   brings it back to about 870 languages, with 161 of 192 matched. The
   numbers moved between messages to DJ, and the thread says so.
3. **I tuned on the scores I report.** I chose `radius`, the capital pulls,
   `drift`, `world_dialect_pull` and the development factors while watching
   the blind and steered scores. The blind run is not fully blind, so treat its
   figures as an upper bound.
4. **The Earth figures were from memory at first.** Density and families now
   come from Glottolog. Speaker shares and lifespans still have no sourced
   Earth figure.
5. **One language width for all of history.** A fixed `radius` makes
   "language" mean the same amount of difference in 8000 BFA and in 1765, and
   accents are handled only at export. A better finder would use
   mutual-intelligibility thresholds and count a standard with its dialects as
   one language.
6. **Development is a proxy.** "Years under states" and "settled" stand in for
   schooling, roads and print. India and Nigeria have long been under states
   and stay diverse; this model would make them uniform. A literacy or print
   term would fix that, taken from DJ's event boxes if they date printing or
   schools.
7. **Steering hides a weakness on families.** In the steered run no older
   families survive into 1765, because DJ's family map is applied everywhere.
   On Earth about 400 small families survive.

## Known weaknesses (next steps)

- **Late splits:** the steered run makes many splits from 1550 on as it draws
  DJ's 1765 borders. Earlier dates are the run's own; `canon-dates.json` marks
  which.
- **Placeholder names:** older peoples outside DJ's families still have
  placeholder names (no engine words exist for them). The invented names are
  two-word compounds from a relative's basic words, not derived by the engine's
  sound changes.
- **Contact batches are not fed to the word engine** (held for DJ).
- **Homophony** in the word engine (above).

## Colonies (DJ, 20 Dec 2026)

DJ: "imagine America in 1777 when it got independence. It made its own
version of English and it branched off at that point. That is the same thing
that happened in most of the colonies that gained independence in atirha,
Besides the ones that happened in the past 150 years, those ones stay the
same."

- **Where the dates come from.** Only the yearly maps. The bracket tags, such
  as (Em) and (Ta), mark whose colony a place is. A colony's independence is
  the first map after its tags stop. Nothing is invented. The words come from
  two readers:
  - `ocr_labels.py`: Windows OCR, every map from 1100 to 1765, written to
    `data/sim/map-labels.json`.
  - `find_tags.py`: OCR reads (Em) well but misses most (Ta). It skips both
    (Ta) under Upper and New Misos in 1500, however the picture is cropped.
    So tags are also found by shape: two black brackets of one height on one
    line, with the letters between matched to the codes OCR did read. Output
    goes to `data/sim/map-tags.json`. Where both readers saw the same tag,
    they agree on 3,247 of 3,265 (99.4%).
- **`src/colonies.rs`.**
  - A tag belongs to the name beside or above it, else to the place it sits on.
  - DJ confirmed nine tags (18 Dec 2026): Em Emara, Ea Easuhrua (Easuhura
    on the maps), Me Merela Sta, As Ashain, Ka Ast-Kauria, Ku Kuwana,
    Pr Praesyu, Ly Lycroa, Io Ioith (`DJ_TAGS`). The mother's civilisation is
    the one holding most of his 1765 country of that name, or, for a country
    gone by 1765, the one most often ruling where its name is written.
  - **Read from the maps** (20 Dec 2026, not DJ-confirmed; DJ: "look at the
    map"): `MAP_TAGS`, each with its evidence (map year, what the tagged land
    shows). No legend explains the codes; the legends list civilisations
    only. A code stands when the tagged land has the candidate's colour or
    borders it, no other state of that colour has a name starting with those
    letters, and the wiki's colony pages agree where they exist: Ta Taval,
    Ar Areoix Lie, Am Amcha, Es Estijan, Si Siana (from 1560; earlier (Si)
    tags are on Sivoso Empire land and are not read), In Inania, Su Sunsokua,
    Ga Gaeiya, Ac Acrana, Ve Verusa, Ya Yaxuto, Er Erkizil, Se Seytinemas
    (the old guess, Selaja, was wrong). The crops are in
    `data/sim/colonies/tag-evidence.png`.
  - **Unsettled** (`UNSETTLED`, not read): (Tr), 1340-1555, small posts in
    Taval's pink (#e72372) on the west continent's north coast. No state
    named Tr... has that colour in those years. The old guess, Trian, is red
    and first appears on the maps in 1630. Ask DJ.
  - Any other code's mother is still a guess: the country whose name it
    starts, among DJ's countries and the colonial powers on the wiki's board.
    `andah-sim colonies` lists all three groups, to ask DJ.
  - Land counts as a colony only when it lies on another landmass than the
    mother's home. Home is the landmass where the mother had most land
    before 1300.
  - A 1765 state is a colony when 3 or more of its cells were tagged on 3 or
    more maps.
  - An untagged state is joined to a colony when it has the colony's colour
    and sits on its landmass, and the colony is tagged on half its land on
    10 maps or more. Nia and Andsaudare are joined this way: they were
    settled from Taval's colonies after the tagged years.
- **`export.rs`.** Colonies of one mother on one landmass form one group, as
  long as all of them branch or all of them stay. The colonisers' language
  is the chart language DJ paints over most of the group that is also
  painted in the mother country.
  - **Independence before 1615:** the group's main run language becomes a
    daughter. It is named "<Colony> <Language>", born at independence, with
    the mother's language of that time as its parent. Its other languages
    are accents of it.
  - **Independence later, or still tagged in 1765:** the colony keeps the
    mother's language as "Colonial <Language>", an accent of it.
  - The list is in `data/sim/steered/colonies.json`.
  - **Colonies change owners** (DJ, 20 Dec 2026: "Colonies can change owners"; Deschon and Yoprioq "were ashainian, but became emeran later after the red war"). A colony carries `owners`: (mother, from, until) periods. The maps give them where one tag follows another on the same land (another owner within `SWITCH_GAP` = 30 years of the last tag; an owner 150 years later is a new colonisation, not a change; two owners overlapping by more than 5 years are concurrent and only the main one counts). The mother fields, independence and branching are the LAST owner's. A state held as a colony in the 30 years before passes to a tag DJ confirmed even on that mother's own landmass (Emara took over South Acrola from Kuwana/Ashain; the overseas rule alone had hidden her tags there). A merged state with several tags is owned by the first overseas one (before, the first tag, which could be a neighbour's). In `export.rs` a colonial language is named for the mother of the time (`Colonial <mother's language>` of the owner when it was last spoken; living ones the last owner's, which is also their `accentOf`); `colonyVarieties` on a language and `ownerVarieties` in colonies.json list the variety by owner where they differ.
  - **`data/sim/colony-overrides.json`**: DJ's corrections, his words quoted, winning over the maps: the colonies named, their owners by tag code and the map year each took over, and optionally `independence`. First entry: Deschon, Yoprioq (and Risse land at 812,268): Ashain from 1650, Emara from 1695 (the first map after the Red War, 22 May 1688 - 3 Dec 1695 on the wiki, and the first with (Em)).
- **Not handled:**
  - Colonies on the mother's own continent are left out by the overseas
    rule. The wiki's board lists Candenat, Migoku and Ihner under Emara,
    1711-1719.
  - "(Me)" is read as Merela Sta. That is the only country DJ names with "Me".
  - "Gaeiya Emaran", "Nia Alqiran" and the like are descriptive names, not
    lore.

## Script maps (DJ, 20 Dec 2026)

```
../target/release/andah-sim scripts steered   # a few seconds
```

`sim/src/scripts.rs` draws, per century, which script each place wrote in,
to `data/sim/<run>/maps/scripts/` (a PNG per century, `scripts.gif`,
`index.html`, `scripts.json`). Each cell's run language is mapped to the chart
(as `cities.rs`), then to the chart stage alive that century, then to its
script in `data/history/script-history.json`. Hue = root script; pale = no
script; faded and hatched = unknown to Andah's historians. The GIF spends
120 ms on each century before 0 AFA, 300 ms to 800, 700 ms after and 3 s on
1765 ("the old parts take so long"); `scripts-small.gif` is the same at
640 px wide, made with PIL from the century PNGs.

**Writing in a state is the state's.** DJ, on 400 AFA's Sakernlesi land
(lon -137, lat -11): "was there no writing here? this is a major population
centre". Before steering starts (1300 Ayuma, 1550 world) the run's languages
there are its own inventions, unmatched to Sakernlesi, so the land showed as
unwritten though Sakernlesi wrote Quian script from 1250 BFA. On Earth the
literate class writes the rulers' script even where commoners speak something
else: Latin across Roman Gaul and Hispania, Aramaic in the Achaemenid
chancery, Chinese characters across the Han. So a cell inside a civilisation
on DJ's own rulers map (the latest yearly map at or before the century; grey
and white land is not a civ) writes the script of that civ's language
(`data/history/civs.json`, taken to the chart stage alive that year) when that
language writes that year, with the reason `rule`.

A people that already writes keeps its script under foreign rule when that
script is its own (`own`), its colonists' (`colony`), its faith's
(`religion`), or one script-history.json already gives it from a ruler
(`rule`): the Roman East kept Greek, Egypt Demotic under the Achaemenids, the
Ottomans' Christians Greek, Cyrillic and Armenian. Only unwritten land and
scripts held through `family` or a `neighbour` give way to the ruler's.
The faded treatment is unchanged: every ruled cell is inside a civ on DJ's
map, so known (the run reports any ruled cell it thinks unknown; there are
none).

At 400 AFA DJ's spot is the Sursian civ; sursian is born 800 AFA, so the
civ's language that year is its parent sakernlesi, which writes Quian
proto-writing. `scripts.json` records each century's rulers map year and
`switched_to_rulers_km2` (land that wrote another script before). Measured
against the old maps (`rulers-before-after.png` shows 400 AFA, 200 BFA and
1200 AFA): newly written land is about 1.2-1.7 million km2 a century from
1200 to 500 BFA, 3.5-4.4 million from 200 BFA to 600 AFA, 4-9 million from
700 AFA on (400 AFA: 49.2% -> 53.0% of inhabited land; 1765: 94.5% -> 99.4%).
Land switched from a family or neighbour script to the ruler's is under
0.5 million km2 a century before 500 AFA, and large late: 12.3 million in
1100 (Kaastini over Dahen, Casan and Osnealan writers), 32.9 million in 1700
and 19.5 million in 1765 (largest: Valossians, Saetnde -> Old Passonin,
7.9 million; both Alzurian-line, so the hue barely moves).

**DJ's 13 notes (21 Dec 2026)** changed the rules after the cell pass, in this order:
the 130-year clock counts years under the same SCRIPT, not the same ruler (New Ayre
flickered back to Saetnde when the Valossians took over from the Passonians, both
writing Old Passonin); a colony on the maps (`colonies::build`'s owners) writes its
colonisers' script at once where its speech had none or only a family or neighbour
script, and keeps it after independence; a colony's script with no home left gives way
to the ruler's; a civ standing 300 years whose language writes nothing takes the script
most written on its borders (Carraam); one language writes one script in a civ (its
majority there); in 1765 each of DJ's countries writes its official language's script
except where a people writes its own (Yihnurda). A rule that proto-writing gives way
to a full script in its state was tried and dropped the same day: the "proto-writing"
lines are the roots of Areoix Lie's and Dahe's own scripts, which it replaced (DJ:
"Areoix Lie and Ztesh keep their scripts"; "where did Dahen go?"). A native people of
another family, there before the colony, keeps its script under colonists. The
Ayuman "Sursians" (515-690) were matched to Quia's Sursian by name; civs.json now
gives them Femere. `ANDAH_PROBE="year:lon:lat[:tag],..."` prints how places got their
script and the land round them, and writes nothing.

## Reading the yearly maps: a fix (20 Dec 2026)

`prep::read_frame` dropped any colour within 14 of the sea's blue as sea, and
any colour darker than r+g+b 200 as a border line. Some civilisations' own
colours fall inside those ranges:

- near the sea's blue: Emaran (#7a99c9, #7795c6) and Ezmeh;
- dark: Ealdorii, Rozush, Kaalsites, Kaaldrai, Mahea and Riia Ros.

So Emara itself read as no state. DJ: "It's an emeran state??? Emera is the
state there."

A colour that `civ_of.json` names for that year is now always a
civilisation. `build-years.py` already did this. The fix changed 871,516
cell-frames in 583 of 636 maps, and 4,983 cells in 1765. Emaran gained
351,847 cell-frames, Rozush 253,301 and Ealdorii 224,865.

`sim::home_masses` now takes a people's home as the landmass where it had
most land before 1300. Previously it was the landmass with most land over all
maps, which put the Passonians' home in their colony.

## Files

| File | What |
|---|---|
| `src/grid.rs` | the grid, land cells, paths |
| `src/prep.rs` | reading DJ's yearly maps (polities, by black borders and colour), religion maps, climate |
| `src/chart.rs` | the chart (read-only) and the three test maps |
| `src/config.rs` | `config/*.json`: homelands, events, styles; canon cities |
| `src/sim.rs` | the simulation; all knobs in `Params` |
| `src/langs.rs` | finding and tracking languages |
| `src/score.rs` | scores against DJ's maps |
| `src/export.rs` | `data/sim/<run>/` |
| `src/colonies.rs` | colonies and their independence, from the maps' bracket tags |
| `ocr_labels.py`, `find_tags.py` | the words and the bracket tags on the yearly maps (`data/sim/map-labels.json`, `map-tags.json`) |
| `src/render.rs` | maps; `data/sim/<run>/maps/century/` has one half-size map per century from 2000 BFA |
| `sources/` | DJ's maps sent in the thread, and the family-map legend |

## A second independent run (19 Dec 2026)

`run --steer --seed 2026 --name steered-b`, against the main run (seed 1765), same code:

| | seed 1765 | seed 2026 |
|---|---|---|
| family match 1765 | 91.0% | 90.6% |
| Ayuma 1565: DJ's land in its matched language | 97.9% (56 of 60) | 97.6% (57 of 60) |
| world 1765: DJ's land in its matched language | 73.7% (164 of 192) | 72.1% (162 of 192) |

How alike the two runs are (`compare steered steered-b`): the same family or people on 5% of land in 8000 BFA, 52% in 0 AFA, 70% in 1500, 93% in 1765; about half of each run's languages have a match in the other before 1500. The steering holds the end; the deep past is the simulation's own invention and differs from run to run, as it should where nothing is known. Pictures: `data/sim/second-run-2000_0_AFA.png`, `data/sim/second-run-3000_1000_AFA.png` (top seed 1765, bottom seed 2026).

## Trade pidgins (DJ, 20 Dec 2026: yes)

Simple mixed languages at busy ports before Lastnu (c.1700). Proposals only; nothing goes on the chart.

```
target/release/pidgins ports                                           # data/sim/pidgins/ports.json
node --max-old-space-size=12000 sim/node/extract-pidgin-inputs.mjs     # inputs/<id>@<year>.json (the word engine, read-only)
target/release/pidgins build                                           # <id>.json, index.json (andah_engine::contact::pidgin)
target/release/pidgins render                                          # map.png
```

A port is a coastal canon town (the land grid's coast cells, `sim/cache/land.bin`) whose language had sea contact
(`data/cache/years/contacts.json`, kind sea) with two or more chart languages of other families at once, none ruling
the others that century (no superstrate batch in `data/sim/steered/contact.json`). Ports are ranked by each language's
whole people that century (`city-languages.json`; `size` in ports.json); the best eight are kept, one per host language
and per 40 cells of coast, and not the same meeting seen from the other shore. Who gives the words is weighed by
presence at the port (`weight`): each language's coastal towns that century, people / 1e5 / (1 + km to the port / 300)
(a gravity model of trade; `towns`), plus 1 for the host (its port town counts at distance 0) and, for a trader, its
sea contact 1 / (1 + km/300) times the share of the pidgin's years the contact lasts (`lasts`). Earth: Russenorsk,
Chinook Jargon and Hiri Motu took their words from the parties at the site, not from the biggest nations behind
them, so Silka's host Trian, not Dahen 1,700 km away, is its lexifier. Words over three syllables are clipped to two
(or three) as Earth's pidgin words are short. `build` also lists the creole proposals (`data/sim/creoles`, run that
first) on the same coast: one born after the pidgin began with the same lexifier line gets the pidgin as its
`earlierStage`, and the pidgin a `laterCreole` (none qualify in this run: the nearby creoles are older or have
another lexifier; each pidgin's `creolesNearby` says why).
The pidgin itself (lexifier, the common core of the sounds, multifunctional words, grammar, sentences, the loans it
leaves) is `js/engine/contact/pidgin.js`, ported to `engine/src/contact/pidgin.rs` (0 diffs); the method and its
Earth sources are in the JS module's note. Shown in the app at Views > Contact > Trade pidgins.
