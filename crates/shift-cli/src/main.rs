use shift_core::schedule::DayAssignment;

fn main() {
    let code = "F1";

    match DayAssignment::from_code(code) {
        Some(DayAssignment::Work(shift)) => {
            println!(
                "Shift {code}: {} - {}, {} paid minutes",
                shift.start_time(),
                shift.end_time(),
                shift.paid_minutes
            );
        }
        Some(DayAssignment::DayOff) => println!("Day off"),
        Some(DayAssignment::Vacation) => println!("Vacation"),
        Some(DayAssignment::Unassigned) => println!("No entry in the schedule"),
        None => println!("Unknown code: {code}"),
    }
}
