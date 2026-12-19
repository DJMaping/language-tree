# How well a speaker of one living language could follow another

`cd sim; cargo run --release --bin intelligibility` (under a second). Reads data/views.json
(207 basic words with cognate ids; made 4 Nov 2026, same doc as the chart), data/languages.json,
data/history/positions.json, data/canon/country-shapes.json. Writes data/sim/intelligibility/:
pairs.csv, matrix.json (for the Understanding view), heatmap.png, map.png, chains.json,
summary.json, gloss-weights.json.

## Earth evidence
- Lexical and phonetic distance predict tested intelligibility: Gooskens 2007, "The contribution of
  linguistic factors to the intelligibility of closely related languages", J. Multilingual and
  Multicultural Development 28(6), 445-467 (Scandinavian; phonetic distance, Levenshtein over cognates only,
  correlates about -.8 with tested intelligibility). Gooskens, van Heuven et al. 2018 (MICReLa),
  "Mutual intelligibility between closely related languages in Europe", Int. J. Multilingualism 15(2),
  169-193 (Germanic, Romance, Slavic, 16 languages); Gooskens & van Heuven 2020 chapter (70 pairs, cloze test).
- Asymmetry: Danish is harder for Swedes than Swedish for Danes; Norwegian is the easiest for both.
  Delsing & Lundin Akesson 2005, tabulated by Gooskens & Heeringa 2014 (scores out of 10; words):
  Danes hear Danish 8.1, Norwegian 3.9, Swedish 2.9; Norwegians 4.6, 8.7, 7.5; Swedes 2.3, 6.1, 8.5.
  Schuppert & Gooskens: adults, Swedes hearing Danish 20-50%, Danes hearing Swedish 40-60%.
  Dutch-German cognates: Dutch hear German 50.2%, Germans hear Dutch 41.9%.
- Not found in a readable form this run (PDFs would not extract): the exact per-pair distances. The
  anchors' lexical and phonetic values in the code are approximate recollections (about +-5 points).

## Model
For listener L and speaker S, over the meanings both have (weights: 3 function words and commonest verbs, 2 common, 1 other, hand-set, no corpus):
- shared: same family and same root id (affixes ignored), or the same loan source; two compounds of one family count when their forms are within 0.4. `lex` = weighted share not shared.
- `d` for a shared word = weighted Levenshtein on segments (affricates and diacritics kept as one segment; substitutions cost by vowel height/backness/rounding or consonant place/manner/voicing, plus tone, length, aspiration, palatalisation, labialisation, ejective), divided by the longer word.
- Direction (asymmetry): a segment the listener's word has but the speaker's lacks (reduction) costs 1.3, an extra segment 0.8, and a heard segment outside the listener's inventory costs x1.25. The directions are justified by the Danish case (reduced, opaque speech) and listener inventory; the sizes are not calibrated beyond direction.
- p = sum(w * shared * exp(-kappa d)) / sum(w); intelligibility = min(100, ctx * 100 * p^beta). kappa, beta and ctx (the lift of running speech over isolated words) are fitted together by grid search on all eight Earth pairs (kappa 0.45, beta 2.05, ctx 1.05; rmse 13.1). Leave-one-out and a fit without the three Danish pairs are in summary.json.
- Finding: the eight anchors disagree in rank (Danish-Swedish tested 26 despite smaller distances than Dutch-German, tested 46). Fitting the five non-Danish pairs gives rmse 3.3 and puts Dutch-German 45, Spanish-Portuguese 50, Spanish-Italian 43 on target; Danish is the known outlier (Gooskens: reduced, opaque speech that cognate Levenshtein does not see). The earlier 20-30 point bias on the held-out pairs came from the Danish anchors, not from the Spanish-Portuguese distances. The compound threshold (COMPOUND_T, default 0.4) does not touch the anchors; it moves within-family pairs at 50%+ from 781 (0.3) to 887 (0.4) to 979 (0.5).
- The scale: 100 = a dialect of the same language; 80+ follows almost everything; 50 = follows the gist with effort (about Norwegian-Swedish, tested 61-75%, down to Danish-Norwegian, 39-46%); 20 = catches words; under 5 = strangers. Across families the only overlap is common loan sources, so cross-family numbers sit near zero.
