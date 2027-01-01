//! The values of one record in one row.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::fields::Details;

/// Filled-in values by stored name.
///
/// The columns have checked the types already, so the getters treat another
/// type as missing.
#[derive(Debug, Default)]
pub(super) struct RowValues(BTreeMap<String, Value>);

impl RowValues {
    /// Adds a value.
    pub(super) fn insert(&mut self, key: &str, value: Value) {
        self.0.insert(key.to_owned(), value);
    }

    /// Takes out a text.
    pub(super) fn text(&mut self, key: &str) -> Option<String> {
        match self.0.remove(key) {
            Some(Value::String(text)) => Some(text),
            _ => None,
        }
    }

    /// Takes out a number.
    pub(super) fn number(&mut self, key: &str) -> Option<f64> {
        self.0.remove(key)?.as_f64()
    }

    /// Takes out a number without decimals.
    pub(super) fn whole(&mut self, key: &str) -> Option<i32> {
        self.0.remove(key)?.as_i64()?.try_into().ok()
    }

    /// Takes out a yes or no.
    pub(super) fn yes_no(&mut self, key: &str) -> Option<bool> {
        self.0.remove(key)?.as_bool()
    }

    /// Everything that was not taken out: the optional details.
    pub(super) fn into_details(self) -> Details {
        Details::from_values(self.0)
    }
}
