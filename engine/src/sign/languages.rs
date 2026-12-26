//! The sign languages (`NATIONS`) and their school lineages (`SPEC`), as data.
//!
//! Andah's sign languages and the school lineages that join them (DJ, 19 Dec
//! 2026: "one standard sign language in Lastnu, but some minor ones in like
//! Estijan and a few more nations").
//!
//! EVERY DATE AND EVERY LINK BELOW IS A PROPOSAL FOR DJ TO CHANGE. Nothing in
//! the chart or the wiki says when Andah's Deaf schools were founded; these
//! follow Earth's, moved by the lore's rule (Andah year = Earth year - 250):
//!
//!   Earth                                              Earth    Andah
//!   Abbe de l'Epee's school in Paris (LSF)             1760     1510
//!   Clerc and Gallaudet's school at Hartford (ASL)     1817     1567
//!   Congress of Milan, which banned signing            1880     1630
//!   World Federation of the Deaf founded               1951     1701
//!   Gestuno / International Sign codified              1975     1725
//!
//! so that the chart's own dates agree: Lastnu is born 1700 (the WFD's year),
//! its Sign Language is agreed in 1708 and codified in 1725 (Gestuno's year),
//! and the ex-colonies of Emara, Estijan, Easuhura and Lycroa (independent
//! 1695-1740, data/canon/colonial-ties.json) fall in Earth's decolonisation.
//!
//! Which nations: the largest states of the people atlas for which a school
//! history is believable and whose spoken languages the lexicon holds, chosen
//! also for their scripts, because the script decides the fingerspelling:
//!
//!   Estijan   (261M, 6th)   asked for by DJ; an abjad
//!   Emara     (91M)         largest colonial power of the 1690s; the oldest school;
//!                           an alphabet
//!   Dahe      (891M, 1st)   largest population; logographic, so no letters
//!   Areoix Lie (579M, 2nd)  Arten speakers, a different family from all the others;
//!                           hieroglyphic
//!   Pelugrotoa (348M, 4th)  an abugida, on a different continent
//!   Tvecoca   (5,200 people) a village sign language; the smallest state in the atlas
//!
//! Lastnu Sign Language is the standard and is used between nations like
//! Lastnu itself. No "developed" measure exists in the data; size, script and
//! independence of descent were the reasons.
use serde_json::{Map, Value};

/// `NATIONS`
pub fn nations() -> &'static Vec<Value> { super::data()["NATIONS"].as_array().expect("NATIONS") }
/// `SPEC`
pub fn spec() -> &'static Map<String, Value> { super::table("SPEC") }
