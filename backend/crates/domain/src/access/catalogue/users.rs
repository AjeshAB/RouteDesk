//! Users: people who can log in.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See users.
pub const VIEW: Permission = Permission::define("users.view");
/// Add a user.
pub const CREATE: Permission = Permission::define("users.create");
/// Change details, roles and active status.
pub const EDIT: Permission = Permission::define("users.edit");
/// Give a user a new temporary password.
pub const RESET_PASSWORD: Permission = Permission::define("users.reset_password");
/// Remove a user's two-step sign-in, such as after a lost phone.
pub const RESET_TWO_FACTOR: Permission = Permission::define("users.reset_two_factor");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "users",
    label: "Users",
    description: "People who can log in",
    group: ModuleGroup::Administration,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See users",
            audience: Audience::Operations,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Add a user",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change details, roles and active status",
            audience: Audience::Operations,
        },
        Action {
            permission: RESET_PASSWORD,
            label: "Reset password",
            description: "Give a user a new temporary password",
            audience: Audience::Operations,
        },
        Action {
            permission: RESET_TWO_FACTOR,
            label: "Reset two-step sign-in",
            description: "Remove a user's authenticator app, such as after a lost phone",
            audience: Audience::Operations,
        },
    ],
};
