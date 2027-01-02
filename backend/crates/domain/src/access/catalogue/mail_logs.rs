//! Mail logs: every email that RouteDesk sends or reads.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See the mail log and its summary on the dashboard.
pub const VIEW: Permission = Permission::define("mail_logs.view");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "mail_logs",
    label: "Mail logs",
    description: "Every email sent or received, with its addresses and status",
    group: ModuleGroup::Administration,
    actions: &[Action {
        permission: VIEW,
        label: "View",
        description: "See every email that was sent or received, and which ones failed",
        audience: Audience::Operations,
    }],
};
