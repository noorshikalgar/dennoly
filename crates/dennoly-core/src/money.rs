//! Money is always a whole number of the smallest unit (paise for rupees),
//! never a floating-point number, so sums are exact.

/// An amount in the smallest currency unit (100 paise = ₹1).
pub type Paise = i64;

/// The largest single amount accepted: ₹10,00,00,00,000 (one hundred crore).
/// Far above any household expense, far below where sums could overflow.
pub const MAX_AMOUNT: Paise = 1_000_000_000_000;

/// Checks an amount entered for an expense, income, bill or budget.
pub fn check_amount(paise: Paise) -> Result<Paise, &'static str> {
    if paise <= 0 {
        return Err("the amount must be more than zero");
    }
    if paise > MAX_AMOUNT {
        return Err("the amount is too large");
    }
    Ok(paise)
}

/// Formats paise with Indian digit grouping, e.g. 12345650 → "1,23,456.50".
/// Used for text the server writes itself (CSV, messages); the web app
/// formats with the browser's own locale data.
pub fn format_indian(paise: Paise) -> String {
    let negative = paise < 0;
    let abs = paise.unsigned_abs();
    let rupees = abs / 100;
    let fraction = abs % 100;
    let digits = rupees.to_string();
    let mut grouped = String::new();
    let len = digits.len();
    for (i, ch) in digits.chars().enumerate() {
        // Digits still to come after this one: a comma before the last three,
        // then before every two (1,23,45,678).
        let after = len - i - 1;
        grouped.push(ch);
        if after == 3 || (after > 3 && (after - 3) % 2 == 0) {
            grouped.push(',');
        }
    }
    format!("{}{}.{:02}", if negative { "-" } else { "" }, grouped, fraction)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_are_checked() {
        assert_eq!(check_amount(1), Ok(1));
        assert!(check_amount(0).is_err());
        assert!(check_amount(-500).is_err());
        assert!(check_amount(MAX_AMOUNT + 1).is_err());
        assert_eq!(check_amount(MAX_AMOUNT), Ok(MAX_AMOUNT));
    }

    #[test]
    fn indian_grouping() {
        assert_eq!(format_indian(0), "0.00");
        assert_eq!(format_indian(5), "0.05");
        assert_eq!(format_indian(99_900), "999.00");
        assert_eq!(format_indian(100_000), "1,000.00");
        assert_eq!(format_indian(12_345_650), "1,23,456.50");
        assert_eq!(format_indian(1_000_000_000), "1,00,00,000.00");
        assert_eq!(format_indian(-250_050), "-2,500.50");
    }
}
