use serde_wasm_bindgen::{from_value, to_value};
use shift_core::parser::{self, ParseError, TextFragment};
use wasm_bindgen::prelude::*;

/// Lists the row labels so the user can pick their own.
#[wasm_bindgen]
pub fn employee_labels(fragments: JsValue) -> Result<Vec<String>, JsValue> {
    let fragments: Vec<TextFragment> = from_value(fragments)?;

    let Some(header) = parser::find_day_header(&fragments) else {
        return Err(to_value(&ParseError::HeaderNotFound)?);
    };
    let rows = parser::find_employee_rows(&fragments, &header);

    Ok(rows.into_iter().map(|row| row.label).collect())
}

/// Reads the month of the person with this label.
#[wasm_bindgen]
pub fn parse_schedule(fragments: JsValue, label: &str) -> Result<JsValue, JsValue> {
    let fragments: Vec<TextFragment> = from_value(fragments)?;

    match parser::parse_schedule(&fragments, label) {
        Ok(schedule) => Ok(to_value(&schedule)?),
        Err(error) => Err(to_value(&error)?),
    }
}
