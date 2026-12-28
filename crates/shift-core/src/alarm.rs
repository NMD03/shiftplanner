use chrono::{NaiveDateTime, TimeDelta};
use serde::Deserialize;

use crate::schedule::{DayAssignment, ScheduledShift};

/// How long before a shift the alarm rings, in minutes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type")]
pub enum AlarmPreferences {
    Parts {
        preparation_minutes: u16,
        commute_minutes: u16,
        buffer_minutes: u16,
    },
    Total {
        total_minutes: u16,
    },
}

impl AlarmPreferences {
    /// Time between the alarm and the start of the shift.
    pub fn lead_time(&self) -> TimeDelta {
        let minutes = match self {
            AlarmPreferences::Parts {
                preparation_minutes,
                commute_minutes,
                buffer_minutes,
            } => {
                i64::from(*preparation_minutes)
                    + i64::from(*commute_minutes)
                    + i64::from(*buffer_minutes)
            }
            AlarmPreferences::Total { total_minutes } => i64::from(*total_minutes),
        };

        TimeDelta::minutes(minutes)
    }
}

/// Local wake-up time for a working day, `None` for any other day.
// shortcut: ignores clock changes between alarm and shift start; add a time zone if a shift can start before about 05:00.
pub fn alarm_time(day: &ScheduledShift, preferences: &AlarmPreferences) -> Option<NaiveDateTime> {
    let DayAssignment::Work(shift) = &day.assignment else {
        return None;
    };

    Some(day.at(shift.start_minutes) - preferences.lead_time())
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    fn alarm(code: &str, preferences: AlarmPreferences) -> Option<String> {
        let date = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let day = ScheduledShift::new(date, code).unwrap();

        alarm_time(&day, &preferences).map(|time| time.to_string())
    }

    fn parts(preparation: u16, commute: u16, buffer: u16) -> AlarmPreferences {
        AlarmPreferences::Parts {
            preparation_minutes: preparation,
            commute_minutes: commute,
            buffer_minutes: buffer,
        }
    }

    #[test]
    fn test_alarm_uses_preferences() {
        // F1 starts at 07:30.
        assert_eq!(alarm("F1", parts(45, 30, 15)).unwrap(), "2027-01-01 06:00:00");
        assert_eq!(alarm("F1", parts(60, 30, 15)).unwrap(), "2027-01-01 05:45:00");
        assert_eq!(alarm("F1", parts(0, 0, 0)).unwrap(), "2027-01-01 07:30:00");
    }

    #[test]
    fn test_alarm_uses_total() {
        let total = AlarmPreferences::Total { total_minutes: 100 };

        assert_eq!(alarm("F1", total).unwrap(), "2027-01-01 05:50:00");
    }

    #[test]
    fn test_alarm_on_previous_day() {
        assert_eq!(alarm("F1", parts(240, 240, 0)).unwrap(), "2026-12-31 23:30:00");
    }

    #[test]
    fn test_no_alarm_without_shift() {
        for code in ["X", "U", ""] {
            assert_eq!(alarm(code, parts(45, 30, 15)), None);
        }
    }
}
