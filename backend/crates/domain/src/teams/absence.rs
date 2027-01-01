//! People who are away for a while.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::shared::{DomainError, Validator};

/// Whether a person is away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct StaffAbsence {
    /// Whether they are away now.
    pub is_away: bool,
    /// When they are back. Empty if nobody knows, or if they are here.
    pub back_at: Option<DateTime<Utc>>,
}

impl StaffAbsence {
    /// Checks the input.
    pub fn checked(self, now: DateTime<Utc>) -> Result<Self, DomainError> {
        let input = Self {
            back_at: self.back_at.filter(|_| self.is_away),
            ..self
        };
        Validator::default()
            .check(
                "back_at",
                input.back_at.is_none_or(|back_at| back_at > now),
                "Choose a later day.",
            )
            .finish()?;
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    #[test]
    fn nobody_comes_back_before_now() {
        let now = Utc::now();
        let absence = |is_away, days| StaffAbsence {
            is_away,
            back_at: Some(now + TimeDelta::days(days)),
        };
        assert!(absence(true, 2).checked(now).is_ok());
        assert!(absence(true, -2).checked(now).is_err());
        // Someone who is here has nowhere to come back from.
        assert_eq!(absence(false, -2).checked(now).unwrap().back_at, None);
    }
}
