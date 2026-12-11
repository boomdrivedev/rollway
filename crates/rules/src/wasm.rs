//! The WebAssembly module's export, for a JavaScript host through
//! wasm-bindgen: the judge's JSON form, the code that the machine runs, in
//! JSON text (rollways-webassembly-rules-speak-json-text-and-are-held-to-the-cases-by-bun).

use wasm_bindgen::prelude::*;

/// Judges the act whose JSON text is `act`, an event as the log holds it,
/// against the standing whose JSON text is `standing`, the plan and its
/// proposals, and gives the verdict's JSON text. Throws an `Error` whose
/// words say why where a text cannot be read.
#[wasm_bindgen]
pub fn judge(standing: &str, act: &str) -> Result<String, JsError> {
    crate::judge_json(standing, act).map_err(|words| JsError::new(&words))
}
