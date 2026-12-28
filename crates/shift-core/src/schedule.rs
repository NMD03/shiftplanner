use chrono::NaiveDate;

use crate::shift::{ShiftDefinition, get_shift};

/// What the schedule says about one day.
#[derive(Debug, PartialEq, Eq)]
pub enum DayAssignment {
    Work(ShiftDefinition),
    DayOff,
    Vacation,
    /// The schedule has no entry. This does not mean the day is free.
    Unassigned,
}

impl DayAssignment {
    /// Returns `None` for an unknown code.
    pub fn from_code(code: &str) -> Option<DayAssignment> {
        match code {
            "X" => Some(DayAssignment::DayOff),
            "U" => Some(DayAssignment::Vacation),
            "" => Some(DayAssignment::Unassigned),
            _ => get_shift(code).map(DayAssignment::Work),
        }
    }
}

/// The schedule entry for one date.
#[derive(Debug, PartialEq, Eq)]
pub struct ScheduledShift {
    pub date: NaiveDate,
    pub code: String,
    pub assignment: DayAssignment,
}

impl ScheduledShift {
    /// Returns `None` for an unknown code.
    pub fn new(date: NaiveDate, code: &str) -> Option<ScheduledShift> {
        let assignment = DayAssignment::from_code(code)?;

        Some(ScheduledShift {
            date,
            code: code.to_string(),
            assignment,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_work_code() {
        let shift = get_shift("F1").unwrap();

        assert_eq!(
            DayAssignment::from_code("F1"),
            Some(DayAssignment::Work(shift))
        );
    }

    #[test]
    fn test_non_working_codes() {
        assert_eq!(DayAssignment::from_code("X"), Some(DayAssignment::DayOff));
        assert_eq!(DayAssignment::from_code("U"), Some(DayAssignment::Vacation));
        assert_eq!(DayAssignment::from_code(""), Some(DayAssignment::Unassigned));
    }

    #[test]
    fn test_unknown_code() {
        assert_eq!(DayAssignment::from_code("INVALID"), None);
    }

    #[test]
    fn test_scheduled_shift() {
        let date = NaiveDate::from_ymd_opt(2027, 1, 4).unwrap();
        let day = ScheduledShift::new(date, "F1").unwrap();

        assert_eq!(day.date.to_string(), "2027-01-04");
        assert_eq!(day.code, "F1");
        assert_eq!(
            day.assignment,
            DayAssignment::Work(get_shift("F1").unwrap())
        );
    }

    #[test]
    fn test_scheduled_shift_unknown_code() {
        let date = NaiveDate::from_ymd_opt(2027, 1, 4).unwrap();

        assert_eq!(ScheduledShift::new(date, "INVALID"), None);
    }
}
