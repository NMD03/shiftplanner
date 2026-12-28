use std::collections::BTreeMap;

use chrono::{Datelike, Weekday};
use serde::Serialize;

use crate::schedule::{DayAssignment, MonthlySchedule};

/// Planned work of one person. Vacation hours are not part of `paid_minutes`.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Statistics {
    pub shifts: u32,
    pub paid_minutes: u32,
    pub weekend_shifts: u32,
    pub days_off: u32,
    pub vacation_days: u32,
    /// Only from months where the PDF shows a target. The actual time includes vacation.
    pub target_minutes: u32,
    pub actual_minutes: u32,
    pub months_with_target: u32,
    /// Sorted by paid time, then by code.
    pub codes: Vec<CodeCount>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct CodeCount {
    pub code: String,
    pub paid_minutes: u16,
    pub count: u32,
}

/// Adds up one person's months.
pub fn statistics(schedules: &[MonthlySchedule]) -> Statistics {
    let mut result = Statistics::default();
    let mut counts: BTreeMap<(u16, &str), u32> = BTreeMap::new();

    for day in schedules.iter().flat_map(|schedule| &schedule.days) {
        match &day.assignment {
            DayAssignment::Work(shift) => {
                result.shifts += 1;
                result.paid_minutes += u32::from(shift.paid_minutes);
                if matches!(day.date.weekday(), Weekday::Sat | Weekday::Sun) {
                    result.weekend_shifts += 1;
                }
                *counts.entry((shift.paid_minutes, &day.code)).or_default() += 1;
            }
            DayAssignment::DayOff => result.days_off += 1,
            DayAssignment::Vacation => result.vacation_days += 1,
            DayAssignment::Unassigned => {}
        }
    }

    for (target, actual) in schedules.iter().filter_map(MonthlySchedule::target_and_actual) {
        result.target_minutes += target;
        result.actual_minutes += actual;
        result.months_with_target += 1;
    }

    result.codes = counts
        .into_iter()
        .map(|((paid_minutes, code), count)| CodeCount {
            code: code.to_string(),
            paid_minutes,
            count,
        })
        .collect();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::PdfHours;

    #[test]
    fn test_statistics_over_two_months() {
        // 1 January 2027 is a Friday, 1 February 2027 a Monday.
        let mut january = ["X"; 31];
        january[0] = "F2";
        january[1] = "F1";
        january[2] = "U";
        january[3] = "";
        let mut february = ["X"; 28];
        february[0] = "F1";
        let mut schedules = [
            MonthlySchedule::from_codes(2027, 1, &january).unwrap(),
            MonthlySchedule::from_codes(2027, 2, &february).unwrap(),
        ];
        // The PDF had F1 on the 1st, which the user changed to F2. Only January has totals.
        let mut day_minutes = vec![0; 31];
        day_minutes[..3].copy_from_slice(&[360, 360, 480]);
        schedules[0].hours = Some(PdfHours {
            target_minutes: 1200,
            day_minutes,
            total_missing: false,
        });

        let count = |code: &str, paid_minutes, count| CodeCount {
            code: code.to_string(),
            paid_minutes,
            count,
        };
        assert_eq!(
            statistics(&schedules),
            Statistics {
                shifts: 3,
                paid_minutes: 480 + 360 + 360,
                weekend_shifts: 1,
                days_off: 27 + 27,
                vacation_days: 1,
                target_minutes: 1200,
                actual_minutes: 480 + 360 + 480,
                months_with_target: 1,
                codes: vec![count("F1", 360, 2), count("F2", 480, 1)],
            }
        );
    }

    #[test]
    fn test_statistics_without_months() {
        assert_eq!(statistics(&[]), Statistics::default());
    }
}
