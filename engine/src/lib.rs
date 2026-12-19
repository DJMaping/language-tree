//! The Andah language engine in Rust: a port of js/engine, held byte-identical to it (engine/README.md).
pub mod js;
pub mod jsmath;
pub mod rng;
pub mod fdlibm;
pub mod types;
pub mod features;
pub mod phonology;
pub mod parity;
// --- soundchange/rule, soundchange/catalogue, lexicon/{etymology,semantics,idioms,doublets,learned,wider,relabel,therapy,swadesh}
pub mod soundchange;
pub mod lexicon;
