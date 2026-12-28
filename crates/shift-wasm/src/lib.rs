use serde_wasm_bindgen::{from_value, to_value};
use shift_core::alarm::{AlarmPreferences, alarm_time};
use shift_core::calendar;
use shift_core::parser::{self, ParseError, TextFragment};
use shift_core::reconciliation::compare;
use shift_core::schedule::{DayAssignment, MonthlySchedule};
use shift_core::shift::SHIFT_CODES;
use shift_core::statistics;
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

/// Local wake-up time for each day of the schedule, `undefined` for days without an alarm.
#[wasm_bindgen]
pub fn alarm_times(schedule: JsValue, preferences: JsValue) -> Result<JsValue, JsValue> {
    let schedule: MonthlySchedule = from_value(schedule)?;
    let preferences: AlarmPreferences = from_value(preferences)?;

    let alarms: Vec<_> = schedule
        .days
        .iter()
        .map(|day| alarm_time(day, &preferences))
        .collect();

    Ok(to_value(&alarms)?)
}

/// Lists the days that differ, `undefined` if the schedules are for different months.
#[wasm_bindgen]
pub fn compare_schedules(old: JsValue, new: JsValue) -> Result<JsValue, JsValue> {
    let old: MonthlySchedule = from_value(old)?;
    let new: MonthlySchedule = from_value(new)?;

    Ok(to_value(&compare(&old, &new))?)
}

/// Creates the content of an .ics file. `created_ms` is `Date.now()`.
#[wasm_bindgen]
pub fn calendar_file(schedule: JsValue, created_ms: f64) -> Result<String, JsValue> {
    let schedule: MonthlySchedule = from_value(schedule)?;

    Ok(calendar::calendar_file(&schedule, created_ms as i64))
}

/// Adds up one person's months.
#[wasm_bindgen]
pub fn statistics(schedules: JsValue) -> Result<JsValue, JsValue> {
    let schedules: Vec<MonthlySchedule> = from_value(schedules)?;

    Ok(to_value(&statistics::statistics(&schedules))?)
}

/// Every code a day can have, as pairs of code and assignment.
#[wasm_bindgen]
pub fn day_options() -> Result<JsValue, JsValue> {
    let options: Vec<_> = SHIFT_CODES
        .into_iter()
        .chain(["X", "U", ""])
        .map(|code| (code, DayAssignment::from_code(code)))
        .collect();

    Ok(to_value(&options)?)
}

/// Builds a month from one code per day.
#[wasm_bindgen]
pub fn schedule_from_codes(year: i32, month: u32, codes: Vec<String>) -> Result<JsValue, JsValue> {
    let codes: Vec<&str> = codes.iter().map(String::as_str).collect();

    match MonthlySchedule::from_codes(year, month, &codes) {
        Ok(schedule) => Ok(to_value(&schedule)?),
        Err(error) => Err(to_value(&ParseError::Schedule(error))?),
    }
}
