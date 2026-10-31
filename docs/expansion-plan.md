# Expanding the scope (DJ, 31 Oct 2026)

DJ asked for the scope to grow ("you aren't really expanding the scope very much") and picked these from a list of sixteen. Each is a piece of its own; they are done in the order below, each committed when it works, and the list is kept up to date as they land.

## First: rerolls are cheap (DJ, 31 Oct 2026)

"All the names of the cities and people and all that I will change depending on the language, also I will reroll the language to try and get sounds that sound better to me ... I don't want to have to do that and then it takes like two hours for everything to regenerate according to the new language, try and make sure that it's all able to change easily." Nation names stay (perhaps a few changed).

- **A Reroll on any language box**: on a family's root it rolls the whole family anew; on any other box only that language's own sound changes (and so its descendants). Kept in the chart (`reroll`, a count), undoable like any edit, and "back to the first roll" removes it.
- **Every build redoes only what changed**: the views, the gazetteer and the scripts are cached per family (or per script line) by a fingerprint of what they were built from, so after a reroll only that family is rebuilt; the fonts already rewrite only what changed. One command (`npm run refresh`), and the server runs it by itself after a reroll.
- **Everything new is live**: names, calendars, inscriptions, artefacts and texts are worked out in the app from the language as it now is, never stored, so a reroll changes them at once.
- **Names follow the languages**: DJ renames cities and people to fit; the tools propose names in the language, and the canon spelling is what changes, not the language.

## DJ's picks

**Small, first**
1. A faster language panel: it took up to two minutes on the laptop, partly because it prepares every word-sign script up front.
2. The printable dictionary and its CSV in script, as the table on screen.
3. The grammar sketch (`scripts/lang-export.js`, Markdown) gains a Writing section and the language's place names.
4. Lastnu's words rebuilt from the corrected source languages (the builds derived languages unlike the app's from 29 to 31 Oct). This changes modern loanwords in every family; the scripts stay locked.
   **Lastnu as DJ means it** (31 Oct 2026): "kind of built like Esperanto is, where it's a mix of different languages, but it's based on one kind of, and is made to be simple and easy for lots of people to learn." **Based on Lycroan** (most roots from it, as Esperanto's are mostly Romance; the other sources a minority), and **a full language**: a whole dictionary from its sources, a regular grammar with no exceptions (endings that mark noun, adjective and verb, as Esperanto's -o, -a, -i; plural and tense by one ending each), spelled as it is said, five vowels and plain syllables, usable in the translator and written in its script. Every family still borrows its modern words from it.
   **Lastnu is the language everyone uses** (DJ, 31 Oct 2026): "many things will go into that language and then back out into others, like the word for Internet ... everyone will copy it from that one. It may have originate in one language and then add to it." So a modern word has a road: born in the language of the people who first made or named the thing (or coined in Lastnu itself from its own roots), taken into Lastnu and fitted to its sounds, then borrowed from Lastnu by everyone else, each fitting it to its own sounds (as sushi went Japanese, English, the world; as internet went English to everyone). The dictionary and the word biography show the road.

**Hearing and seeing the languages**
5. **Hear the languages**: a speech synthesizer in the app, driven by the IPA (formants, noise, bursts, nasals, tone as pitch), no packages, so any word, sentence or name can be played.
6. **Watch it written**: words drawn stroke by stroke in their script, in each script's own pen and stroke order.
7. **Artefacts**: street signs, banknotes in lahn, stamps, coins and passport covers for each country, in its language and script, printable.
8. **Inscriptions through time**: a stone, coin or manuscript inscription for any place and year, in the language and script of that moment.

**Names**
9. **Meanings of canon names**: DJ's canon city names split into the language's own words where they fit, as etymologies for the wiki.
10. **People's names**: given names, surnames and patronymics by culture and era, with each family's naming customs (a whole football squad for a country).
11. **Calendars and numbers**: month and weekday names, dates (BFA/AFA) and numbers written out in each language and script.

**Deeper languages**
12. **Living dialects**: regional dialects across each country from its cities, isoglosses on the map, names said the local way (the roadmap's open gap, dialect continua).
13. **Longer texts**: a news article, letter or story in any language, set in its script like a printed page.
14. **A family etymological dictionary**: printable, per family: each proto-root, its reflexes in every daughter, the laws between.

**The translator, at full size** (DJ: "expand the dictionary to like huge proportions, I want to basically be able to type a sentence and have it in that language and in that text, like a proper translator")
15. A dictionary large enough that ordinary English translates whole: measure what the translator misses on a large body of everyday English, then grow the concept list to cover it (new entries `wider: true`, so no older word changes; `docs/dictionary-depth.md`, the stability rule), and words the language still lacks are made as a real language makes them (a compound, a derivation, a calque, a loan) rather than left in angle brackets. Every translation is written in the language's script.

## Not picked (for later, if wanted)

Words in script in Word across the tree and Era snapshots; a canon-name gap report page; Specimens through time; a printable specimen book; names in DJ's own style; a course per language; a sound-change sandbox; words travelling on the map; literacy and print; a city's signs in 1765.

## Decided on 31 Oct

- Nothing is pushed to GitHub without DJ's word; commits stay on the laptop.
- The scripts as rebuilt from the corrected languages are kept (228 signs added for sounds the app's languages have, 272 dropped, their locked shapes still in the lock).
- Canon city names that need sounds their language lacks are only reported for now (Views > Place names, "where the names and the languages part").
