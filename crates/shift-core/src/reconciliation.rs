use serde::Serialize;

use crate::schedule::{DayAssignment, MonthlySchedule, ScheduledShift};

/// One day that differs between two versions of a schedule.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ScheduleChange<'a> {
    pub kind: ChangeKind,
    pub old: &'a ScheduledShift,
    pub new: &'a ScheduledShift,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub enum ChangeKind {
    ShiftAdded,
    ShiftChanged,
    ShiftRemoved,
    /// The new schedule has no entry. The user must decide, because this is not a confirmed day off.
    EntryMissing,
    /// No shift before or after, for example a day off that became vacation.
    NonWorkingDay,
}

fn change_kind(old: &DayAssignment, new: &DayAssignment) -> ChangeKind {
    match (old, new) {
        (_, DayAssignment::Unassigned) => ChangeKind::EntryMissing,
        (DayAssignment::Work(_), DayAssignment::Work(_)) => ChangeKind::ShiftChanged,
        (_, DayAssignment::Work(_)) => ChangeKind::ShiftAdded,
        (DayAssignment::Work(_), _) => ChangeKind::ShiftRemoved,
        _ => ChangeKind::NonWorkingDay,
    }
}

/// Lists the days that differ. Returns `None` if the schedules are for different months.
pub fn compare<'a>(
    old: &'a MonthlySchedule,
    new: &'a MonthlySchedule,
) -> Option<Vec<ScheduleChange<'a>>> {
    if (old.year, old.month) != (new.year, new.month) {
        return None;
    }

    let changes = old
        .days
        .iter()
        .zip(&new.days)
        .filter(|(old, new)| old != new)
        .map(|(old, new)| ScheduleChange {
            kind: change_kind(&old.assignment, &new.assignment),
            old,
            new,
        })
        .collect();

    Some(changes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// January 2027 starting with `codes`, followed by days off.
    fn january(codes: &[&str]) -> MonthlySchedule {
        let mut all = codes.to_vec();
        all.resize(31, "X");
        MonthlySchedule::from_codes(2027, 1, &all).unwrap()
    }

    #[test]
    fn test_compare_finds_each_kind_of_change() {
        let old = january(&["F1", "F1", "X", "F2", "F2", "X"]);
        let new = january(&["F1", "F6", "S6", "X", "", "U"]);

        let changes = compare(&old, &new).unwrap();
        let found: Vec<_> = changes
            .into_iter()
            .map(|c| (c.new.date.to_string(), c.kind))
            .collect();

        assert_eq!(
            found,
            [
                ("2027-01-02".to_string(), ChangeKind::ShiftChanged),
                ("2027-01-03".to_string(), ChangeKind::ShiftAdded),
                ("2027-01-04".to_string(), ChangeKind::ShiftRemoved),
                ("2027-01-05".to_string(), ChangeKind::EntryMissing),
                ("2027-01-06".to_string(), ChangeKind::NonWorkingDay),
            ]
        );
    }

    #[test]
    fn test_compare_same_schedule() {
        let schedule = january(&["F1"]);

        assert_eq!(compare(&schedule, &schedule), Some(vec![]));
    }

    #[test]
    fn test_compare_different_months() {
        let february = MonthlySchedule::from_codes(2027, 2, &["X"; 28]).unwrap();

        assert_eq!(compare(&january(&[]), &february), None);
    }
}
