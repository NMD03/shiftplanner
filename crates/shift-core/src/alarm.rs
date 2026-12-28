use chrono::{NaiveDateTime, NaiveTime, TimeDelta};
use serde::Deserialize;

use crate::schedule::{DayAssignment, ScheduledShift};

/// The user's own times, in minutes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AlarmPreferences {
    pub preparation_minutes: u16,
    pub commute_minutes: u16,
    pub buffer_minutes: u16,
}

impl AlarmPreferences {
    /// Time between the alarm and the start of the shift.
    pub fn lead_time(&self) -> TimeDelta {
        TimeDelta::minutes(
            i64::from(self.preparation_minutes)
                + i64::from(self.commute_minutes)
                + i64::from(self.buffer_minutes),
        )
    }
}

/// Local wake-up time for a working day, `None` for any other day.
// shortcut: ignores clock changes between alarm and shift start; add a time zone if a shift can start before about 05:00.
pub fn alarm_time(day: &ScheduledShift, preferences: &AlarmPreferences) -> Option<NaiveDateTime> {
    let DayAssignment::Work(shift) = &day.assignment else {
        return None;
    };

    let midnight = day.date.and_time(NaiveTime::MIN);
    let start = midnight + TimeDelta::minutes(i64::from(shift.start_minutes));

    Some(start - preferences.lead_time())
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    fn alarm(code: &str, preparation: u16, commute: u16, buffer: u16) -> Option<String> {
        let date = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let day = ScheduledShift::new(date, code).unwrap();
        let preferences = AlarmPreferences {
            preparation_minutes: preparation,
            commute_minutes: commute,
            buffer_minutes: buffer,
        };

        alarm_time(&day, &preferences).map(|time| time.to_string())
    }

    #[test]
    fn test_alarm_uses_preferences() {
        // F1 starts at 07:30.
        assert_eq!(alarm("F1", 45, 30, 15).unwrap(), "2027-01-01 06:00:00");
        assert_eq!(alarm("F1", 60, 30, 15).unwrap(), "2027-01-01 05:45:00");
        assert_eq!(alarm("F1", 0, 0, 0).unwrap(), "2027-01-01 07:30:00");
    }

    #[test]
    fn test_alarm_on_previous_day() {
        assert_eq!(alarm("F1", 240, 240, 0).unwrap(), "2026-12-31 23:30:00");
    }

    #[test]
    fn test_no_alarm_without_shift() {
        for code in ["X", "U", ""] {
            assert_eq!(alarm(code, 45, 30, 15), None);
        }
    }
}
