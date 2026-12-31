//! Reports: billing reports by organisation and date.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See reports.
pub const VIEW: Permission = Permission::define("reports.view");
/// Download reports.
pub const EXPORT: Permission = Permission::define("reports.export");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "reports",
    label: "Reports",
    description: "Billing reports by organisation and date",
    group: ModuleGroup::Finance,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See reports",
            audience: Audience::Operations,
        },
        Action {
            permission: EXPORT,
            label: "Export",
            description: "Download reports",
            audience: Audience::Operations,
        },
    ],
};
