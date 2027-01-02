//! Details of a location.

use crate::fields::{Field, FieldGroup};

/// The fields, by heading.
pub(super) const GROUPS: &[FieldGroup] = &[
    FieldGroup {
        key: "site",
        label: "Site",
        // The customer's own name for the site, which their tickets and
        // spreadsheets use, next to our code such as L-0001.
        fields: &[Field::text("site_id", "Site ID")],
    },
    FieldGroup {
        key: "address",
        label: "More about the address",
        fields: &[
            Field::text("landmark", "Landmark"),
            Field::text("district", "District"),
            Field::text("floor", "Floor"),
            Field::date("opening_date", "Opening date"),
        ],
    },
    FieldGroup {
        key: "access",
        label: "Getting in",
        fields: &[
            Field::text("working_hours", "Working hours"),
            Field::text("weekly_holiday", "Weekly holiday"),
            Field::yes_no("entry_permission", "Entry permission needed"),
            Field::long_text("entry_notes", "How to get permission"),
            Field::text("building_contact", "Building owner or manager"),
            Field::text("rack_position", "Rack or router position"),
        ],
    },
    FieldGroup {
        key: "power",
        label: "Power",
        fields: &[
            Field::yes_no("has_ups", "UPS"),
            Field::yes_no("has_generator", "Generator"),
            Field::number("backup_hours", "Power backup", "hours"),
            Field::yes_no("has_earthing", "Earthing"),
        ],
    },
    FieldGroup {
        key: "network",
        label: "Network on site",
        fields: &[
            Field::text("firewall", "Firewall"),
            Field::text("switch", "Switch"),
            Field::text("monitoring_device", "Monitoring device"),
            Field::text("sdwan_serial", "SD-WAN serial number"),
            Field::text("local_network", "Local network range"),
        ],
    },
    FieldGroup {
        key: "notes",
        label: "Notes",
        fields: &[Field::long_text("remarks", "Internal remarks").internal()],
    },
];
