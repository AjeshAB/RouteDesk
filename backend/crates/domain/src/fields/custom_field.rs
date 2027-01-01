//! Fields that an administrator adds.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::{FieldRule, FieldType, RecordKind};
use crate::shared::{DomainError, Validator, tidy_required};

/// The heading for fields that fit under none of the built-in ones.
pub const EXTRA_GROUP: &str = "extra";
/// What the stored names of custom fields start with. No built-in one does.
pub(super) const KEY_PREFIX: &str = "extra_";
/// Most choices that one field can offer.
const MAX_OPTIONS: usize = 100;

/// A field that an administrator added.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
pub struct CustomField {
    /// Field id.
    pub id: Uuid,
    /// The kind of record it belongs to.
    pub record: RecordKind,
    /// What it holds. Never changes, because stored values would stop fitting.
    #[serde(rename = "type")]
    pub field_type: FieldType,
    /// Everything that can change.
    #[serde(flatten)]
    pub input: CustomFieldInput,
}

impl CustomField {
    /// The name under which records store its value.
    pub fn key(&self) -> String {
        format!("{KEY_PREFIX}{}", self.id.simple())
    }
}

/// A new field.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct NewCustomField {
    /// The kind of record it belongs to.
    pub record: RecordKind,
    /// What it holds.
    #[serde(rename = "type")]
    pub field_type: FieldType,
    /// Everything that can change later.
    pub field: CustomFieldInput,
}

/// What an administrator can change about their field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct CustomFieldInput {
    /// Name shown to people. Unique within the kind of record.
    pub label: String,
    /// The heading it stands under: a built-in one, or `extra`.
    pub group_key: String,
    /// Unit of a number, such as `ms`. Often empty.
    #[serde(default)]
    pub unit: String,
    /// The possible values of a choice.
    #[serde(default)]
    pub options: Vec<String>,
    /// Whether customers must not see it.
    pub is_internal: bool,
    /// Whether it is shown and required.
    pub rule: FieldRule,
}

impl CustomFieldInput {
    /// Cleans and checks the input.
    pub fn checked(self, record: RecordKind, field_type: FieldType) -> Result<Self, DomainError> {
        let mut options: Vec<String> = Vec::new();
        if field_type == FieldType::Choice {
            for option in self.options.iter().map(|option| tidy_required(option)) {
                if !option.is_empty() && !options.contains(&option) {
                    options.push(option);
                }
            }
        }
        let input = Self {
            label: tidy_required(&self.label),
            unit: match field_type {
                FieldType::Number => tidy_required(&self.unit),
                _ => String::new(),
            },
            options,
            ..self
        };
        let mut validator = Validator::default();
        input.rule.check(record, &mut validator);
        let built_in = || record.groups().iter().flat_map(|group| group.fields);
        validator
            .text("label", &input.label, 80)
            .check(
                "label",
                !input.label.to_lowercase().contains("password"),
                "Passwords are not safe here. Store them under a link's logins, where they are encrypted.",
            )
            .check(
                "label",
                !built_in().any(|field| field.label.eq_ignore_ascii_case(&input.label)),
                "There is a built-in field with this name.",
            )
            .check(
                "group_key",
                input.group_key == EXTRA_GROUP
                    || record.groups().iter().any(|group| group.key == input.group_key),
                "Choose one of the headings.",
            )
            .check(
                "unit",
                input.unit.chars().count() <= 20,
                "Use 20 characters or fewer.",
            )
            .check(
                "options",
                field_type != FieldType::Choice || !input.options.is_empty(),
                "Enter at least one choice.",
            )
            .check(
                "options",
                input.options.len() <= MAX_OPTIONS
                    && input.options.iter().all(|option| option.chars().count() <= 80),
                &format!("Use at most {MAX_OPTIONS} choices of 80 characters or fewer."),
            )
            .finish()?;
        Ok(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::RequiredFrom;

    fn input(label: &str) -> CustomFieldInput {
        CustomFieldInput {
            label: label.to_owned(),
            group_key: EXTRA_GROUP.to_owned(),
            unit: "ms".to_owned(),
            options: vec![" Red ".to_owned(), "Red".to_owned(), String::new()],
            is_internal: false,
            rule: FieldRule::default(),
        }
    }

    #[test]
    fn keeps_only_what_fits_the_type() {
        let choice = input(" Colour ").checked(RecordKind::Link, FieldType::Choice);
        let choice = choice.unwrap();
        assert_eq!(
            (choice.label.as_str(), choice.unit.as_str(), choice.options),
            ("Colour", "", vec!["Red".to_owned()])
        );
        let number = input("Delay").checked(RecordKind::Link, FieldType::Number);
        let number = number.unwrap();
        assert_eq!((number.unit.as_str(), number.options.len()), ("ms", 0));
    }

    #[test]
    fn refuses_passwords_and_names_of_built_in_fields() {
        for label in ["Camera password", "plan name", " "] {
            assert!(
                input(label)
                    .checked(RecordKind::Link, FieldType::Text)
                    .is_err(),
                "{label:?}"
            );
        }
    }

    #[test]
    fn only_links_can_require_a_field_at_a_stage() {
        let mut field = input("Gate code");
        field.rule.required_from = Some(RequiredFrom::Live);
        assert!(
            field
                .clone()
                .checked(RecordKind::Link, FieldType::Text)
                .is_ok()
        );
        assert!(field.checked(RecordKind::Project, FieldType::Text).is_err());
    }
}
