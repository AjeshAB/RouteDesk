//! Organisations: customer organisations and their alert settings.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See organisations.
pub const VIEW: Permission = Permission::define("organisations.view");
/// Add an organisation.
pub const CREATE: Permission = Permission::define("organisations.create");
/// Change details and alert settings.
pub const EDIT: Permission = Permission::define("organisations.edit");
/// Remove an organisation.
pub const DELETE: Permission = Permission::define("organisations.delete");
/// Download organisation data.
pub const EXPORT: Permission = Permission::define("organisations.export");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "organisations",
    label: "Organisations",
    description: "Customer organisations and their alert settings",
    group: ModuleGroup::Network,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See organisations",
            audience: Audience::Both,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Add an organisation",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change details and alert settings",
            audience: Audience::Operations,
        },
        Action {
            permission: DELETE,
            label: "Delete",
            description: "Remove an organisation",
            audience: Audience::Operations,
        },
        Action {
            permission: EXPORT,
            label: "Export",
            description: "Download organisation data",
            audience: Audience::Operations,
        },
    ],
};
