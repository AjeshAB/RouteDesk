//! Describing the optional details of each kind of record.

use domain::{
    access::Actor,
    fields::{Field, RecordKind},
};

/// The fields of one kind of record.
pub struct RecordFields {
    /// Kind of record.
    pub record: RecordKind,
    /// Headings and their fields, in order.
    pub groups: Vec<(&'static str, &'static str, Vec<Field>)>,
}

/// Lists the fields of every kind of record. Customers do not learn about
/// internal ones.
pub fn list_fields(actor: &Actor) -> Vec<RecordFields> {
    RecordKind::ALL
        .into_iter()
        .map(|record| RecordFields {
            record,
            groups: record
                .groups()
                .iter()
                .map(|group| {
                    let fields = group
                        .fields
                        .iter()
                        .filter(|field| !(field.is_internal && actor.is_customer()))
                        .copied()
                        .collect::<Vec<_>>();
                    (group.key, group.label, fields)
                })
                .filter(|(_, _, fields)| !fields.is_empty())
                .collect(),
        })
        .collect()
}
