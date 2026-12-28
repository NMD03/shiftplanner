use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShiftDefinition {
    pub start_minutes: u16, // use minutes from midnight
    pub end_minutes: u16,
    pub paid_minutes: u16,
}

impl ShiftDefinition {
    /// Attendance time from start to end, including breaks.
    pub fn duration_minutes(&self) -> u16 {
        self.end_minutes - self.start_minutes
    }

    /// Unpaid part of the attendance time.
    pub fn break_minutes(&self) -> u16 {
        self.duration_minutes() - self.paid_minutes
    }

    /// Start as "HH:MM".
    pub fn start_time(&self) -> String {
        format_time(self.start_minutes)
    }

    /// End as "HH:MM".
    pub fn end_time(&self) -> String {
        format_time(self.end_minutes)
    }
}

fn format_time(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// Every code that `get_shift` knows, in the order of the printed list.
pub const SHIFT_CODES: [&str; 22] = [
    "H1", "H3", "H6", "H7", "H4", "H5", "H2", // 4 hours
    "F6", "F1", "S6", "NH", "MD", "M3", "M1", "M2", // 6 hours
    "SA", // 7.5 hours
    "F", "F2", "F4", "M5", "M",  // 8 hours
    "GS", // 8.5 hours
];

// get shift from code
pub fn get_shift(code: &str) -> Option<ShiftDefinition> {
    match code {
        // 4-hour shifts
        "H1" => Some(ShiftDefinition {
            start_minutes: 450,
            end_minutes: 690,
            paid_minutes: 240,
        }),
        "H3" => Some(ShiftDefinition {
            start_minutes: 480,
            end_minutes: 720,
            paid_minutes: 240,
        }),
        "H6" => Some(ShiftDefinition {
            start_minutes: 540,
            end_minutes: 780,
            paid_minutes: 240,
        }),
        "H7" => Some(ShiftDefinition {
            start_minutes: 660,
            end_minutes: 900,
            paid_minutes: 240,
        }),
        "H4" => Some(ShiftDefinition {
            start_minutes: 720,
            end_minutes: 960,
            paid_minutes: 240,
        }),
        "H5" => Some(ShiftDefinition {
            start_minutes: 780,
            end_minutes: 1020,
            paid_minutes: 240,
        }),
        "H2" => Some(ShiftDefinition {
            start_minutes: 810,
            end_minutes: 1050,
            paid_minutes: 240,
        }),

        // 6-hour shifts
        "F6" => Some(ShiftDefinition {
            start_minutes: 420,
            end_minutes: 780,
            paid_minutes: 360,
        }),
        "F1" => Some(ShiftDefinition {
            start_minutes: 450,
            end_minutes: 810,
            paid_minutes: 360,
        }),
        "S6" => Some(ShiftDefinition {
            start_minutes: 480,
            end_minutes: 840,
            paid_minutes: 360,
        }),
        "NH" => Some(ShiftDefinition {
            start_minutes: 540,
            end_minutes: 900,
            paid_minutes: 360,
        }),
        "MD" => Some(ShiftDefinition {
            start_minutes: 600,
            end_minutes: 960,
            paid_minutes: 360,
        }),
        "M3" => Some(ShiftDefinition {
            start_minutes: 660,
            end_minutes: 1020,
            paid_minutes: 360,
        }),
        "M1" => Some(ShiftDefinition {
            start_minutes: 690,
            end_minutes: 1050,
            paid_minutes: 360,
        }),
        "M2" => Some(ShiftDefinition {
            start_minutes: 720,
            end_minutes: 1080,
            paid_minutes: 360,
        }),

        // 7.5-hour shift
        "SA" => Some(ShiftDefinition {
            start_minutes: 480,
            end_minutes: 960,
            paid_minutes: 450,
        }),

        // 8-hour shifts
        "F" => Some(ShiftDefinition {
            start_minutes: 420,
            end_minutes: 930,
            paid_minutes: 480,
        }),
        "F2" => Some(ShiftDefinition {
            start_minutes: 450,
            end_minutes: 960,
            paid_minutes: 480,
        }),
        "F4" => Some(ShiftDefinition {
            start_minutes: 480,
            end_minutes: 990,
            paid_minutes: 480,
        }),
        "M5" => Some(ShiftDefinition {
            start_minutes: 510,
            end_minutes: 1020,
            paid_minutes: 480,
        }),
        "M" => Some(ShiftDefinition {
            start_minutes: 570,
            end_minutes: 1080,
            paid_minutes: 480,
        }),

        // 8.5-hour shift
        "GS" => Some(ShiftDefinition {
            start_minutes: 480,
            end_minutes: 1020,
            paid_minutes: 510,
        }),

        // Unknown shift code
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_shift_definitions() {
        let cases = [
            // Code, start, end, paid minutes

            // 4-hour shifts
            ("H1", 450, 690, 240),
            ("H3", 480, 720, 240),
            ("H6", 540, 780, 240),
            ("H7", 660, 900, 240),
            ("H4", 720, 960, 240),
            ("H5", 780, 1020, 240),
            ("H2", 810, 1050, 240),

            // 6-hour shifts
            ("F6", 420, 780, 360),
            ("F1", 450, 810, 360),
            ("S6", 480, 840, 360),
            ("NH", 540, 900, 360),
            ("MD", 600, 960, 360),
            ("M3", 660, 1020, 360),
            ("M1", 690, 1050, 360),
            ("M2", 720, 1080, 360),

            // 7.5-hour shift
            ("SA", 480, 960, 450),

            // 8-hour shifts
            ("F", 420, 930, 480),
            ("F2", 450, 960, 480),
            ("F4", 480, 990, 480),
            ("M5", 510, 1020, 480),
            ("M", 570, 1080, 480),

            // 8.5-hour shift
            ("GS", 480, 1020, 510),
        ];

        for (code, start, end, paid) in cases {
            let expected = ShiftDefinition {
                start_minutes: start,
                end_minutes: end,
                paid_minutes: paid,
            };

            assert_eq!(
                get_shift(code),
                Some(expected),
                "Incorrect definition for shift {code}"
            );
        }
    }

    #[test]
    fn test_shift_methods() {
        // Code, duration, break, start, end
        let cases = [
            ("F1", 360, 0, "07:30", "13:30"),
            ("SA", 480, 30, "08:00", "16:00"),
            ("F2", 510, 30, "07:30", "16:00"),
            ("GS", 540, 30, "08:00", "17:00"),
        ];

        for (code, duration, break_minutes, start, end) in cases {
            let shift = get_shift(code).unwrap();

            assert_eq!(shift.duration_minutes(), duration, "{code}");
            assert_eq!(shift.break_minutes(), break_minutes, "{code}");
            assert_eq!(shift.start_time(), start, "{code}");
            assert_eq!(shift.end_time(), end, "{code}");
        }
    }

    #[test]
    fn test_unknown_shift_code() {
        assert_eq!(get_shift("INVALID"), None);
    }

    #[test]
    fn test_empty_shift_code() {
        assert_eq!(get_shift(""), None);
    }

    #[test]
    fn test_non_working_codes() {
        assert_eq!(get_shift("X"), None);
        assert_eq!(get_shift("U"), None);
    }

    #[test]
    fn test_shift_time_consistency() {
        for code in SHIFT_CODES {
            let shift = get_shift(code)
                .expect("Expected a valid shift definition");

            assert!(
                shift.start_minutes < shift.end_minutes,
                "Invalid start or end time for shift {code}"
            );

            assert!(
                shift.end_minutes <= 1440,
                "Shift {code} extends beyond the day"
            );

            assert!(
                shift.paid_minutes > 0,
                "Shift {code} has no paid working time"
            );

            assert!(
                shift.paid_minutes
                    <= shift.end_minutes - shift.start_minutes,
                "Paid minutes exceed attendance duration for {code}"
            );
        }
    }
}
