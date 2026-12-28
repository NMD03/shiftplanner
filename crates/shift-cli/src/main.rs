use shift_core::shift::get_shift;

fn main() {
    let code = "F1";

    match get_shift(code) {
        Some(shift) => {
            println!(
                "Shift {code}: {} - {}, {} paid minutes",
                shift.start_time(),
                shift.end_time(),
                shift.paid_minutes
            );
        }
        None => {
            println!("Unknown shift code: {code}");
        }
    }
}
