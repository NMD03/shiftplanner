use chrono::DateTime;

use crate::schedule::{DayAssignment, MonthlySchedule};

/// Creates the content of an .ics calendar file with one event per shift.
/// `created_ms` is the current time in milliseconds since 1970; the core does not read the clock.
pub fn calendar_file(schedule: &MonthlySchedule, created_ms: i64) -> String {
    let created = DateTime::from_timestamp_millis(created_ms)
        .unwrap_or_default()
        .format("%Y%m%dT%H%M%SZ");

    let mut lines = vec![
        "BEGIN:VCALENDAR".to_string(),
        "VERSION:2.0".to_string(),
        "PRODID:-//shiftplanner//EN".to_string(),
    ];

    for day in &schedule.days {
        let DayAssignment::Work(shift) = &day.assignment else {
            continue;
        };
        // No time zone: the times mean local time wherever the calendar is.
        let start = day.at(shift.start_minutes).format("%Y%m%dT%H%M%S");
        let end = day.at(shift.end_minutes).format("%Y%m%dT%H%M%S");

        lines.extend([
            "BEGIN:VEVENT".to_string(),
            // The same day always gets the same UID, so calendars can recognize the event.
            format!("UID:{}@shiftplanner", day.date),
            format!("DTSTAMP:{created}"),
            format!("DTSTART:{start}"),
            format!("DTEND:{end}"),
            format!("SUMMARY:Shift {}", day.code),
            "END:VEVENT".to_string(),
        ]);
    }

    lines.push("END:VCALENDAR".to_string());

    // The format requires Windows line endings, also after the last line.
    lines.join("\r\n") + "\r\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calendar_file() {
        let mut codes = ["X"; 31];
        codes[3] = "F1";
        codes[4] = "U";
        codes[5] = "";
        let schedule = MonthlySchedule::from_codes(2027, 1, &codes).unwrap();

        assert_eq!(
            calendar_file(&schedule, 0),
            "BEGIN:VCALENDAR\r\n\
             VERSION:2.0\r\n\
             PRODID:-//shiftplanner//EN\r\n\
             BEGIN:VEVENT\r\n\
             UID:2027-01-04@shiftplanner\r\n\
             DTSTAMP:19700101T000000Z\r\n\
             DTSTART:20270104T073000\r\n\
             DTEND:20270104T133000\r\n\
             SUMMARY:Shift F1\r\n\
             END:VEVENT\r\n\
             END:VCALENDAR\r\n"
        );
    }
}
