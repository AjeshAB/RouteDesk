//! Details of a device on a link.

use crate::fields::{Field, FieldGroup};

/// The fields, by heading.
pub(super) const GROUPS: &[FieldGroup] = &[
    FieldGroup {
        key: "device",
        label: "Device",
        fields: &[
            Field::text("make", "Make"),
            Field::text("model", "Model"),
            Field::text("serial_number", "Serial number"),
            Field::text("mac_address", "MAC address"),
            Field::text("firmware", "Firmware"),
            Field::text("position", "Where it is"),
        ],
    },
    FieldGroup {
        key: "ownership",
        label: "Ownership",
        fields: &[
            Field::choice("owner", "Owner", &["ISP", "Customer", "Us"]),
            Field::number("deposit", "Deposit paid", ""),
            Field::date("warranty_end", "Warranty ends"),
            Field::date("installed_on", "Installed on"),
            Field::date("returned_on", "Returned on"),
        ],
    },
];
