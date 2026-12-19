# andah-engine

The Rust port of `js/engine/**`, the Andah language engine. The JavaScript stays and is the reference. A module
counts as ported only when its Rust output is **byte for byte** what the JS writes, on real inputs, through the
parity harness below. There is no "close enough": a 1-ulp difference in one `Math.exp` reorders a weighted pick
three stages later, and a whole family comes out different.

The workspace (repo root `Cargo.toml`) has three members: `engine` (this crate, `andah-engine`, lib + bin),
`translator` (`andah-translate`, the translator port; it takes its rng from here) and `sim` (`andah-sim`).
Everything builds into the root `target/`:

```
cargo build --release                    # all three
cargo test  --release -p andah-engine    # the math fuzz (needs its data: see below)
```

`.cargo/config.toml` links the C runtime statically on Windows, as node.exe does. Leave it there: see `pow` below.

## What is here

| File | What |
|---|---|
| `src/rng.rs` | `js/engine/rng.js` exactly: `hash_string` (cyrb53's low word, over UTF-16 units), mulberry32, `derive`/`derive_js`/`derive!`, and the `Rng` helpers (float, int, bool, pick, pickWeighted, shuffle, sample, gaussian, lognormal, aboutInt, zipfWeight). One copy for every Rust port. |
| `src/jsmath.rs`, `src/fdlibm.rs` | `Math.*` exactly as V8 13.6 (Node 24) computes it. |
| `src/js.rs` | JS semantics: UTF-16 strings, `String(number)`, `toFixed`, `Number(s)`, default `sort`, `localeCompare`, object key order, `JSON.stringify`, and the serde helpers for JS shapes. |
| `src/types.rs` | The engine's data as serde structs: phonemes, inventory, phonotactics, lexicon entries, histories, rules, change sets, paradigm, syntax, `LangState`. A real language state read in and written back is the same text (23 languages checked). |
| `src/features.rs` | `js/engine/features.js` (ported, 0 diffs). |
| `src/phonology/phonemes.rs` | `js/engine/phonology/phonemes.js` (ported, 0 diffs). |
| `src/parity/` | The harness: one `<module>.rs` per ported module. |
| `tests/jsmath_fuzz.rs` | The math fuzz against Node's own answers. |

## The parity harness

For each module there is a JS exporter, `scripts/engine-parity/export-<module>.mjs`. It runs the JS module on
fixed and generated inputs (seeded through `derive`, so it is the same every run), including real languages
built exactly as the app builds them (`scripts/world.js`). It writes `{module, cases: [{fn, args, out}]}` to
`target/engine-parity/<module>.json`. The Rust side recomputes every case and compares the JSON text:

```
node scripts/engine-parity/export-features.mjs
cargo run -p andah-engine --release -- parity features target/engine-parity/features.json   # [--all] shows every diff
```

It prints the first differences (the path inside the value, the JS side, the Rust side), a count per function,
and exits 1 if anything differs. Current state:

| module | cases | differ |
|---|---|---|
| rng | 908 | 0 |
| features | 39,517 | 0 |
| phonemes (with `--lang casan,old-dahen`) | 5,336 | 0 |
| types (`LangState` round trip, 23 real languages; `--lang a,b,...`) | 23 | 0 |
| gender (5 real lexicons + 7,500 mutated words; every system and value list; batched) | 109 (32,599 words × 96 `genderOf` settings, 48 `assignGenders`, 120 `pronounGender` seeds) | 0 |
| parameters (3,000 `generateSyntax` draws; 13 real (Lastnu's too) + 5,000 generated and mutated syntaxes) | 23,136 | 0 |
| english (all five tables; 8 SUFFIXES rules × 12,892 words) | 14 | 0 |
| name-meanings (8 real languages: every canon city read in each, and 1,500 made names; batched) | 8 (16,744 names) | 0 |
| phrasebook | 3 | 0 |
| texts (`fillText` on every text and 3,000 generated ones) | 3,415 | 0 |

The data tables of english, phrasebook, texts and name-meanings' TOPONYMIC are generated from the JS by
`node scripts/engine-parity/gen-text-data.mjs` (rerun it after editing them in the JS). Big lexicons go into an
export packed (`scripts/engine-parity/pack.mjs`, `parity/pack.rs`): each phoneme once, forms as indices.
Known and not matched, on inputs the engine never makes: a noun with no `class` key that `assignGenders` (or "she"
or "it" in `pronounGender`) gives one gets it in `Entry`'s own place, where the JS appends it after `gender` (every
word the engine builds has a class); `fillText` reads a name like `{constructor}` from the JS object's prototype,
the Rust leaves it unfilled; Lastnu's entries (no `syllables`) do not read as `Entry`, so name-meanings and gender
are not checked on Lastnu.
Not yet portable: export/lexurgy (needs soundchange/rule's `segmentMatches`), lexicon/calendar and lexicon/people
(need phonology/phonotactics' `repairHiatus`, `syllabify`, `repairClusters`).

To add a module:

1. `scripts/engine-parity/export-<module>.mjs`: build cases with `run(fn, args, f)` from `plain.mjs`. It turns
   Maps into `[[k, v], ...]` and Sets into arrays, drops functions, and records a thrown error as
   `{"$throw": message}`. Cover the real inputs: languages from `scripts/world.js`, not only synthetic ones.
2. `engine/src/parity/<module>.rs` with `pub fn eval(f: &str, args: &[Value]) -> Result<Value, String>`
   (`Err(msg)` means "the JS threw msg"). Add it to `MODULES` and `eval` in `parity/mod.rs`.
3. Port until it reports 0. Then add the module's row to the table above.

Export files go to `target/` (git-ignored), never `data/`.

## The math fuzz

```
node scripts/jsmath-fuzz.mjs             # V8's answers into target/jsmath-fuzz/ (seconds)
cargo test -p andah-engine --release --test jsmath_fuzz -- --nocapture
```

The test passes with a note when the data is missing. On Node 24.16 (V8 13.6, ICU 78.3), Windows x64:

| fn | cases | mismatch | source |
|---|---|---|---|
| exp | 1,000,000 | 0 | fdlibm, V8's port (`exp(1)` is exactly `Math.E`) |
| log | 1,000,000 | 0 | fdlibm |
| log2 | 1,000,000 | 0 | fdlibm (FreeBSD e_log2.c) |
| pow | 1,000,000 | 0 | V8's special cases, then the C library's `pow` (static UCRT) |
| sin, cos | 1,000,000 each | 0 | fdlibm with `__ieee754_rem_pio2` and `__kernel_rem_pio2` |
| atan2 | 1,000,000 | 0 | fdlibm |
| hypot (2, 3, 5 args) | 1,000,000 each | 0 | V8's Torque builtin |
| acos | 1,000,000 | 0 | `libm` crate (fdlibm e_acos.c) |
| sqrt | 1,000,000 | 0 | IEEE |
| round | 1,000,000 | 0 | JS: ties toward +∞, -0 kept |
| `String(x)` | 200,000 | 0 | shortest digits, ties to even |
| `toFixed` | 200,000 | 0 | exact expansion, half up |
| `localeCompare` ASCII | 100,000 | 0 | V8's fast-path weight tables |
| `localeCompare` IPA | 100,000 | 0 | ICU4X root collation |

## Traps (each of these has already produced a wrong answer once)

- **Numbers are f64.** Every JS number, counts and ranks included. Integer arithmetic is only safe where the JS
  is integer-safe and you have checked it. `Math.round(x)` is not `x.round()` (JS rounds -2.5 to -2).
  `Math.max(NaN, 1)` is NaN and `Math.max(-0, 0)` is 0: use `jsmath::max/min`.
- **Math.\* only through `jsmath`.** Rust's `f64::exp/sin/powf/atan2` and the `libm` crate's newer algorithms
  differ from V8 on 0.01% to 8% of inputs. Node's V8 is built without `V8_USE_LIBM_TRIG_FUNCTIONS`, so sin/cos
  are fdlibm's, not glibc's. (V8's Chrome builds differ; the reference is Node.)
- **pow is the platform's.** V8 calls the C library's `std::pow` after its own special cases. node.exe links
  the CRT statically, and the static UCRT's `pow` differs from `ucrtbase.dll`'s in the last bit on about 0.02%
  of inputs (185 in 1M). `.cargo/config.toml` (`+crt-static`) makes Rust link the same static UCRT, which gives
  0. V8's legacy fdlibm pow is *not* it (45,925 differ). The parity is checked on Windows x64 only. On Linux or
  macOS, Node's pow is that libc's: rerun the fuzz there before trusting it.
- **Strings are UTF-16.** `s.length`, `s[i]`, `slice`, `substring`, `indexOf` and `charCodeAt` count UTF-16
  units, and IPA is full of combining marks and some astral letters. Use `js::len16/slice16/...`; `[...s]` is
  `js::code_points`. Default `sort()` compares UTF-16 units (`js::cmp16`), not Rust's `str` order (UTF-8 bytes
  order astral characters differently), and sorts numbers *as strings* (`js::sort_default_nums`).
- **Sorts must be stable, comparators exact.** JS `sort` is stable (TimSort); use `sort_by` (stable), never
  `sort_unstable_by`. `a - b || c` chains go through `js::or_cmp`: NaN counts as 0, so it falls through.
- **localeCompare** uses `js::locale_compare`: V8's ASCII fast path, else ICU root collation (ICU4X's compiled
  CLDR data, checked against Node on IPA). inventory.js and contact.js sort IPA with it. Other scripts' text
  has not been fuzzed; extend `locale-ipa` in `scripts/jsmath-fuzz.mjs` before relying on it there.
- **Number to string.** Template literals and `+ ''` go through `js::num_to_string`, never `format!("{}")`.
  Rust's `{}` writes 1e21 in full where JS writes `1e+21`, and 1e-7 as `0.0000001` where JS writes `1e-7`.
  `toFixed` rounds half *up* on the exact binary value; Rust's `{:.2}` rounds half to even.
- **Object key order.** JS objects list integer-like keys ("0", "12") first in numeric order, then string keys in
  insertion order. A `Map` is pure insertion order. Use `IndexMap`, never `HashMap`/`BTreeMap`, for anything
  that is iterated or written. `serde_json` here has `preserve_order` (workspace-wide; see the sim note).
- **Write JSON with `js::stringify`**, never `serde_json::to_string`. It prints numbers as JS does (`3`, not
  `3.0`; `1e+21`), orders array-index keys first, escapes as JSON.stringify does, and writes NaN/Infinity as
  null (read back with `js::nan_null`).
- **Absent, null and value are three things.** `{class: null}` and `{}` print differently. Struct fields that
  can be either use `Option<Option<T>>` with `js::absent_null`. `undefined` values vanish from JSON entirely.
- **One rng stream per purpose.** `derive(seed, ..., purpose)`, never a draw from a stream something else
  consumes: one extra draw shifts every later draw (CLAUDE.md). `derive_js` formats numeric parts with
  `String()`, so `derive(seed, 1.5)` and `derive(seed, "1.5")` agree.
- **Draw order is behaviour.** `rng.pick([])` draws nothing; `pickWeighted` calls the weight function twice per
  item (once to total, once to walk), which matters when the weight function draws or counts. Port the JS's
  evaluation order literally, including `&&`/`||` short-circuits around draws.
- **`.normalize()`** (NFC/NFD/NFKD) is used by soundchange/generate.js, lexicon/placenames.js, text/places.js
  and text/readback.js. Not yet provided: add `unicode-normalization` and fuzz it against Node when porting them.
  `toLowerCase` matches Rust's `to_lowercase` (final sigma included); `toLocaleLowerCase` is en-GB, the same.
- **Regexes.** JS `\w`, `\d` and `\b` are ASCII-only; the `regex` crate's are Unicode unless written
  `(?-u:\w)` or `[0-9A-Za-z_]`. JS `\s` is Unicode-aware. `\p{...}` needs the `u` flag in JS. Check every regex's
  flags, and test on IPA.

## Module order

Port bottom-up: a module's dependencies first. Levels by import depth (level 0 imports nothing from the engine
but `rng`/`features`):

- **0**: features ✓, lexicon/doublets, lexicon/relabel, lexicon/therapy, lexicon/wider, morphology/gender,
  phonology/phonemes ✓, rng ✓, script/joining, script/marks, script/strokes, syntax/parameters, text/english,
  text/name-meanings, text/phrasebook, text/texts
- **1**: lexicon/etymology, lexicon/idioms, lexicon/learned, lexicon/semantics, phonology/inventory,
  phonology/phonotactics, phonology/romanise, script/evolve, script/hands, script/pictograms,
  soundchange/catalogue, soundchange/rule, speech/synth
- **2**: export/lexurgy, lexicon/calendar, lexicon/people, lexicon/roots, lexicon/swadesh, morphology/articles,
  morphology/classifiers, morphology/paradigm, phonology/profile, phonology/tidy, script/adopt, script/logo,
  script/own, script/trace, soundchange/apply, speech/stress
- **3**: lexicon/compounds, lexicon/derivation, lexicon/environment, lexicon/names, lexicon/register,
  lexicon/replacement, morphology/analogy, morphology/erosion, morphology/grammaticalisation,
  morphology/incorporation, morphology/type-measure, script/adapt, script/hiero, script/write, syntax/drift,
  text/sentence
- **4**: contact, export/formats, lexicon/colexify, lexicon/toponyms, morphology/evidentials,
  morphology/irregular, morphology/moods, morphology/pronouns, script/use
- **5**: character, lexicon/faith, lexicon/modern, lexicon/placenames, lexicon/species, soundchange/generate,
  text/places
- **6**: lexicon/dialects, project, text/translate (already ported separately, `translator/`)
- **7**: text/readback

## Notes for the other crates

- `translator/src/rng.rs` re-exports this crate's rng. `npm run translator-compare` still gives 278/278 on all
  six languages with the rng bit-exact.
- The workspace unifies `serde_json`'s features, so `sim` now gets `preserve_order` too. Wherever the sim
  iterated a JSON object (and relied on `BTreeMap`'s sorted order) or wrote one, it goes through
  `sim/src/jsonord.rs`, which sorts keys as before. Checked: `prep`, `targets` and `run` give identical caches
  and output with the old and new binaries. Paths in `sim/README.md` and `sim/report.sh` now point at
  `../target/release`.
