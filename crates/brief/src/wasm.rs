//! The WebAssembly module's exports, for a JavaScript host through
//! wasm-bindgen: the composition of a planning run's brief and its
//! reading, the code that the machine runs, in JSON text
//! (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run).

use wasm_bindgen::prelude::*;

/// Composes the brief of what is due, whose JSON text is `due`, the brief's
/// form with no `place`, and gives the brief's JSON text, which the host
/// gives as a launch's parameters as it is. Throws an `Error` whose words
/// name the field that is refused, or the brief's length and the bound.
#[wasm_bindgen]
pub fn compose(due: &str) -> Result<String, JsError> {
    crate::compose(due).map_err(|words| JsError::new(&words))
}

/// Reads the brief whose JSON text is `brief`, a launch's parameters, as a
/// planning run reads it, and gives the JSON text of the brief. Throws an
/// `Error` whose words name the field that does not read.
#[wasm_bindgen]
pub fn read(brief: &str) -> Result<String, JsError> {
    let brief = crate::read(brief).map_err(|words| JsError::new(&words))?;
    Ok(serde_json::to_string(&brief)?)
}
