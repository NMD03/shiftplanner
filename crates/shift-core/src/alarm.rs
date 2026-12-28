use chrono::{NaiveDateTime, TimeDelta};
use serde::Deserialize;

use crate::schedule::{DayAssignment, ScheduledShift};

/// When the alarm rings, and for which shifts it does not.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AlarmPreferences {
    pub lead: LeadTime,
    /// Shifts that start at this minute of the day or later get no alarm.
    pub no_alarm_from_minutes: Option<u16>,
    /// Shifts with these codes get no alarm.
    pub no_alarm_codes: Vec<String>,
}

/// How long before a shift the alarm rings, in minutes.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "type")]
pub enum LeadTime {
    Parts {
        preparation_minutes: u16,
        commute_minutes: u16,
        buffer_minutes: u16,
    },
    Total {
        total_minutes: u16,
    },
}

impl LeadTime {
    /// Time between the alarm and the start of the shift.
    pub fn duration(&self) -> TimeDelta {
        let minutes = match self {
            LeadTime::Parts {
                preparation_minutes,
                commute_minutes,
                buffer_minutes,
            } => {
                i64::from(*preparation_minutes)
                    + i64::from(*commute_minutes)
                    + i64::from(*buffer_minutes)
            }
            LeadTime::Total { total_minutes } => i64::from(*total_minutes),
        };

        TimeDelta::minutes(minutes)
    }
}

/// Local wake-up time, `None` if the day has no shift or its shift needs no alarm.
// shortcut: ignores clock changes between alarm and shift start; add a time zone if a shift can start before about 05:00.
pub fn alarm_time(day: &ScheduledShift, preferences: &AlarmPreferences) -> Option<NaiveDateTime> {
    let DayAssignment::Work(shift) = &day.assignment else {
        return None;
    };

    let starts_late = preferences
        .no_alarm_from_minutes
        .is_some_and(|limit| shift.start_minutes >= limit);
    if starts_late || preferences.no_alarm_codes.contains(&day.code) {
        return None;
    }

    Some(day.at(shift.start_minutes) - preferences.lead.duration())
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    fn alarm(code: &str, lead: LeadTime) -> Option<String> {
        alarm_with_rules(code, lead, None, &[])
    }

    fn alarm_with_rules(
        code: &str,
        lead: LeadTime,
        no_alarm_from_minutes: Option<u16>,
        no_alarm_codes: &[&str],
    ) -> Option<String> {
        let preferences = AlarmPreferences {
            lead,
            no_alarm_from_minutes,
            no_alarm_codes: no_alarm_codes.iter().map(|code| code.to_string()).collect(),
        };
        let date = NaiveDate::from_ymd_opt(2027, 1, 1).unwrap();
        let day = ScheduledShift::new(date, code).unwrap();

        alarm_time(&day, &preferences).map(|time| time.to_string())
    }

    fn parts(preparation: u16, commute: u16, buffer: u16) -> LeadTime {
        LeadTime::Parts {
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
        let total = LeadTime::Total { total_minutes: 100 };

        assert_eq!(alarm("F1", total).unwrap(), "2027-01-01 05:50:00");
    }

    #[test]
    fn test_alarm_on_previous_day() {
        assert_eq!(alarm("F1", parts(240, 240, 0)).unwrap(), "2026-12-31 23:30:00");
    }

    #[test]
    fn test_no_alarm_for_late_shifts() {
        // M3 starts at 11:00, MD at 10:00.
        let alarm_before_eleven =
            |code| alarm_with_rules(code, parts(45, 30, 15), Some(660), &[]).is_some();

        assert!(alarm_before_eleven("MD"));
        assert!(!alarm_before_eleven("M3"));
        assert!(!alarm_before_eleven("M2"));
    }

    #[test]
    fn test_no_alarm_for_chosen_codes() {
        let alarm_except_md =
            |code| alarm_with_rules(code, parts(45, 30, 15), None, &["MD"]).is_some();

        assert!(!alarm_except_md("MD"));
        assert!(alarm_except_md("M2"));
    }

    #[test]
    fn test_no_alarm_without_shift() {
        for code in ["X", "U", ""] {
            assert_eq!(alarm(code, parts(45, 30, 15)), None);
        }
    }
}
