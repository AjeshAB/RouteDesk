//! Choosing lines of the mail log.

use chrono::NaiveDate;

use super::{MailDirection, MailKind, MailLogStatus};
use crate::shared::DomainError;

/// Limits the mail log. Days count in the time zone of our company.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MailLogFilter {
    /// Part of an address, a subject or a ticket code.
    pub search: Option<String>,
    /// Only sent or only received.
    pub direction: Option<MailDirection>,
    /// Only of this kind.
    pub kind: Option<MailKind>,
    /// Only in this state.
    pub status: Option<MailLogStatus>,
    /// Only from this day on.
    pub from: Option<NaiveDate>,
    /// Only until this day.
    pub to: Option<NaiveDate>,
}

impl MailLogFilter {
    /// Tidies the search and refuses days in the wrong order.
    pub fn checked(self) -> Result<Self, DomainError> {
        if let (Some(from), Some(to)) = (self.from, self.to)
            && from > to
        {
            return Err(DomainError::field(
                "to",
                "The last day comes before the first one. Choose a later day.",
            ));
        }
        let search = self
            .search
            .map(|text| text.trim().to_owned())
            .filter(|text| !text.is_empty());
        Ok(Self { search, ..self })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Option<NaiveDate> {
        Some(text.parse().unwrap())
    }

    #[test]
    fn an_empty_search_is_no_search() {
        let filter = MailLogFilter {
            search: Some("   ".to_owned()),
            ..Default::default()
        };
        assert_eq!(filter.checked().unwrap().search, None);
    }

    #[test]
    fn keeps_the_search_without_spaces_around_it() {
        let filter = MailLogFilter {
            search: Some(" TK-12 ".to_owned()),
            ..Default::default()
        };
        assert_eq!(filter.checked().unwrap().search.as_deref(), Some("TK-12"));
    }

    #[test]
    fn refuses_days_in_the_wrong_order() {
        let filter = MailLogFilter {
            from: day("2027-01-05"),
            to: day("2027-01-01"),
            ..Default::default()
        };
        assert!(filter.checked().is_err());
        let one_day = MailLogFilter {
            from: day("2027-01-05"),
            to: day("2027-01-05"),
            ..Default::default()
        };
        assert!(one_day.checked().is_ok());
    }
}
