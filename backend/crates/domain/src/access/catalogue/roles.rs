//! Roles and role sets: what each role can do, and bundles of roles.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See roles and role sets.
pub const VIEW: Permission = Permission::define("roles.view");
/// Add a role or role set.
pub const CREATE: Permission = Permission::define("roles.create");
/// Change a role or role set.
pub const EDIT: Permission = Permission::define("roles.edit");
/// Remove a role or role set.
pub const DELETE: Permission = Permission::define("roles.delete");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "roles",
    label: "Roles and role sets",
    description: "What each role can do, and bundles of roles",
    group: ModuleGroup::Administration,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See roles and role sets",
            audience: Audience::Operations,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Add a role or role set",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change a role or role set",
            audience: Audience::Operations,
        },
        Action {
            permission: DELETE,
            label: "Delete",
            description: "Remove a role or role set",
            audience: Audience::Operations,
        },
    ],
};
