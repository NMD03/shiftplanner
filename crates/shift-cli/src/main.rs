use shift_core::working_minutes;

fn main() {
    let code = "F1";

    match working_minutes(code) {
        Some(minutes) => {
            println!("Shift {code}: {minutes} working minutes");
        }
        None => {
            println!("Unkown shift code: {code}");
        }
    }
}
