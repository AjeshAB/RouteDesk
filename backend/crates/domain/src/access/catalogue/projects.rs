//! Projects: customers, their contacts and billing details.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See projects.
pub const VIEW: Permission = Permission::define("projects.view");
/// Add a project.
pub const CREATE: Permission = Permission::define("projects.create");
/// Change details, contacts and billing profiles.
pub const EDIT: Permission = Permission::define("projects.edit");
/// Remove a project.
pub const DELETE: Permission = Permission::define("projects.delete");
/// Download project data.
pub const EXPORT: Permission = Permission::define("projects.export");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "projects",
    label: "Projects",
    description: "Customers, their contacts and billing details",
    group: ModuleGroup::Network,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See projects",
            audience: Audience::Both,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Add a project",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change details, contacts and billing profiles",
            audience: Audience::Operations,
        },
        Action {
            permission: DELETE,
            label: "Delete",
            description: "Remove a project",
            audience: Audience::Operations,
        },
        Action {
            permission: EXPORT,
            label: "Export",
            description: "Download project data",
            audience: Audience::Operations,
        },
    ],
};
