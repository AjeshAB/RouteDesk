//! Settings: the lists that screens offer as choices, and the fields of forms.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See the lists.
pub const VIEW: Permission = Permission::define("settings.view");
/// Add to a list, rename a choice or switch it off.
pub const EDIT: Permission = Permission::define("settings.edit");
/// Add fields, and say which ones forms show or require.
pub const EDIT_FIELDS: Permission = Permission::define("settings.edit_fields");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "settings",
    label: "Settings",
    description: "Lists of choices and the fields of forms",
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
        Action {
            permission: EDIT_FIELDS,
            label: "Edit form fields",
            description: "Add fields of your own, and choose which fields are shown or required",
            audience: Audience::Operations,
        },
    ],
};
