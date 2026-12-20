//! js/engine/script/*: the scripts' shapes (strokes, pens, the changes down a script's tree, word-signs,
//! hieroglyphs, joined forms, vowel marks, whole-script hands, DJ's own hand and the tracer).
pub mod obj;
pub mod strokes;
pub mod pictograms;
pub mod joining;
pub mod marks;
pub mod hands;
pub mod evolve;
pub mod own;
pub mod trace;
pub mod logo;
pub mod hiero;
// --- adopt, write, adapt, use (js/engine/script/{adopt,write,adapt,use}.js) ---
pub mod adopt;
pub mod write;
pub mod adapt;
pub mod use_;
// script/direction (a script turned round on adoption)
pub mod direction;
