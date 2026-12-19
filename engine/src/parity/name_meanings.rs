//! Parity for js/engine/text/name-meanings.js (scripts/engine-parity/export-name-meanings.mjs).
use super::pack::unpack;
use crate::text::name_meanings::*;
use crate::types::{Phoneme, Syntax};
use serde_json::{json, Value};
use std::sync::Arc;

pub fn eval(f: &str, a: &[Value]) -> Result<Value, String> {
    Ok(match f {
        "nameMeanings" => {
            let es = unpack(&a[0]);
            let phs: Vec<Arc<Phoneme>> = a[0]["phonemes"].as_array().unwrap().iter().map(|p| Arc::new(serde_json::from_value(p.clone()).unwrap())).collect();
            let syntax: Option<Syntax> = if a[1].is_null() { None } else { Some(serde_json::from_value(a[1].clone()).unwrap()) };
            let nadj = { let mut s = syntax.clone().expect("syntax"); s.adjective = "NAdj".into(); s };
            let by = index_of(&es);
            Value::Array(a[2].as_array().unwrap().iter().map(|ps| {
                let parts: Vec<NamePart> = ps.as_array().unwrap().iter().map(|p| NamePart {
                    text: p["text"].as_str().unwrap().to_string(),
                    form: p["form"].as_array().unwrap().iter().map(|i| phs[i.as_u64().unwrap() as usize].clone()).collect(),
                    translated: p.get("translated").and_then(|t| t.as_str()).map(|t| t.to_string()),
                }).collect();
                let Some(m) = name_meaning_in(&parts, &by) else { return Value::Null };
                let pieces: Vec<Value> = m.pieces.iter().map(|x| match x {
                    Piece::Translated { translated, text } => json!({"translated": translated, "text": text}),
                    Piece::Word { at, len, entry, whole, diff, text } => json!({
                        "at": at, "len": len, "entry": es.iter().position(|e| std::ptr::eq(e, *entry)).unwrap(),
                        "whole": whole, "diff": diff, "text": text,
                    }),
                }).collect();
                json!({
                    "pieces": pieces, "score": m.score, "covered": m.covered,
                    "text": meaning_text_with(&m, syntax.as_ref()), "nadj": meaning_text_with(&m, Some(&nadj)), "none": meaning_text_with(&m, None),
                })
            }).collect())
        }
        _ => panic!("name-meanings has no {}", f),
    })
}
