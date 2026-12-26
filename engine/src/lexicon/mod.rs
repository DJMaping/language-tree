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
// --- lexicon/{names,register,toponyms,placenames}
pub mod names;
pub mod register;
pub mod toponyms;
pub mod placenames;
// lexicon/{naming, numbase, colour} (port of the 19 Dec 2026 modules)
pub mod naming;
pub mod numbase;
pub mod colour;
// lexicon/regional (21 Dec 2026)
pub mod regional;
// lexicon/{replacement, colexify}
pub mod replacement;
pub mod colexify;
// --- lexicon/dialects (needs soundchange/generate)
pub mod dialects;
// --- lexicon/colonial (needs dialects)
pub mod colonial;
// --- lexicon/{modern, faith, species} (with contact.rs) ---
pub mod modern;
mod modern_data;
pub mod faith;
pub mod species;
// --- lexicon/{relics, holy-grammar} (with project.rs) ---
pub mod relics;
pub mod settle;
pub mod holy_grammar;
// --- lexicon/slang (export-slang.mjs) ---
pub mod slang;
pub mod kinship;
pub mod academy;
pub mod court;
pub mod world_names;
