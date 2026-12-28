use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta};
use serde::{Deserialize, Serialize};

use crate::shift::{ShiftDefinition, get_shift};

/// What the schedule says about one day.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type")]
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
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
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

    /// This date at the given minutes after midnight.
    pub fn at(&self, minutes: u16) -> NaiveDateTime {
        self.date.and_time(NaiveTime::MIN) + TimeDelta::minutes(i64::from(minutes))
    }
}

/// All entries of one month, in date order.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonthlySchedule {
    pub year: i32,
    pub month: u32,
    pub days: Vec<ScheduledShift>,
    /// `None` if the PDF shows no target for this person.
    pub hours: Option<PdfHours>,
}

/// The hours printed in the PDF. They stay as they are when the user changes a day.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfHours {
    /// What the person should work in this month.
    pub target_minutes: u16,
    /// One entry per day, 0 where nothing is printed. Vacation days have hours too.
    pub day_minutes: Vec<u16>,
    /// The PDF shows a target but no sum of the days, for example for somebody who left.
    #[serde(default)]
    pub total_missing: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "type")]
pub enum ScheduleError {
    InvalidMonth { year: i32, month: u32 },
    WrongDayCount { expected: usize, found: usize },
    UnknownCode { date: NaiveDate, code: String },
}

impl MonthlySchedule {
    /// `codes` holds one code per day, starting with the 1st. Use "" for a missing entry.
    pub fn from_codes(
        year: i32,
        month: u32,
        codes: &[&str],
    ) -> Result<MonthlySchedule, ScheduleError> {
        let first = NaiveDate::from_ymd_opt(year, month, 1)
            .ok_or(ScheduleError::InvalidMonth { year, month })?;

        let expected = usize::from(first.num_days_in_month());
        if codes.len() != expected {
            return Err(ScheduleError::WrongDayCount {
                expected,
                found: codes.len(),
            });
        }

        let mut days = Vec::new();
        for (date, code) in first.iter_days().zip(codes) {
            let day = ScheduledShift::new(date, code).ok_or_else(|| {
                ScheduleError::UnknownCode {
                    date,
                    code: code.to_string(),
                }
            })?;
            days.push(day);
        }

        Ok(MonthlySchedule {
            year,
            month,
            days,
            hours: None,
        })
    }

    /// Target and actual minutes. Vacation counts with the hours that the PDF shows for that day.
    pub fn target_and_actual(&self) -> Option<(u32, u32)> {
        let hours = self.hours.as_ref()?;
        let actual = self
            .days
            .iter()
            .zip(&hours.day_minutes)
            .map(|(day, printed)| match &day.assignment {
                DayAssignment::Work(shift) => u32::from(shift.paid_minutes),
                DayAssignment::Vacation => u32::from(*printed),
                DayAssignment::DayOff | DayAssignment::Unassigned => 0,
            })
            .sum();

        Some((u32::from(hours.target_minutes), actual))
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

    #[test]
    fn test_monthly_schedule() {
        let mut codes = ["X"; 28];
        codes[0] = "F1";
        codes[2] = "";

        let schedule = MonthlySchedule::from_codes(2027, 2, &codes).unwrap();

        assert_eq!(schedule.days.len(), 28);
        assert_eq!(schedule.days[0].code, "F1");
        assert_eq!(schedule.days[1].assignment, DayAssignment::DayOff);
        assert_eq!(schedule.days[2].assignment, DayAssignment::Unassigned);
        assert_eq!(schedule.days[27].date.to_string(), "2027-02-28");
    }

    #[test]
    fn test_monthly_schedule_leap_year() {
        assert!(MonthlySchedule::from_codes(2028, 2, &["X"; 29]).is_ok());
    }

    #[test]
    fn test_monthly_schedule_errors() {
        assert_eq!(
            MonthlySchedule::from_codes(2027, 13, &["X"; 31]),
            Err(ScheduleError::InvalidMonth {
                year: 2027,
                month: 13
            })
        );
        assert_eq!(
            MonthlySchedule::from_codes(2027, 1, &["X"; 30]),
            Err(ScheduleError::WrongDayCount {
                expected: 31,
                found: 30
            })
        );

        let mut codes = ["X"; 31];
        codes[4] = "F9";
        assert_eq!(
            MonthlySchedule::from_codes(2027, 1, &codes),
            Err(ScheduleError::UnknownCode {
                date: NaiveDate::from_ymd_opt(2027, 1, 5).unwrap(),
                code: "F9".to_string()
            })
        );
    }
}
