//! js/engine/lexicon/*
pub mod etymology;
pub mod semantics;
mod semantics_data;
pub mod wider;
mod wider_data;
pub mod swadesh;
mod swadesh_data;
pub mod relabel;
pub mod idioms;
mod idioms_data;
pub mod therapy;
pub mod doublets;
pub mod learned;
// lexicon: roots, compounds, derivation, environment, calendar, people (one block)
pub mod roots;
pub mod compounds;
pub mod derivation;
pub mod environment;
pub mod calendar;
pub mod people;
// lexicon/{naming, numbase, colour} (port of the 19 Dec 2026 modules)
pub mod naming;
pub mod numbase;
pub mod colour;
// lexicon/{replacement, colexify}
pub mod replacement;
pub mod colexify;
