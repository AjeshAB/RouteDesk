//! Alerts and email reports: who is told about what.
//!
//! Reading one's own alerts needs no permission. Whoever sets a rule decides who
//! gets them.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See the alert rules and the email reports.
pub const VIEW: Permission = Permission::define("alerts.view");
/// Change who is told about what, pause alerts, and set up email reports.
pub const EDIT: Permission = Permission::define("alerts.edit");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "alerts",
    label: "Alert rules",
    description: "Who is told about what, and when",
    group: ModuleGroup::Network,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See the alert rules and the email reports",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change who is told about what, pause alerts, and set up email reports",
            audience: Audience::Operations,
        },
    ],
};
