use std::ops::Range;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::schedule::{DayAssignment, MonthlySchedule, PdfHours, ScheduleError};

const MONTHS: [&str; 12] = [
    "Januar",
    "Februar",
    "März",
    "April",
    "Mai",
    "Juni",
    "Juli",
    "August",
    "September",
    "Oktober",
    "November",
    "Dezember",
];

/// Fragments whose `y` differs by less than this are on the same line (PDF points).
const LINE_TOLERANCE: f64 = 2.0;

/// A name can sit a bit higher or lower than its codes. Seen: 3 points, with lines about 17 apart.
const LABEL_TOLERANCE: f64 = 6.0;

/// One piece of text from the PDF, with its position on the page.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TextFragment {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
}

impl TextFragment {
    pub fn center_x(&self) -> f64 {
        self.x + self.width / 2.0
    }

    pub fn is_on_line(&self, y: f64) -> bool {
        (self.y - y).abs() < LINE_TOLERANCE
    }

    /// PDF.js also returns fragments that contain only spaces.
    pub fn is_blank(&self) -> bool {
        self.text.trim().is_empty()
    }
}

/// The line with the day numbers.
#[derive(Debug, PartialEq)]
pub struct DayHeader {
    pub y: f64,
    /// Horizontal center of each day's column; index 0 is the 1st.
    pub columns: Vec<f64>,
}

/// One person's lines. `codes` and `hours` have one entry per day, "" where the cell is empty.
#[derive(Debug, PartialEq)]
pub struct EmployeeRow {
    pub label: String,
    pub codes: Vec<String>,
    pub hours: Vec<String>,
    /// Right of the days, on the line of the codes: the hours the person should work.
    pub target: String,
    /// Right of the days, on the line of the hours: their sum.
    pub total: String,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "type", content = "detail")]
pub enum ParseError {
    HeaderNotFound,
    MonthNotFound,
    EmployeeNotFound,
    Schedule(ScheduleError),
    /// The hours printed below a code do not fit that code.
    HoursMismatch {
        date: NaiveDate,
        code: String,
        hours: String,
    },
}

impl From<ScheduleError> for ParseError {
    fn from(error: ScheduleError) -> ParseError {
        ParseError::Schedule(error)
    }
}

/// Reads one person's month. `label` is the text at the start of their row.
pub fn parse_schedule(
    fragments: &[TextFragment],
    label: &str,
) -> Result<MonthlySchedule, ParseError> {
    let header = find_day_header(fragments).ok_or(ParseError::HeaderNotFound)?;
    let (year, month) = find_year_and_month(fragments, &header).ok_or(ParseError::MonthNotFound)?;
    let row = find_employee_rows(fragments, &header)
        .into_iter()
        .find(|row| row.label == label)
        .ok_or(ParseError::EmployeeNotFound)?;

    let codes: Vec<&str> = row.codes.iter().map(String::as_str).collect();
    let mut schedule = MonthlySchedule::from_codes(year, month, &codes)?;

    for (day, hours) in schedule.days.iter().zip(&row.hours) {
        if !hours_match(&day.assignment, hours) {
            return Err(ParseError::HoursMismatch {
                date: day.date,
                code: day.code.clone(),
                hours: hours.clone(),
            });
        }
    }

    schedule.hours = read_pdf_hours(&row);
    Ok(schedule)
}

/// Returns `None` without a target, or if a printed total is not the sum of the days.
fn read_pdf_hours(row: &EmployeeRow) -> Option<PdfHours> {
    let target_minutes = parse_minutes(&row.target)?;
    let day_minutes = row
        .hours
        .iter()
        .map(|hours| if hours.is_empty() { Some(0) } else { parse_minutes(hours) })
        .collect::<Option<Vec<u16>>>()?;

    let sum: u32 = day_minutes.iter().map(|minutes| u32::from(*minutes)).sum();
    let total_missing = row.total.is_empty();
    if !total_missing && parse_minutes(&row.total).map(u32::from) != Some(sum) {
        return None;
    }

    Some(PdfHours {
        target_minutes,
        day_minutes,
        total_missing,
    })
}

fn hours_match(assignment: &DayAssignment, hours: &str) -> bool {
    match assignment {
        DayAssignment::Work(shift) => parse_minutes(hours) == Some(shift.paid_minutes),
        // Hours without a shift mean that a code was missed or misread.
        DayAssignment::DayOff | DayAssignment::Unassigned => hours.is_empty(),
        // Vacation days carry varying hours, so there is nothing to compare with.
        DayAssignment::Vacation => true,
    }
}

/// Converts hours with a decimal comma, such as "7,5", to minutes.
fn parse_minutes(hours: &str) -> Option<u16> {
    let hours: f64 = hours.replace(',', ".").parse().ok()?;
    Some((hours * 60.0).round() as u16)
}

