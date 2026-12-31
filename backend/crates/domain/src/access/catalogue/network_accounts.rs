//! Network cloud accounts: cloud accounts that manage network devices.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See accounts.
pub const VIEW: Permission = Permission::define("network_accounts.view");
/// Add an account.
pub const CREATE: Permission = Permission::define("network_accounts.create");
/// Change an account and link devices.
pub const EDIT: Permission = Permission::define("network_accounts.edit");
/// Remove an account.
pub const DELETE: Permission = Permission::define("network_accounts.delete");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "network_accounts",
    label: "Network cloud accounts",
    description: "Cloud accounts that manage network devices",
    group: ModuleGroup::Administration,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See accounts",
            audience: Audience::Operations,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Add an account",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change an account and link devices",
            audience: Audience::Operations,
        },
        Action {
            permission: DELETE,
            label: "Delete",
            description: "Remove an account",
            audience: Audience::Operations,
        },
    ],
};
