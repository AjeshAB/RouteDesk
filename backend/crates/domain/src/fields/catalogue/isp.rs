//! Details of an internet provider.

use crate::fields::{Field, FieldGroup};

/// The fields, by heading.
pub(super) const GROUPS: &[FieldGroup] = &[
    FieldGroup {
        key: "support",
        label: "Support",
        fields: &[
            Field::text("support_phone", "Support phone"),
            Field::text("support_email", "Support email"),
            Field::text("support_hours", "Support hours"),
            Field::text("portal_url", "Customer portal address"),
            Field::long_text("ticket_steps", "How to raise a complaint"),
        ],
    },
    FieldGroup {
        key: "company",
        label: "Company",
        fields: &[
            Field::text("legal_name", "Legal name"),
            Field::text("tax_number", "Tax number"),
            Field::long_text("payment_instructions", "How we pay them"),
            Field::long_text("isp_notes", "Notes"),
        ],
    },
];