/// Finds "Jahr 2027" and the German month name above the day numbers.
pub fn find_year_and_month(fragments: &[TextFragment], header: &DayHeader) -> Option<(i32, u32)> {
    let mut year = None;
    let mut month = None;

    // Only above the header: a person further down could be called "August".
    for fragment in fragments.iter().filter(|f| f.y > header.y) {
        let text = fragment.text.trim();

        if let Some(number) = text.strip_prefix("Jahr ") {
            year = number.trim().parse().ok();
        }
        for (number, name) in (1..).zip(MONTHS) {
            if text == name {
                month = Some(number);
            }
        }
    }

    Some((year?, month?))
}

/// Finds the header line with the day numbers 1, 2, 3, ...
pub fn find_day_header(fragments: &[TextFragment]) -> Option<DayHeader> {
    for first in fragments.iter().filter(|f| f.text == "1") {
        let mut columns = Vec::new();

        for day in 1..=31 {
            let text = day.to_string();
            let found = fragments
                .iter()
                .find(|f| f.text == text && f.is_on_line(first.y));

            match found {
                Some(fragment) => columns.push(fragment.center_x()),
                None => break,
            }
        }

        // A lone "1" elsewhere on the page is not a header: every month has at least 28 days.
        if columns.len() >= 28 {
            return Some(DayHeader {
                y: first.y,
                columns,
            });
        }
    }

    None
}

