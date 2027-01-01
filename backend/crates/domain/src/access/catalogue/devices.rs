//! Logged-in devices: active logins across all users.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See logged-in devices.
pub const VIEW: Permission = Permission::define("devices.view");
/// End any login.
pub const REVOKE: Permission = Permission::define("devices.revoke");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "devices",
    label: "Logged-in devices",
    description: "Active logins across all users",
    group: ModuleGroup::Administration,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See logged-in devices",
            audience: Audience::Operations,
        },
        Action {
            permission: REVOKE,
            label: "Log out",
            description: "End any login",
            audience: Audience::Operations,
        },
    ],
};
