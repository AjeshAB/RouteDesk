//! Details of a ticket. Each ticket type chooses which of them it asks for.

use crate::fields::{Field, FieldGroup};

/// The fields, by heading.
pub(super) const GROUPS: &[FieldGroup] = &[
    FieldGroup {
        key: "contact",
        label: "Contact and follow-up",
        fields: &[
            Field::text("contact_name", "Contact person"),
            Field::text("contact_phone", "Contact phone"),
            Field::text("isp_complaint_number", "ISP complaint number").internal(),
            Field::date("follow_up_on", "Follow up on").internal(),
        ],
    },
    FieldGroup {
        key: "outcome",
        label: "Outcome",
        fields: &[
            Field::text("cause", "Cause"),
            Field::long_text("solution", "How it was solved"),
        ],
    },
];
