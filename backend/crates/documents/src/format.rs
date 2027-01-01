//! Writing amounts.

/// Writes hundredths as an amount with separators: `1_00_000_00` in INR becomes
/// "₹1,00,000.00". India groups by two digits after the first three.
pub(crate) fn money(amount: i64, currency: &str) -> String {
    let is_rupee = currency == "INR";
    let sign = if amount < 0 { "-" } else { "" };
    let symbol = if is_rupee {
        "₹".to_owned()
    } else {
        format!("{currency} ")
    };
    let (whole, part) = (amount.unsigned_abs() / 100, amount.unsigned_abs() % 100);
    let digits = whole.to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        let left = digits.len() - index;
        let is_break = if is_rupee {
            left == 3 || left > 3 && left % 2 == 1
        } else {
            left % 3 == 0
        };
        if index > 0 && is_break {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    format!("{sign}{symbol}{grouped}.{part:02}")
}

/// Writes a number that is stored as a whole number of its `1 / 10^places`,
/// without zeros at the end: 1548 with three places is "1.548".
pub(crate) fn decimal(value: i64, places: usize) -> String {
    let text = format!("{value:0>width$}", width = places + 1);
    let (whole, part) = text.split_at(text.len() - places);
    let part = part.trim_end_matches('0');
    if part.is_empty() {
        whole.to_owned()
    } else {
        format!("{whole}.{part}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rupees_are_grouped_the_indian_way() {
        assert_eq!(money(1_003_000, "INR"), "₹10,030.00");
        assert_eq!(money(1_234_567_805, "INR"), "₹1,23,45,678.05");
        assert_eq!(money(-5_050, "INR"), "-₹50.50");
        assert_eq!(money(1_234_567_805, "EUR"), "EUR 12,345,678.05");
    }

    #[test]
    fn decimals_lose_their_zeros() {
        assert_eq!(decimal(3000, 3), "3");
        assert_eq!(decimal(1548, 3), "1.548");
        assert_eq!(decimal(5, 3), "0.005");
        assert_eq!(decimal(1800, 2), "18");
    }
}
