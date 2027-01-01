//! Details of a project.

use crate::fields::{Field, FieldGroup};

/// The fields, by heading.
pub(super) const GROUPS: &[FieldGroup] = &[FieldGroup {
    key: "about",
    label: "About the customer",
    fields: &[
        Field::text("industry", "Industry"),
        Field::text("website", "Website"),
        Field::text("account_manager", "Account manager"),
        Field::date("start_date", "Customer since"),
        Field::date("contract_end", "Contract ends"),
        Field::long_text("notes", "Internal notes").internal(),
    ],
}];
