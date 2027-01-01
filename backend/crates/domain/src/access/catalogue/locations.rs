//! Locations: sites, addresses and contacts.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See locations.
pub const VIEW: Permission = Permission::define("locations.view");
/// Add a location.
pub const CREATE: Permission = Permission::define("locations.create");
/// Change a location.
pub const EDIT: Permission = Permission::define("locations.edit");
/// Remove a location.
pub const DELETE: Permission = Permission::define("locations.delete");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "locations",
    label: "Locations",
    description: "Sites, addresses and contacts",
    group: ModuleGroup::Network,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See locations",
            audience: Audience::Both,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Add a location",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change a location",
            audience: Audience::Operations,
        },
        Action {
            permission: DELETE,
            label: "Delete",
            description: "Remove a location",
            audience: Audience::Operations,
        },
    ],
};
