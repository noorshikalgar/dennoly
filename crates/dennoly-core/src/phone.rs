//! Phone numbers for WhatsApp links.
//!
//! WhatsApp's `wa.me/<number>` wants the full international number as
//! digits only. People type numbers every way ("098765 43210", "+91 98765
//! 43210"), so this tidies them. A ten-digit mobile number is taken to be
//! Indian, the country Dennoly is made for first.

/// Digits only, with the country code, or `None` for an empty input.
pub fn normalize_phone(raw: &str) -> Result<Option<String>, &'static str> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if !trimmed.chars().all(|c| c.is_ascii_digit() || " +-().".contains(c)) {
        return Err("a phone number has only digits, spaces, + - ( )");
    }
    if trimmed[1..].contains('+') || (trimmed.contains('+') && !trimmed.starts_with('+')) {
        return Err("+ only goes at the start of a phone number");
    }
    let international = trimmed.starts_with('+') || trimmed.starts_with("00");
    let mut digits: String = trimmed.chars().filter(char::is_ascii_digit).collect();
    if trimmed.starts_with("00") {
        digits.drain(..2);
    } else if !international {
        // 098765 43210: a trunk zero before a ten-digit Indian number.
        if digits.len() == 11 && digits.starts_with('0') {
            digits.remove(0);
        }
        if digits.len() == 10 && matches!(digits.as_bytes()[0], b'6'..=b'9') {
            digits.insert_str(0, "91");
        }
    }
    if !(8..=15).contains(&digits.len()) || digits.starts_with('0') {
        return Err("enter the number with its country code, like +91 98765 43210");
    }
    Ok(Some(digits))
}

#[cfg(test)]
mod tests {
    use super::normalize_phone as n;

    #[test]
    fn indian_numbers_get_the_country_code() {
        assert_eq!(n("98765 43210"), Ok(Some("919876543210".into())));
        assert_eq!(n("098765-43210"), Ok(Some("919876543210".into())));
        assert_eq!(n("+91 98765 43210"), Ok(Some("919876543210".into())));
        assert_eq!(n("919876543210"), Ok(Some("919876543210".into())));
        assert_eq!(n("0091 98765 43210"), Ok(Some("919876543210".into())));
    }

    #[test]
    fn other_countries_need_a_plus() {
        assert_eq!(n("+971 50 123 4567"), Ok(Some("971501234567".into())));
        assert_eq!(n("+1 (415) 555-0100"), Ok(Some("14155550100".into())));
    }

    #[test]
    fn empty_is_no_number() {
        assert_eq!(n("   "), Ok(None));
    }

    #[test]
    fn rubbish_is_refused() {
        assert!(n("call me").is_err());
        assert!(n("12345").is_err());
        assert!(n("98765+43210").is_err());
        assert!(n("1234567890123456").is_err());
        assert!(n("+0 12345678").is_err());
    }
}
