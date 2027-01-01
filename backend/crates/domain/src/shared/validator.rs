//! Collects every field problem, so a form can show them all at once.

use std::{borrow::Cow, collections::BTreeMap};

use super::DomainError;

/// Field name to the message shown beside that field.
pub type FieldErrors = BTreeMap<Cow<'static, str>, String>;

/// Runs checks one after another and reports all failures together.
#[derive(Default)]
pub struct Validator {
    errors: FieldErrors,
}

impl Validator {
    /// Records `message` for `field` unless `is_valid`. The first message per
    /// field wins.
    pub fn check(
        &mut self,
        field: impl Into<Cow<'static, str>>,
        is_valid: bool,
        message: &str,
    ) -> &mut Self {
        if !is_valid {
            self.errors
                .entry(field.into())
                .or_insert_with(|| message.to_owned());
        }
        self
    }

    /// Checks that trimmed text has between 1 and `max` characters.
    pub fn text(&mut self, field: &'static str, value: &str, max: usize) -> &mut Self {
        self.check(field, !value.trim().is_empty(), "This field is required.")
            .check(
                field,
                value.trim().chars().count() <= max,
                &format!("Use {max} characters or fewer."),
            )
    }

    /// Checks that optional text has at most `max` characters. Use it after
    /// [`tidy`](super::tidy), which turns blank text into `None`.
    pub fn optional_text(
        &mut self,
        field: &'static str,
        value: Option<&String>,
        max: usize,
    ) -> &mut Self {
        self.check(
            field,
            value.is_none_or(|text| text.chars().count() <= max),
            &format!("Use {max} characters or fewer."),
        )
    }

    /// Returns an error if any check failed.
    pub fn finish(&mut self) -> Result<(), DomainError> {
        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(DomainError::Validation(std::mem::take(&mut self.errors)))
        }
    }
}
