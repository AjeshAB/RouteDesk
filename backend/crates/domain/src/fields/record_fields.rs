//! The fields of a record as an administrator set them up.

use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::{
    CustomField, Details, Field, FieldRule, FieldSetting, FieldType, RecordKind,
    custom_field::EXTRA_GROUP,
};
use crate::links::Stage;

/// One optional detail, built in or added by an administrator.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RecordField {
    /// Stored name. Unique within a kind of record.
    pub key: String,
    /// Name shown to people.
    pub label: String,
    /// What it holds.
    #[serde(rename = "type")]
    pub field_type: FieldType,
    /// Unit shown behind the label, such as `ms`. Often empty.
    pub unit: String,
    /// The possible values of a choice.
    pub options: Vec<String>,
    /// Whether customers must not see it.
    pub is_internal: bool,
    /// Whether it is shown and required.
    pub rule: FieldRule,
    /// Id of the field if an administrator added it.
    pub custom_id: Option<Uuid>,
}

impl RecordField {
    /// A built-in field with its rule.
    fn built_in(field: &Field, rule: FieldRule) -> Self {
        Self {
            key: field.key.to_owned(),
            label: field.label.to_owned(),
            field_type: field.field_type,
            unit: field.unit.to_owned(),
            options: field.options.iter().map(ToString::to_string).collect(),
            is_internal: field.is_internal,
            rule,
            custom_id: None,
        }
    }

    /// A field that an administrator added.
    fn custom(field: &CustomField) -> Self {
        Self {
            key: field.key(),
            label: field.input.label.clone(),
            field_type: field.field_type,
            unit: field.input.unit.clone(),
            options: field.input.options.clone(),
            is_internal: field.input.is_internal,
            rule: field.input.rule,
            custom_id: Some(field.id),
        }
    }

    /// Whether customers get to see it.
    pub(super) fn is_for_customers(&self) -> bool {
        self.rule.is_shown && !self.is_internal
    }
}

/// Fields under one heading.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RecordFieldGroup {
    /// Stable name of the group.
    pub key: String,
    /// Heading.
    pub label: String,
    /// Its fields, in order.
    pub fields: Vec<RecordField>,
}

/// Every optional detail of one kind of record.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct RecordFields {
    /// Kind of record.
    pub record: RecordKind,
    /// Its fields, by heading.
    pub groups: Vec<RecordFieldGroup>,
}

impl RecordFields {
    /// Puts the built-in fields, their settings and the custom fields together.
    /// Both lists must be of this kind of record.
    pub fn new(record: RecordKind, settings: &[FieldSetting], custom: &[CustomField]) -> Self {
        let custom_in = |key: &str| {
            custom
                .iter()
                .filter(|field| field.input.group_key == key)
                .map(RecordField::custom)
                .collect::<Vec<_>>()
        };
        let rule_of = |key: &str| {
            settings
                .iter()
                .find(|setting| setting.key == key)
                .map_or_else(FieldRule::default, |setting| setting.rule)
        };
        let mut groups: Vec<_> = record
            .groups()
            .iter()
            .map(|group| {
                let built_in = group
                    .fields
                    .iter()
                    .map(|field| RecordField::built_in(field, rule_of(field.key)));
                RecordFieldGroup {
                    key: group.key.to_owned(),
                    label: group.label.to_owned(),
                    fields: built_in.chain(custom_in(group.key)).collect(),
                }
            })
            .collect();
        groups.push(RecordFieldGroup {
            key: EXTRA_GROUP.to_owned(),
            label: "Other details".to_owned(),
            fields: custom_in(EXTRA_GROUP),
        });
        groups.retain(|group| !group.fields.is_empty());
        Self { record, groups }
    }

    /// Every field, in order.
    pub fn iter(&self) -> impl Iterator<Item = &RecordField> {
        self.groups.iter().flat_map(|group| &group.fields)
    }

    /// Finds a field by its stored name.
    pub fn find(&self, key: &str) -> Option<&RecordField> {
        self.iter().find(|field| field.key == key)
    }

    /// Leaves out what customers must not learn about.
    #[must_use]
    pub fn for_customers(mut self) -> Self {
        for group in &mut self.groups {
            group.fields.retain(RecordField::is_for_customers);
        }
        self.groups.retain(|group| !group.fields.is_empty());
        self
    }

    /// Hides more fields, for a record that is not asked for them. As with every
    /// hidden field, a value that is there already stays.
    #[must_use]
    pub fn hiding(mut self, keys: &[String]) -> Self {
        let fields = self.groups.iter_mut().flat_map(|group| &mut group.fields);
        for field in fields.filter(|field| keys.contains(&field.key)) {
            field.rule = FieldRule {
                is_shown: false,
                required_from: None,
            };
        }
        self
    }

    /// Names the details that a link needs at a stage and does not have.
    pub fn missing_at(&self, stage: Stage, details: &Details) -> Vec<&str> {
        self.iter()
            .filter(|field| field.rule.is_shown && !details.has(&field.key))
            .filter(|field| {
                field
                    .rule
                    .required_from
                    .is_some_and(|from| from.is_due_at(stage))
            })
            .map(|field| field.label.as_str())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::fields::{CustomFieldInput, RequiredFrom};

    fn fields(required_from: RequiredFrom) -> RecordFields {
        let rule = FieldRule {
            is_shown: true,
            required_from: Some(required_from),
        };
        let setting = FieldSetting {
            key: "plan_name".to_owned(),
            rule,
        };
        let custom = CustomField {
            id: Uuid::nil(),
            record: RecordKind::Link,
            field_type: FieldType::Text,
            input: CustomFieldInput {
                label: "Gate code".to_owned(),
                group_key: "plan".to_owned(),
                unit: String::new(),
                options: Vec::new(),
                is_internal: true,
                rule: FieldRule::default(),
            },
        };
        RecordFields::new(RecordKind::Link, &[setting], &[custom])
    }

    #[test]
    fn custom_fields_follow_the_built_in_ones_of_their_heading() {
        let fields = fields(RequiredFrom::Start);
        let plan = &fields.groups[0];
        assert_eq!(plan.fields.last().unwrap().label, "Gate code");
        assert!(fields.groups.iter().all(|group| group.key != EXTRA_GROUP));
        let for_customers = fields.for_customers();
        assert!(for_customers.iter().all(|field| field.label != "Gate code"));
    }

    #[test]
    fn a_detail_is_missed_from_its_stage_on() {
        let fields = fields(RequiredFrom::Ordered);
        let none = Details::default();
        assert!(fields.missing_at(Stage::Feasibility, &none).is_empty());
        assert_eq!(fields.missing_at(Stage::Ordered, &none), ["Plan name"]);
        assert_eq!(fields.missing_at(Stage::Live, &none), ["Plan name"]);
        assert!(fields.missing_at(Stage::Terminated, &none).is_empty());
        let filled = serde_json::from_value(json!({ "plan_name": "Gold" })).unwrap();
        assert!(fields.missing_at(Stage::Live, &filled).is_empty());
    }
}
