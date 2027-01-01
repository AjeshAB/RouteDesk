//! Calculating with money.
//!
//! Amounts are whole hundredths of the currency (paise for rupees). Every
//! function rounds to the nearest hundredth, with halves going up.

/// `amount` × `part` / `whole`. A `whole` of zero or less counts as 1.
pub fn share_of(amount: i64, part: i64, whole: i64) -> i64 {
    let whole = i128::from(whole.max(1));
    let product = i128::from(amount) * i128::from(part);
    let rounded = (2 * product + whole).div_euclid(2 * whole);
    i64::try_from(rounded).unwrap_or(i64::MAX)
}

/// A percentage of `amount`, given in hundredths of a percent: 900 is 9%.
pub fn percent_of(amount: i64, rate_bp: i32) -> i64 {
    share_of(amount, i64::from(rate_bp), 10_000)
}

/// Writes an amount for a message, such as "INR 1500.00".
pub fn plain_amount(amount: i64, currency: &str) -> String {
    let sign = if amount < 0 { "-" } else { "" };
    let amount = amount.unsigned_abs();
    format!("{currency} {sign}{}.{:02}", amount / 100, amount % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_halves_up() {
        assert_eq!(percent_of(850_000, 900), 76_500);
        assert_eq!(percent_of(50, 900), 5); // 4.5
        assert_eq!(share_of(100, 1, 3), 33);
        assert_eq!(share_of(200, 1, 3), 67);
    }

    #[test]
    fn writes_plain_amounts() {
        assert_eq!(plain_amount(150_005, "INR"), "INR 1500.05");
        assert_eq!(plain_amount(-5, "INR"), "INR -0.05");
    }

    #[test]
    fn large_amounts_do_not_overflow() {
        assert_eq!(share_of(100_000_000_000_000, 31, 31), 100_000_000_000_000);
    }
}
