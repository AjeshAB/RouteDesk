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

    /// Compares two versions of a whole record. Pass `None` for a record that is
    /// new or gone.
    ///
    /// Optional details are compared one by one. Ids, timestamps and counts are
    /// left out: where a record refers to another one, its name is compared
    /// instead, and a count says nothing about the record itself.
    pub fn between<T: Serialize>(before: Option<&T>, after: Option<&T>) -> Self {
        let (from, to) = (flatten(before), flatten(after));
        let mut changes = Map::new();
        for key in from.keys().chain(to.keys()) {
            let (old, new) = (from.get(key), to.get(key));
            if old != new {
                changes.insert(key.clone(), json!({ "from": old, "to": new }));
            }
        }
        Self(changes)
    }

    /// Puts `owner` in front of every field, for records that are shown as part
    /// of another one: "Contact Asha: phone".
    #[must_use]
    pub fn labelled(self, owner: &str) -> Self {
        Self(
            self.0
                .into_iter()
                .map(|(field, change)| (format!("{owner}: {field}"), change))
                .collect(),
        )
    }

    /// Adds the differences of another record that changed at the same time.
    #[must_use]
    pub fn and(mut self, other: Self) -> Self {
        self.0.extend(other.0);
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

/// Groups of fields inside a record that are compared one by one.
const PARTS: [&str; 4] = ["details", "rules", "cycle", "rule"];

/// Lists a record's filled-in fields, with those of its parts next to them.
fn flatten<T: Serialize>(record: Option<&T>) -> Map<String, Value> {
    let mut fields = Map::new();
    if let Some(Ok(Value::Object(object))) = record.map(serde_json::to_value) {
        for (key, value) in object {
            match value {
                Value::Object(part) if PARTS.contains(&key.as_str()) => fields.extend(part),
                value => {
                    fields.insert(key, value);
                }
            }
        }
    }
    fields.retain(|key, value| {
        let is_technical = key == "id" || key.ends_with("_id") && key != "circuit_id";
        let is_empty = value.is_null() || value.as_array().is_some_and(Vec::is_empty);
        !is_technical && !key.ends_with("_at") && !key.ends_with("_count") && !is_empty
    });
    fields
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

    #[test]
    fn compares_details_one_by_one_and_skips_ids() {
        let before = json!({ "id": 1, "isp_id": 1, "isp_name": "Jio", "details": { "vlan": 10 } });
        let after = json!({ "id": 1, "isp_id": 2, "isp_name": "BSNL", "details": {} });
        assert_eq!(
            Changes::between(Some(&before), Some(&after)).into_json(),
            json!({
                "isp_name": { "from": "Jio", "to": "BSNL" },
                "vlan": { "from": 10, "to": null },
            })
        );
    }
}
