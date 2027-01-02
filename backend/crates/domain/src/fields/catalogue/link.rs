//! Details of an ISP link, from the plan to its ending.

use crate::fields::{Field, FieldGroup};

/// The fields, by heading.
pub(super) const GROUPS: &[FieldGroup] = &[
    FieldGroup {
        key: "plan",
        label: "Plan",
        fields: &[
            Field::text("plan_name", "Plan name"),
            Field::choice(
                "medium",
                "Medium",
                &["Fibre", "Copper", "Wireless", "Satellite"],
            ),
            Field::number("committed_mbps", "Guaranteed speed", "Mbps"),
            Field::text("contention_ratio", "Sharing ratio"),
            Field::number("fair_usage_gb", "Fair usage limit", "GB"),
            Field::number("speed_after_limit_mbps", "Speed after the limit", "Mbps"),
        ],
    },
    FieldGroup {
        key: "account",
        label: "ISP account",
        fields: &[
            Field::text("customer_id", "Customer ID"),
            Field::text("account_id", "Account ID"),
            Field::text("account_number", "Account number"),
            Field::text("registered_name", "Registered name"),
            Field::text("registered_mobile", "Registered mobile"),
            Field::text("registered_email", "Registered email"),
        ],
    },
    FieldGroup {
        key: "service",
        label: "Service promise",
        fields: &[
            Field::number("uptime_percent", "Uptime promised", "%"),
            Field::number("repair_hours", "Repair time", "hours"),
            Field::number("latency_limit_ms", "Latency limit", "ms"),
            Field::number("loss_limit_percent", "Packet loss limit", "%"),
            Field::date("contract_start", "Contract start"),
            Field::number("contract_months", "Contract length", "months"),
            Field::date("lock_in_end", "Lock-in ends"),
            Field::number("notice_days", "Notice period", "days"),
            Field::date("renewal_date", "Renewal date"),
        ],
    },
    FieldGroup {
        key: "order",
        label: "Order",
        fields: &[
            Field::date("requested_on", "Requested on"),
            Field::text("requested_by", "Requested by"),
            Field::long_text("feasibility_notes", "Feasibility notes").internal(),
            Field::text("quote_reference", "Quote reference").internal(),
            Field::text("order_number", "Purchase order number").internal(),
            Field::date("order_date", "Purchase order date").internal(),
            Field::date("promised_date", "Promised date"),
        ],
    },
    FieldGroup {
        key: "installation",
        label: "Installation",
        fields: &[
            Field::date("visit_date", "Visit date"),
            Field::text("visit_time", "Visit time"),
            Field::text("installer_name", "Installer name"),
            Field::text("installer_phone", "Installer phone"),
            Field::text("installer_company", "Installer company"),
            Field::text("installer_id", "Installer ID number"),
            Field::text("site_person", "Our person on site"),
            Field::date("installed_on", "Installed on"),
            Field::long_text("cable_route", "Cable route"),
            Field::number("cable_length_m", "Cable length", "m"),
            Field::text("fibre_box_position", "Fibre box position"),
            Field::long_text("work_done", "Work done"),
            Field::long_text("installation_problems", "Problems").internal(),
            Field::text("delay_reason", "Reason for delay"),
        ],
    },
    FieldGroup {
        key: "addresses",
        label: "IP addresses",
        fields: &[
            Field::choice("ip_type", "Address type", &["Static", "Dynamic"]),
            Field::long_text("static_ipv4", "Static IPv4 addresses"),
            Field::text("subnet_mask", "Subnet mask"),
            Field::text("gateway", "Gateway"),
            Field::text("dns_servers", "DNS servers"),
            Field::text("ipv6", "IPv6 range"),
            Field::number("block_size", "Number of addresses", ""),
            Field::text("reverse_dns", "Reverse DNS"),
            Field::text("open_ports", "Open ports"),
        ],
    },
    FieldGroup {
        key: "connection",
        label: "Connection",
        fields: &[
            Field::choice("connection_method", "Method", &["PPPoE", "Static", "DHCP"]),
            Field::number("vlan", "VLAN", ""),
            Field::number("mtu", "MTU", ""),
            Field::yes_no("remote_management", "Remote management"),
        ],
    },
    FieldGroup {
        key: "acceptance",
        label: "Acceptance test",
        fields: &[
            Field::date("tested_on", "Tested on"),
            Field::number("measured_download_mbps", "Measured download", "Mbps"),
            Field::number("measured_upload_mbps", "Measured upload", "Mbps"),
            Field::number("measured_latency_ms", "Measured latency", "ms"),
            Field::number("measured_loss_percent", "Measured packet loss", "%"),
            Field::text("accepted_by", "Accepted by"),
        ],
    },
    FieldGroup {
        key: "ending",
        label: "Ending",
        fields: &[
            Field::date("notice_given_on", "Notice given on"),
            Field::yes_no("equipment_returned", "Equipment returned"),
            Field::yes_no("deposit_refunded", "Deposit refunded"),
            Field::yes_no("final_bill_settled", "Final bill settled"),
        ],
    },
    FieldGroup {
        key: "notes",
        label: "Notes",
        fields: &[Field::long_text("notes", "Internal notes").internal()],
    },
];
