//! The Andah language engine in Rust: a port of js/engine, held byte-identical to it (engine/README.md).
pub mod js;
pub mod jsmath;
pub mod rng;
pub mod fdlibm;
pub mod types;
pub mod features;
pub mod fx;
pub mod phonology;
pub mod parity;
// --- script (js/engine/script/*) ---
pub mod script;
// speech + unicode (phonology/speech port block)
pub mod speech;
pub mod unicode;
pub mod unicode_tables;
// morphology/gender, syntax/parameters, text/{english, name-meanings, phrasebook, texts}
pub mod morphology;
pub mod syntax;
pub mod text;
// --- soundchange/rule, soundchange/catalogue, lexicon/{etymology,semantics,idioms,doublets,learned,wider,relabel,therapy,swadesh}
pub mod soundchange;
// lexicon/{roots, compounds, derivation, environment, calendar, people} (+ morphology/incorporation in morphology/mod.rs)
pub mod lexicon;
// --- export/lexurgy (soundchange/apply is in soundchange/, lexicon/{names,register,toponyms,placenames} in lexicon/)
// export/formats (export/mod.rs)
pub mod export;
// --- character (js/engine/character.js) ---
pub mod character;
// --- contact (js/engine/contact.js); lexicon/{modern,faith,species} in lexicon/, text/places in text/ ---
pub mod contact;
// --- project (js/engine/project.js, scripts/world.js) ---
pub mod project;
// --- sign (js/engine/sign/*) ---
pub mod sign;
// --- one pass over every living language, for the maps that compare them (no JS original) ---
#[cfg(not(target_arch = "wasm32"))]
pub mod measures;
