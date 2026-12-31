//! Field-by-field differences.

use serde::Serialize;
use serde_json::{Map, Value, json};

/// The fields that differ between two versions of a record.
///
/// Never add passwords or tokens: the change log is meant to be read.
#[derive(Debug, Default)]
pub struct Changes(Map<String, Value>);

impl Changes {
    /// Records `field` if its value differs.
    #[must_use]
    pub fn compare<T: Serialize + PartialEq>(mut self, field: &str, from: &T, to: &T) -> Self {
        if from != to {
            self.0
                .insert(field.to_owned(), json!({ "from": from, "to": to }));
        }
        self
    }

    /// Records the starting value of `field` on a new record.
    #[must_use]
    pub fn initial<T: Serialize>(mut self, field: &str, to: &T) -> Self {
        self.0
            .insert(field.to_owned(), json!({ "from": null, "to": to }));
        self
    }

    /// Whether nothing differs.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The stored form.
    pub fn into_json(self) -> Value {
        Value::Object(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_fields_that_differ() {
        let changes = Changes::default()
            .compare("name", &"A", &"B")
            .compare("active", &true, &true);
        assert_eq!(
            changes.into_json(),
            json!({ "name": { "from": "A", "to": "B" } })
        );
    }
}
