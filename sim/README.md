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
target/release/andah-sim prep            # read DJ's maps into sim/cache (about 30 s, once)
target/release/andah-sim targets         # read the test maps (DJ's 1565 Ayuma, 1765 commoners, family map)
target/release/andah-sim run             # the blind run: scores printed, nothing written
target/release/andah-sim run --steer --export   # the steered run, written to data/sim/steered
target/release/andah-sim run --export --seed 7 --name blind-7   # another independent run
target/release/andah-sim who 1765 392,229       # who rules a grid cell in a year
target/release/andah-sim ayuma-cmp steered      # the run's Ayuma languages beside DJ's, as a picture
```

A whole run takes about 15 seconds. Needs DJ's source folders under
`Documents/` (yearly maps, religion maps, the Victoria 3 mod's climate map).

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
  until neighbouring languages are clearly different. Everything before is
  still the run's own.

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
  - `placeholder`: "<nearest canon town> speech", still to be named properly.
- `contact.json`: dated contact, one batch per century per pair of languages.
  Kinds are substrate (people who shifted), superstrate (rulers) and areal (a
  lasting minority). This is meant to feed the word engine as many small loan
  layers instead of one big batch (DJ: words should "build up slowly from many
  sources"). It is **not yet wired in**: the engine's contact input is
  `data/history/contact.json`, and overwriting it needs DJ's go-ahead.
- `canon-dates.json`: proposals only. For each chart language the run matched,
  it gives when the language's own line began in the run, beside the chart's
  date. Late splits (1550 on) are mostly the steering drawing DJ's 1765 borders,
  so they are not real dates.
- `maps/`: labelled maps every 1000 years, every 500 from 3000 BFA, and at
  1200 BFA, 1560 and 1765. Colour is family (DJ's family-map colours), shaded
  by dialect, with language borders drawn.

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

## Results (18 Dec 2026; Params::default)

Five blind runs (seeds 1 to 5) and the steered run, plus two more steered
seeds (11 and 12):

| | blind (5 seeds) | steered |
|---|---|---|
| 1765 land in DJ's family (family map) | 60.8 to 61.5% | 96.8% |
| Ayuma 1565: DJ's drawn land in its matched language | 18 to 21% | 97 to 98% (set exactly at 1560) |
| Ayuma 1565: DJ's 60 languages matched over half | 14 to 17 | 55 to 58 |
| World 1765: DJ's drawn land in its matched language | 16 to 18% | 56 to 62% |
| World 1765: DJ's 192 languages matched over half | 33 to 42 | 124 to 130 |
| World 1765: run's land in languages lying inside one of DJ's | 66 to 70% | 99% |
| Languages alive in 1765 | 3800 to 4000 | about 1400 |

- **Runs barely differ from seed to seed.** The rulers on DJ's yearly maps
  decide most of the spread; the seed moves the dialects and borders.
- **Blind family fit by family:**
  - Alzuria-Ayuman 86%, Dahen-Kino 75%, Zanalaric 72%, Kuhn 90%;
  - Arten 37%: DJ's Arten speakers sit under Amarrans, an isolate's state, so
    nothing in the maps sends Arten there;
  - Ankusano-Elaian 21%, Tainabide 32%.
- **Years under civilisation** (DJ's idea, 18 Dec 2026). Each place counts
  its years under any state, whichever one ruled it (`civ_years`). It counts
  as fully civilised after 1,500 years (`civ_mature_years`). Long-civilised
  land levels its speech up to twice as fast, shifts to its rulers' language
  faster, and takes the modern national language fully. Land ruled only lately
  keeps more of its own small languages. This cost the blind run some fit with
  DJ's 1765 map (world 29% to 21%); the steered run is barely changed (166 of
  192). The factors (0.7 + 0.6m on shift, 1 + m on levelling, 0.7 + 0.3m on
  capital pull, 0.5 + 0.5m on the modern pull) are first guesses.
- **Rule (DJ, 18 Dec 2026): a modern map is national languages with accents.**
  Inside a modern state, regional differences are accents of the one national
  language. A patchwork of small languages belongs to maps from a couple of
  centuries earlier. Asking DJ whether to keep minor languages inside his 1765
  ones was a mistake: Earth already answers it. In the export, a living
  language that lies 60% or more inside one 1765 state, and is of the same
  family as that state's biggest language, gets `accentOf`. The 1765 map draws
  it without a border, inside the national language. Languages of other
  families stay languages, like Basque in Spain. In the steered run, 311 of
  586 living languages are accents.
- **1765 looks like Earth around 2015** (DJ, 18 Dec 2026). He was asked
  whether to keep many minor languages inside his 1765 ones, and answered no:
  modern states push one national language everyone learns, so developed
  regions are close to uniform. Small-language variety stays mainly where no
  state rules, and the north continent comes out uniform. In the code:
  - from 1600 every state pulls its people's speech toward its capital's, more
    strongly each year (`modern_from`, `modern_pull`; this applies to both runs);
  - the steered run holds ruled places to DJ's languages exactly;
  - unruled places are held at half strength (`world_dialect_pull` 0.5).

  With these settings the steered 1765 has 787 languages, 170 of DJ's 192
  match over half, and 82% of his drawn land is in its matched language.
- **The Ayuma 1565 dates are DJ's, not the run's.** Each Ayuma place is set to
  his language at the 1560 step.
- **Tuning was done while watching the scores.** `radius`, the capital pulls
  and `drift` were picked by looking at the blind scores and the Earth figures
  below, so the blind run is not fully blind to them.

**Against Earth** (`andah-sim earth blind`; Earth figures are present-day
Ethnologue-style values, from memory, so a rough guide only):

| | Andah blind run | Earth |
|---|---|---|
| Languages per million km² | 49 (0 AFA), 39 (1500), 31 (1765) | about 50 today; Europe and the Americas about 25 to 30; Africa about 70; New Guinea far more |
| Languages with fewer than 10,000 speakers | 50% (0 AFA), 43% (1765) | about half |
| Speakers of the biggest ten languages | 20% of everyone in 1765 | about 40% today, less before 1800 |

- Language density is Earth-like.
- There are no diversity hotspots like New Guinea or the Caucasus.
- Big languages are too few and too small.
- Mid-sized languages last a long time: median 3800 years, because the larger
  half of a split keeps the name. Earth's Latin-to-Romance kind of split takes
  about 1000 to 1500 years.

## Known weaknesses (next steps)

- The steered run makes many late splits (1550 onward) as it draws DJ's 1765
  borders. Earlier dates are the run's own.
- Older peoples' names are placeholders. The word engine should name them,
  as it does the old dialects.
- Contact batches are not yet fed to the word engine (see above).
- The sound and word change itself (the JavaScript engine) was checked
  read-only on 18 Dec 2026 with `npm run scorecard` and `lang-correspond`:
  - Core homophony is above Earth's 15% everywhere: 19â€“35% in the big
    families.
  - Blind regularity is below Earth's 80s for the big families: Arten 48.6,
    Alzuria-Ayuman 60.8, Casa-Mahean 66.1, Dahen-Kino 72.3. Dahen-Kino is up
    from 51.9 in October.
  - Irregular core words are in band.
  - Alzuria-Ayuman shows 5,860 loans identical to the native word, where the
    target is 0.
- Earth checks still to add: language density by region and the death rate
  of small languages.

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
| `src/render.rs` | maps |
| `sources/` | DJ's maps sent in the thread, and the family-map legend |
