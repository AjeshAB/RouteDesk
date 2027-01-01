//! The shape of a field that is built in.

use crate::shared::stored_enum;

stored_enum! {
    /// What a field holds, and so which input it gets.
    pub enum FieldType {
        /// One line of text.
        Text = "text",
        /// Several lines of text.
        LongText = "long_text",
        /// A number, not negative.
        Number = "number",
        /// A day, `YYYY-MM-DD`.
        Date = "date",
        /// One of the field's options.
        Choice = "choice",
        /// Yes or no.
        YesNo = "yes_no",
    }
}

/// One optional detail of a record, as the catalogue describes it.
#[derive(Debug, Clone, Copy)]
pub struct Field {
    /// Stored name. Unique within a kind of record. Never change it.
    pub key: &'static str,
    /// Name shown to people.
    pub label: &'static str,
    /// What it holds.
    pub field_type: FieldType,
    /// Unit shown behind the label, such as `ms`. Often empty.
    pub unit: &'static str,
    /// The possible values of a choice.
    pub options: &'static [&'static str],
    /// Whether customers must not see it.
    pub is_internal: bool,
}

impl Field {
    /// Starts a field of the given type.
    const fn new(key: &'static str, label: &'static str, field_type: FieldType) -> Self {
        Self {
            key,
            label,
            field_type,
            unit: "",
            options: &[],
            is_internal: false,
        }
    }

    /// One line of text.
    pub(super) const fn text(key: &'static str, label: &'static str) -> Self {
        Self::new(key, label, FieldType::Text)
    }

    /// Several lines of text.
    pub(super) const fn long_text(key: &'static str, label: &'static str) -> Self {
        Self::new(key, label, FieldType::LongText)
    }

    /// A number with a unit, which may be empty.
    pub(super) const fn number(key: &'static str, label: &'static str, unit: &'static str) -> Self {
        let mut field = Self::new(key, label, FieldType::Number);
        field.unit = unit;
        field
    }

    /// A day.
    pub(super) const fn date(key: &'static str, label: &'static str) -> Self {
        Self::new(key, label, FieldType::Date)
    }

    /// One of several options.
    pub(super) const fn choice(
        key: &'static str,
        label: &'static str,
        options: &'static [&'static str],
    ) -> Self {
        let mut field = Self::new(key, label, FieldType::Choice);
        field.options = options;
        field
    }

    /// Yes or no.
    pub(super) const fn yes_no(key: &'static str, label: &'static str) -> Self {
        Self::new(key, label, FieldType::YesNo)
    }

    /// Hides the field from customers.
    pub(super) const fn internal(mut self) -> Self {
        self.is_internal = true;
        self
    }
}

/// Built-in fields under one heading.
#[derive(Debug, Clone, Copy)]
pub struct FieldGroup {
    /// Stable name of the group.
    pub key: &'static str,
    /// Heading.
    pub label: &'static str,
    /// Its fields, in order.
    pub fields: &'static [Field],
}
