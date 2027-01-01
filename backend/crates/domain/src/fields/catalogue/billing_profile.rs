//! Details of a billing profile.

use crate::fields::{Field, FieldGroup};

/// The fields, by heading.
pub(super) const GROUPS: &[FieldGroup] = &[FieldGroup {
    key: "billing",
    label: "More billing details",
    fields: &[
        Field::text("pan", "PAN"),
        Field::text("purchase_order_number", "Purchase order number"),
        Field::long_text("billing_notes", "Internal notes").internal(),
    ],
}];
