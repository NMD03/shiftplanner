/// Fragments whose `y` differs by less than this are on the same line (PDF points).
const LINE_TOLERANCE: f64 = 2.0;

/// One piece of text from the PDF, with its position on the page.
#[derive(Debug, Clone, PartialEq)]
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

/// One person's line. `codes` has one entry per day, "" where the cell is empty.
#[derive(Debug, PartialEq)]
pub struct EmployeeRow {
    pub label: String,
    pub codes: Vec<String>,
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

/// Finds every label left of the day columns and reads the codes on its line.
pub fn find_employee_rows(fragments: &[TextFragment], header: &DayHeader) -> Vec<EmployeeRow> {
    let half_column = (header.columns[1] - header.columns[0]) / 2.0;
    let table_left = header.columns[0] - half_column;
    let mut rows = Vec::new();

    for label in fragments {
        // PDF y grows upwards, so lines below the header have a smaller y.
        let is_label = label.y < header.y - LINE_TOLERANCE
            && label.center_x() < table_left
            && !label.is_blank();
        if !is_label {
            continue;
        }

        let mut codes = Vec::new();
        for column in &header.columns {
            let cell = fragments.iter().find(|f| {
                f.is_on_line(label.y)
                    && (f.center_x() - column).abs() < half_column
                    && !f.is_blank()
            });
            codes.push(cell.map(|f| f.text.trim().to_string()).unwrap_or_default());
        }

        rows.push(EmployeeRow {
            label: label.text.trim().to_string(),
            codes,
        });
    }

    rows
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
            // The hours line belongs to nobody.
            fragment("6", 120.0, 495.0),
            fragment("Person B", 25.0, 478.0),
            fragment("U", 720.0, 478.0),
        ]);
        let header = find_day_header(&fragments).unwrap();

        let rows = find_employee_rows(&fragments, &header);

        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].label, "Person A");
        assert_eq!(rows[0].codes.len(), 31);
        assert_eq!(rows[0].codes[..4], ["F1", "", "X", ""]);
        assert_eq!(rows[0].codes[30], "");
        assert_eq!(rows[1].label, "Person B");
        assert_eq!(rows[1].codes[0], "");
        assert_eq!(rows[1].codes[30], "U");
    }
}
