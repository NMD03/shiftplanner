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
}
