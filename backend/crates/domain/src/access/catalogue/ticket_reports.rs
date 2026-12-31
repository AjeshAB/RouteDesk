//! Ticket reports: team and member ticket counts.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See ticket reports.
pub const VIEW: Permission = Permission::define("ticket_reports.view");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "ticket_reports",
    label: "Ticket reports",
    description: "Team and member ticket counts",
    group: ModuleGroup::Work,
    actions: &[Action {
        permission: VIEW,
        label: "View",
        description: "See ticket reports",
        audience: Audience::Operations,
    }],
};
