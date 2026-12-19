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
- p = sum(w * shared * exp(-kappa d)) / sum(w); intelligibility = min(100, ctx * 100 * p^beta). kappa, beta and ctx (the lift of running speech over isolated words) are fitted together by grid search (kappa 0.1-8, beta 0.2-5, ctx 1-3; no parameter on a bound) on six of the eight Earth pairs: kappa 0.50, beta 1.80, ctx 1.15, rmse 6.6.
- Danish exclusion: Danish-Norwegian and Danish-Swedish are left out of the fit. Danish is a known outlier (Gooskens: tested intelligibility is far below what cognate distance predicts, because of reduced, opaque speech that the model does not represent); forcing them in biased every other pair 20-30 points low (fit on all eight: rmse 13.1, kept in summary.json as fit_all_eight). They are still reported, and the model overpredicts them (68 vs 42.5, 56 vs 26), which is the Danish effect. Danish-German stays in as the floor for unrelated languages; without it the five-pair fit runs to beta 0.3 and gives any pair with a few shared words about 30%. Spanish-Portuguese distances were not the cause of the old bias. The compound threshold (COMPOUND_T, default 0.4) does not touch the anchors; it moves within-family pairs at 50%+ (counts were 781 at 0.3, 887 at 0.4, 979 at 0.5 under the old fit).
- The scale: 100 = a dialect of the same language; 80+ follows almost everything; 50 = follows the gist with effort (about Norwegian-Swedish, tested 61-75%, down to Danish-Norwegian, 39-46%); 20 = catches words; under 5 = strangers. Across families the only overlap is common loan sources, so cross-family numbers sit near zero.
