//! Whether a form shows a detail and insists on it.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::{RecordKind, RequiredFrom};
use crate::shared::{DomainError, Validator};

/// Whether a detail is shown, and from when it is required.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct FieldRule {
    /// Whether forms and pages show it. A hidden detail keeps its values.
    pub is_shown: bool,
    /// From when it has to be filled in. Empty if it is always optional.
    pub required_from: Option<RequiredFrom>,
}

impl Default for FieldRule {
    /// Shown and optional, as every built-in detail starts.
    fn default() -> Self {
        Self {
            is_shown: true,
            required_from: None,
        }
    }
}

impl FieldRule {
    /// Checks the rule for a detail of this kind of record.
    pub fn checked(self, record: RecordKind) -> Result<Self, DomainError> {
        let mut validator = Validator::default();
        self.check(record, &mut validator);
        validator.finish()?;
        Ok(self)
    }

    /// Adds the rule's problems to those of the rest of a form.
    pub(super) fn check(self, record: RecordKind, validator: &mut Validator) {
        validator
            .check(
                "required_from",
                self.required_from.is_none_or(|from| from.fits(record)),
                "Only links have stages. Choose optional or always required.",
            )
            .check(
                "required_from",
                self.is_shown || self.required_from.is_none(),
                "Nobody can fill in a hidden field. Show it or make it optional.",
            );
    }
}

/// The rule of a built-in detail, where it differs from the default.
#[derive(Debug, Clone)]
pub struct FieldSetting {
    /// Stored name of the detail.
    pub key: String,
    /// Its rule.
    pub rule: FieldRule,
}
