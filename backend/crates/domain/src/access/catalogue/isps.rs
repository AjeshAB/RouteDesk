//! ISPs: internet providers and their support contacts.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See isps.
pub const VIEW: Permission = Permission::define("isps.view");
/// Add an ISP.
pub const CREATE: Permission = Permission::define("isps.create");
/// Change an ISP.
pub const EDIT: Permission = Permission::define("isps.edit");
/// Remove an ISP.
pub const DELETE: Permission = Permission::define("isps.delete");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "isps",
    label: "ISPs",
    description: "Internet providers and their support contacts",
    group: ModuleGroup::Network,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See ISPs",
            audience: Audience::Operations,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Add an ISP",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change an ISP",
            audience: Audience::Operations,
        },
        Action {
            permission: DELETE,
            label: "Delete",
            description: "Remove an ISP",
            audience: Audience::Operations,
        },
    ],
};
