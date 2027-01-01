//! The filled-in details of one record.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;

use super::{FieldType, RecordField, RecordFields, RequiredFrom};
use crate::shared::{DomainError, Validator};

/// Longest single line.
const MAX_TEXT: usize = 300;
/// Longest text of several lines.
const MAX_LONG_TEXT: usize = 4000;

/// Field keys and their values. Holds only what was filled in.
///
/// Values are strings, numbers or booleans, as described by [`RecordFields`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Details(BTreeMap<String, Value>);

impl Details {
    /// Details that still have to be [`checked`](Self::checked).
    pub fn from_values(values: BTreeMap<String, Value>) -> Self {
        Self(values)
    }

    /// Checks every value against its field and drops the empty ones.
    ///
    /// Problems with values are added to `validator`, so a form can show them
    /// with all others. An unknown key is a mistake in the program that sent it
    /// and is refused at once.
    pub fn checked(
        self,
        fields: &RecordFields,
        validator: &mut Validator,
    ) -> Result<Self, DomainError> {
        let mut kept = BTreeMap::new();
        for (key, value) in self.0 {
            let field = fields
                .find(&key)
                .ok_or_else(|| DomainError::field("details", format!("Unknown detail: {key}")))?;
            let Some(value) = tidy_value(value) else {
                continue;
            };
            match problem(field, &value) {
                Some(message) => {
                    validator.check(key, false, &message);
                }
                None => {
                    kept.insert(key, value);
                }
            }
        }
        for field in fields.iter() {
            let is_required =
                field.rule.is_shown && field.rule.required_from == Some(RequiredFrom::Start);
            validator.check(
                field.key.clone(),
                !is_required || kept.contains_key(&field.key),
                "This field is required.",
            );
        }
        Ok(Self(kept))
    }

    /// Whether nothing is filled in.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether a detail is filled in.
    pub fn has(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    /// The value of a number. `None` if it is not filled in.
    pub fn number(&self, key: &str) -> Option<f64> {
        self.0.get(key).and_then(Value::as_f64)
    }

    /// The value of a detail, if it is filled in.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.0.get(key)
    }

    /// Puts other details on top of these. An empty one removes what was there,
    /// once the result is [`checked`](Self::checked).
    #[must_use]
    pub fn merged(mut self, other: Self) -> Self {
        self.0.extend(other.0);
        self
    }

    /// Removes what customers must not see.
    pub fn hide_internal(&mut self, fields: &RecordFields) {
        self.0
            .retain(|key, _| fields.find(key).is_some_and(RecordField::is_for_customers));
    }
}

/// Trims text. Returns `None` for anything that counts as not filled in.
fn tidy_value(value: Value) -> Option<Value> {
    match value {
        Value::Null => None,
        Value::String(text) => {
            let text = text.trim();
            (!text.is_empty()).then(|| Value::String(text.to_owned()))
        }
        value => Some(value),
    }
}

/// Explains why a value does not fit its field, or returns `None` if it does.
fn problem(field: &RecordField, value: &Value) -> Option<String> {
    let text = value.as_str();
    let fits = |max: usize| text.is_some_and(|text| text.chars().count() <= max);
    let (is_valid, message) = match field.field_type {
        FieldType::Text => (
            fits(MAX_TEXT),
            format!("Use {MAX_TEXT} characters or fewer."),
        ),
        FieldType::LongText => (
            fits(MAX_LONG_TEXT),
            format!("Use {MAX_LONG_TEXT} characters or fewer."),
        ),
        FieldType::Number => (
            value.as_f64().is_some_and(|number| number >= 0.0),
            "Enter a number, 0 or more.".to_owned(),
        ),
        FieldType::Date => (
            text.is_some_and(|text| text.parse::<NaiveDate>().is_ok()),
            "Enter a valid date.".to_owned(),
        ),
        FieldType::Choice => (
            // A form cannot offer a new choice for a hidden field, so an old one
            // that is no longer on the list must not stop the record.
            text.is_some_and(|text| field.options.iter().any(|option| option == text))
                || (!field.rule.is_shown && fits(MAX_TEXT)),
            "Choose one of the options.".to_owned(),
        ),
        FieldType::YesNo => (value.is_boolean(), "Choose yes or no.".to_owned()),
    };
    (!is_valid).then_some(message)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::fields::{FieldRule, FieldSetting, RecordKind};

    fn fields() -> RecordFields {
        RecordFields::new(RecordKind::Link, &[], &[])
    }

    fn checked(value: Value) -> Result<Details, DomainError> {
        let details: Details = serde_json::from_value(value).unwrap();
        let mut validator = Validator::default();
        let details = details.checked(&fields(), &mut validator)?;
        validator.finish()?;
        Ok(details)
    }

    #[test]
    fn keeps_only_what_was_filled_in() {
        let details = checked(json!({ "plan_name": " Gold ", "vlan": "", "lock_in_end": null }));
        assert_eq!(
            serde_json::to_value(details.unwrap()).unwrap(),
            json!({ "plan_name": "Gold" })
        );
    }

    #[test]
    fn explains_every_wrong_value() {
        let error = checked(json!({
            "lock_in_end": "31/12/2027", "latency_limit_ms": -1, "medium": "String",
        }))
        .unwrap_err();
        let DomainError::Validation(fields) = error else {
            panic!("expected a validation error");
        };
        assert_eq!(
            fields.keys().collect::<Vec<_>>(),
            ["latency_limit_ms", "lock_in_end", "medium"]
        );
    }

    #[test]
    fn refuses_unknown_keys() {
        assert!(checked(json!({ "wifi_password": "secret" })).is_err());
    }

    #[test]
    fn hides_internal_details() {
        let mut details = checked(json!({ "plan_name": "Gold", "notes": "Slow payer" })).unwrap();
        details.hide_internal(&fields());
        assert_eq!(
            serde_json::to_value(details).unwrap(),
            json!({ "plan_name": "Gold" })
        );
    }

    #[test]
    fn asks_for_what_is_always_required() {
        let setting = FieldSetting {
            key: "vlan".to_owned(),
            rule: FieldRule {
                is_shown: true,
                required_from: Some(RequiredFrom::Start),
            },
        };
        let fields = RecordFields::new(RecordKind::Link, &[setting], &[]);
        let mut validator = Validator::default();
        Details::default().checked(&fields, &mut validator).unwrap();
        assert_eq!(
            validator.finish(),
            Err(DomainError::field("vlan", "This field is required."))
        );
    }
}
