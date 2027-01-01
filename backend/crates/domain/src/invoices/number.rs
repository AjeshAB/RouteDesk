//! Numbers of invoices and credit notes.

/// Writes a number such as RD/26-27/00001.
///
/// India allows 16 characters. Prefixes have at most four, which leaves room
/// for 99,999 documents a year.
pub fn document_number(prefix: &str, fiscal_year: &str, number: i32) -> String {
    format!("{prefix}/{fiscal_year}/{number:05}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_the_indian_limit() {
        let number = document_number("ABCD", "26-27", 99_999);
        assert_eq!(number, "ABCD/26-27/99999");
        assert_eq!(number.len(), 16);
    }
}
