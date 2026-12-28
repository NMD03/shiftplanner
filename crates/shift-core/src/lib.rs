pub fn working_minutes(code: &str) -> Option<u16> {
    match code {
        "F1" => Some(360),
        "F6" => Some(360),
        "F2" => Some(480),
        "SA" => Some(450),
        "GS" => Some(510),
        _ => None,
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_six_hour_shift() {
        assert_eq!(working_minutes("F1"), Some(360));
    }

    #[test]
    fn test_eight_hour_shift() {
        assert_eq!(working_minutes("F2"), Some(480));
    }

    #[test]
    fn test_unkown_hour_shift() {
        assert_eq!(working_minutes("asdf"), None);
    }
}
