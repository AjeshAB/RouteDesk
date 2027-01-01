//! Dashboard: totals, statistics and team summaries.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// Open the home dashboard.
pub const VIEW: Permission = Permission::define("dashboard.view");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "dashboard",
    label: "Dashboard",
    description: "Totals, statistics and team summaries",
    group: ModuleGroup::Overview,
    actions: &[Action {
        permission: VIEW,
        label: "View",
        description: "Open the home dashboard",
        audience: Audience::Both,
    }],
};