/// Finds every label left of the day columns and reads the codes and hours next to it.
pub fn find_employee_rows(fragments: &[TextFragment], header: &DayHeader) -> Vec<EmployeeRow> {
    let half_column = (header.columns[1] - header.columns[0]) / 2.0;
    let table_left = header.columns[0] - half_column;

    // PDF y grows upwards, so lines below the header have a smaller y.
    let labels: Vec<&TextFragment> = fragments
        .iter()
        .filter(|f| f.y < header.y - LINE_TOLERANCE && f.center_x() < table_left && !f.is_blank())
        .collect();

    let read_line = |lines: Range<f64>| -> Vec<String> {
        header
            .columns
            .iter()
            .map(|column| {
                fragments
                    .iter()
                    .find(|f| {
                        lines.contains(&f.y)
                            && (f.center_x() - column).abs() < half_column
                            && !f.is_blank()
                    })
                    .map(|f| f.text.trim().to_string())
                    .unwrap_or_default()
            })
            .collect()
    };

    let last_column = header.columns[header.columns.len() - 1];
    let read_total = |y: f64, tolerance: f64| -> String {
        fragments
            .iter()
            .find(|f| {
                let distance = f.center_x() - last_column;
                (f.y - y).abs() < tolerance
                    && distance > half_column
                    && distance < 4.0 * half_column
                    && !f.is_blank()
            })
            .map(|f| f.text.trim().to_string())
            .unwrap_or_default()
    };

    labels
        .iter()
        .map(|label| {
            let top = label.y + LABEL_TOLERANCE;
            let bottom = label.y - LABEL_TOLERANCE;
            // The hours are anywhere between this person and the next one.
            let next_label = labels
                .iter()
                .map(|other| other.y)
                .filter(|y| *y < bottom)
                .fold(0.0, f64::max);

            let hours_lines = next_label + LABEL_TOLERANCE..bottom;
            // A total further down can belong to a row without a name.
            let hours_y = fragments
                .iter()
                .find(|f| {
                    hours_lines.contains(&f.y)
                        && f.center_x() > table_left
                        && f.center_x() < last_column + half_column
                        && !f.is_blank()
                })
                .map(|f| f.y);

            EmployeeRow {
                label: label.text.trim().to_string(),
                codes: read_line(bottom..top),
                hours: read_line(hours_lines),
                target: read_total(label.y, LABEL_TOLERANCE),
                total: hours_y
                    .map(|y| read_total(y, LINE_TOLERANCE))
                    .unwrap_or_default(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fragment(text: &str, x: f64, y: f64) -> TextFragment {
        TextFragment {
            text: text.to_string(),
            x,
            y,
            width: 4.0,
        }
    }

    fn header(days: u32) -> Vec<TextFragment> {
        (1..=days)
            .map(|day| fragment(&day.to_string(), 100.0 + 20.0 * f64::from(day), 530.0))
            .collect()
    }

    #[test]
    fn test_find_day_header() {
        // An hours row containing a "1" comes first and must be ignored.
        let mut fragments = vec![fragment("1", 120.0, 495.0), fragment("6", 140.0, 495.0)];
        fragments.extend(header(31));

        let header = find_day_header(&fragments).unwrap();

        assert_eq!(header.y, 530.0);
        assert_eq!(header.columns.len(), 31);
        assert_eq!(header.columns[0], 122.0);
        assert_eq!(header.columns[30], 722.0);
    }

    #[test]
    fn test_missing_day_is_not_a_header() {
        let mut fragments = header(31);
        fragments.remove(14);

        assert_eq!(find_day_header(&fragments), None);
    }

    #[test]
    fn test_find_employee_rows() {
        let mut fragments = header(31);
        fragments.extend([
            // Above the header: not a person.
            fragment("Monat:", 25.0, 548.0),
            fragment("Person A", 25.0, 513.0),
            fragment("F1", 120.0, 512.0),
            fragment(" ", 140.0, 512.0),
            fragment("X", 160.0, 512.0),
            fragment("120", 750.0, 512.0),
            fragment("119,5", 750.0, 495.0),
            // Hours line of Person A.
            fragment("6", 120.0, 495.0),
            // This name sits higher than its codes.
            fragment("Person B", 25.0, 481.2),
            fragment("U", 720.0, 478.0),
            fragment("8", 720.0, 460.0),
            fragment("80", 750.0, 478.0),
            // Belongs to a row without a name.
            fragment("126", 750.0, 440.0),
        ]);
        let header = find_day_header(&fragments).unwrap();

        let rows = find_employee_rows(&fragments, &header);

        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].label, "Person A");
        assert_eq!(rows[0].codes.len(), 31);
        assert_eq!(rows[0].codes[..4], ["F1", "", "X", ""]);
        assert_eq!(rows[0].codes[30], "");
        assert_eq!(rows[0].hours[..2], ["6", ""]);
        assert_eq!((&*rows[0].target, &*rows[0].total), ("120", "119,5"));
        assert_eq!(rows[1].label, "Person B");
        assert_eq!(rows[1].codes[0], "");
        assert_eq!(rows[1].codes[30], "U");
        assert_eq!(rows[1].hours[30], "8");
        assert_eq!((&*rows[1].target, &*rows[1].total), ("80", ""));
    }

    fn page() -> Vec<TextFragment> {
        let mut fragments = header(31);
        fragments.extend([
            fragment("Monat", 110.0, 548.0),
            fragment("Januar", 165.0, 548.0),
            fragment("Jahr 2027", 209.0, 548.0),
            fragment("August", 25.0, 513.0),
            fragment("F1", 120.0, 513.0),
            fragment("X", 140.0, 513.0),
            fragment("6", 120.0, 495.0),
        ]);
        fragments
    }

    #[test]
    fn test_parse_schedule() {
        let schedule = parse_schedule(&page(), "August").unwrap();

        assert_eq!((schedule.year, schedule.month), (2027, 1));
        assert_eq!(schedule.days.len(), 31);
        assert_eq!(schedule.days[0].code, "F1");
        assert_eq!(schedule.days[1].assignment, DayAssignment::DayOff);
        assert_eq!(schedule.days[2].assignment, DayAssignment::Unassigned);
    }

    #[test]
    fn test_parse_schedule_errors() {
        assert_eq!(parse_schedule(&[], "August"), Err(ParseError::HeaderNotFound));
        assert_eq!(
            parse_schedule(&header(31), "August"),
            Err(ParseError::MonthNotFound)
        );
        assert_eq!(
            parse_schedule(&page(), "Nobody"),
            Err(ParseError::EmployeeNotFound)
        );

        let mut fragments = page();
        fragments.push(fragment("F9", 160.0, 513.0));
        assert!(matches!(
            parse_schedule(&fragments, "August"),
            Err(ParseError::Schedule(ScheduleError::UnknownCode { .. }))
        ));
    }

    #[test]
    fn test_target_and_actual_hours() {
        // F1 on the 1st, a vacation day with 8 hours on the 3rd.
        let mut fragments = page();
        fragments.extend([
            fragment("U", 160.0, 513.0),
            fragment("8", 160.0, 495.0),
            fragment("15,5", 750.0, 513.0),
        ]);
        let hours = |total: &str| {
            let mut fragments = fragments.clone();
            fragments.push(fragment(total, 750.0, 495.0));
            parse_schedule(&fragments, "August").unwrap().target_and_actual()
        };

        assert_eq!(hours("14"), Some((930, 840)));
        // The printed total must be the sum of the days.
        assert_eq!(hours("20"), None);

        // Without a printed total, the days are added up.
        let schedule = parse_schedule(&fragments, "August").unwrap();
        assert_eq!(schedule.target_and_actual(), Some((930, 840)));
        assert!(schedule.hours.unwrap().total_missing);

        // Without a target there is nothing to compare.
        assert_eq!(parse_schedule(&page(), "August").unwrap().hours, None);
    }

    #[test]
    fn test_hours_must_match_the_code() {
        // A code was missed: the 3rd has hours but no code.
        let mut fragments = page();
        fragments.push(fragment("6", 160.0, 495.0));
        assert_eq!(
            parse_schedule(&fragments, "August"),
            Err(ParseError::HoursMismatch {
                date: NaiveDate::from_ymd_opt(2027, 1, 3).unwrap(),
                code: "".to_string(),
                hours: "6".to_string(),
            })
        );

        let shift = |code| DayAssignment::from_code(code).unwrap();
        assert!(hours_match(&shift("SA"), "7,5"));
        assert!(!hours_match(&shift("SA"), "8"));
        assert!(!hours_match(&shift("SA"), ""));
        assert!(!hours_match(&shift("X"), "6"));
        assert!(hours_match(&shift("U"), "8"));
    }
}
