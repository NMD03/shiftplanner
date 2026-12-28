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
}

/// Finds the header line with the day numbers 1, 2, 3, ...
/// Returns the horizontal center of each day's column; index 0 is the 1st.
pub fn find_day_columns(fragments: &[TextFragment]) -> Option<Vec<f64>> {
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
            return Some(columns);
        }
    }

    None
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
    fn test_find_day_columns() {
        // An hours row containing a "1" comes first and must be ignored.
        let mut fragments = vec![fragment("1", 120.0, 495.0), fragment("6", 140.0, 495.0)];
        fragments.extend(header(31));

        let columns = find_day_columns(&fragments).unwrap();

        assert_eq!(columns.len(), 31);
        assert_eq!(columns[0], 122.0);
        assert_eq!(columns[30], 722.0);
    }

    #[test]
    fn test_missing_day_is_not_a_header() {
        let mut fragments = header(31);
        fragments.remove(14);

        assert_eq!(find_day_columns(&fragments), None);
    }
}
