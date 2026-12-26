# Earth check, round four (20 Dec 2026)

After round three, four rows of `earth-scorecard.md` read worse: numeral and noun 7 -> 22,
prefixing 15 -> 22, velar nasal 14 -> 20, tone 10 -> 15. The scorecard measures one world: the
default seeds. This note checks whether the four moved because of round three or because the
world was rolled again.

## Method

The same code was built as several worlds. `scripts/build-views.js --seed=N --out=...` rolls
every family again on another seed. `npm run typology -- --views=...` then scores each world
against WALS, one vote per genus. There are three code states:

- **round two**: commit 2f5b70fa, before round three. Five worlds: the default and seeds 2-5.
- **round three**: the branch at the start of round four, f312aa10. Three worlds: the default and
  seeds 2-3.
- **round four**: this round's two fixes (below). Three worlds: the default and seeds 2-3.

The figures below are raw distances from Earth (0-100), before the scorecard takes off the
sampling floor. Every world and every feature is in `earth-round-four-worlds.csv`.

| Row | round two, 5 worlds: mean [range] | round three, 3 worlds | round four, 3 worlds |
|---|---|---|---|
| Tone (13A) | 17.8 [13-24] | 20.3 [19-21] | 20.3 [19-22] |
| Velar nasal (9A) | 15.6 [8-20] | 20.3 [15-26] | 20.3 [16-26] |
| Prefixing and suffixing (26A) | 21.8 [15-26] | 23.7 [14-33] | 22.3 [14-29] |
| Numeral and noun (89A) | 9.6 [7-13] | 15.0 [4-27] | 13.7 [3-27] |
| Adjective and noun (87A) | 9.4 [5-20] | 13.0 [6-21] | 13.0 [5-22] |

**No round-three regression shows in any of the four: each is within the re-roll spread.** Round three's range overlaps round two's for
every row, and no difference in means is larger than about 1.3 standard errors. The scorecard's
jumps come from the default world rolling badly. Round three changed which words a language
has. The engine plans each stage's sound changes from the words the stage before left, so
changing the words rolls the sound changes again. That rolls again everything planned from
them: cases worn away, tone born, and the syntax drift.

One example of how much moves at once: in the default world, Alzuria-Ayuman's Proto-Misosn
branch drew adjective-before-noun this time. Thirteen languages then moved their numerals
before the noun.

The rows move by whole families. The velar nasal counts in Alzuria-Ayuman's 175 languages
show it. In the default world 17 of them have /ŋ/ at the start of a word. Under seeds 2 and 3,
in the same code, the count is 92 and 96.

## What is off Earth in every world (standing biases, not regressions)

- **Tone**: 37-48% of the genera have no tone; Earth has 58%. Andah has too much tone in every
  world.
- **Velar nasal at the start of a word**: 6-28% of the genera; Earth has 31%. The proto roots
  take their onsets from the evidence names, and none of the 2,485 names in `data/evidence.json` begins with "ng" (60 have it inside).
- **Prefixing**: weakly or strongly prefixing in 0-18% of the genera; Earth has 16%. Most worlds
  fall short. Of the fourteen families of more than one language, only Zanalaric draws person
  markers before the stem in the default world (`npm run character -- --all`).
- **Numeral before the noun, where the adjective follows it**: this one had a cause in the code,
  and it is fixed (below).

Tone, the velar nasal and prefixing are left for DJ to decide on. Fixing them means retuning the
typology gate, the proto roots' onset pools or each family's choice of affixes. Each of those
rolls every family's words again. Tuning them against one world would be fitting the noise
above.

## Fix 1: the numeral's pull runs both ways (syntax/drift.js)

Greenberg's Universal 18 pulled the numeral before the noun once the adjective stood there, at
0.25 per 1,000 years. Nothing pulled it back after the adjective moved behind the noun again.
So every spell of adjective-first order left the numeral before the noun for good.

Earth's counts are from WALS 87A by 89A (Dryer). They are quoted from a corpus test of
Universal 18; of the four, only the 251 was checked against wals.info/combinations/87A_89A.
The page would not serve the other counts.

| Adjective / numeral | NumN | NNum |
|---|---|---|
| AdjN | 251 | 37 |
| NAdj | 168 | 510 |

On Earth, 25% of noun-adjective languages put the numeral first. The noun-adjective languages
that put the numeral first, by world:

| | default | seed 2 | seed 3 |
|---|---|---|---|
| round two (seeds 2-5: 49%, 35%, 50%, 39%) | 56% | 49% | 35% |
| round three | 66% | 50% | 37% |
| round four | 57% | 44% | 35% |

The fix adds a pull back, for the numeral only (the demonstrative was already close to Earth).
Where the adjective follows the noun, a numeral before the noun moves after it at 0.09 per
1,000 years, against the 0.03 drift. That rate is chosen so that the noun-adjective side would
settle at 0.03 / (0.03 + 0.09) = 25%, Earth's share.

It lowers the share in all three paired worlds. It does not close the gap, because a family's
first numeral order is drawn once and then lasts for millennia. In the default world, Arten's
proto had its numeral before the noun when its daughters split, around 1931 BFA, and 44 of its
61 languages kept it there.

The 89A distance goes from 27, 14 and 4 to 27, 11 and 3 (mean 15.0 -> 13.7).

## Fix 2: therapy keeps a repaired word's standing (lexicon/replacement.js)

A word rebuilt as a compound to repair a clash (`therapy.js planTherapy`) was always made a
basic (`core`) word. Before, only the wider vocabulary's repairs (`planWiderTherapy`) had kept
their standing. So a loan, a derivative or a rare word repaired this way became a basic word.
Now every therapeutic compound keeps the standing of the word it replaces.

The scorecard counts homophony among the `core` words. These words had made that count look
lower than it was: basic words sharing a form went from 11.9% to 12.8%, and all words from 13.3%
to 14.1%. Both are inside their bands.

## Fix 3, which the new words needed: reading "and" back (text/readback.js)

In the new roll, Ukhdari's "with" became "and" as well, about 2750 BFA. The comitative grows
into "and" in about half of Earth's languages (Stassen 2000; WALS 63A). After that, Ukhdari
has one word for both.

The translator's reading-back took that word for "with" every time. So "The king came and the
people wept" read back as "king came with people wept".

Now such a word is read as "and" when three conditions hold:

- it opens a clause;
- it stands between two verbs;
- no other joining word, and no relative word, stands between those verbs.

Everywhere else it still reads as "with". "The king came with the people who wept" reads back
as "king people who wept with came".

**Checking it.** 47 living languages have one word for "with" and "and". The four longer
texts, plus four test sentences, were translated into each and read back, once with the rule
and once without (3,807 readings). 361 readings changed. In 359 of them the readings of "and"
and "with" now match the English, where before they did not. The other 2 change in some other
way, and none got worse.

## Files

- `earth-scorecard.md`, `.png`, `.svg`: regenerated, with round three's measurement (made
  again at f312aa10) in the before column.
- `earth-round-four-worlds.csv`: every feature's distance in all eleven worlds.
