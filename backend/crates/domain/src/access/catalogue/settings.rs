//! Settings: the lists that screens offer as choices.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See the lists.
pub const VIEW: Permission = Permission::define("settings.view");
/// Add to a list, rename a choice or switch it off.
pub const EDIT: Permission = Permission::define("settings.edit");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "settings",
    label: "Settings",
    description: "Lists of choices, such as link roles and location types",
    group: ModuleGroup::Administration,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See the lists",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Add to a list, rename a choice or switch it off",
            audience: Audience::Operations,
        },
    ],
};
