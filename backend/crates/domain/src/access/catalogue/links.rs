//! ISP links: internet links at each location.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See links.
pub const VIEW: Permission = Permission::define("links.view");
/// Add a link.
pub const CREATE: Permission = Permission::define("links.create");
/// Change a link, or block it with a reason.
pub const EDIT: Permission = Permission::define("links.edit");
/// Remove a link.
pub const DELETE: Permission = Permission::define("links.delete");
/// Change the broadband delivery status.
pub const UPDATE_DELIVERY: Permission = Permission::define("links.update_delivery");
/// Show subscriber, modem and Wi-Fi passwords.
pub const REVEAL_PASSWORDS: Permission = Permission::define("links.reveal_passwords");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "links",
    label: "ISP links",
    description: "Internet links at each location",
    group: ModuleGroup::Network,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See links",
            audience: Audience::Both,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Add a link",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change a link, or block it with a reason",
            audience: Audience::Operations,
        },
        Action {
            permission: DELETE,
            label: "Delete",
            description: "Remove a link",
            audience: Audience::Operations,
        },
        Action {
            permission: UPDATE_DELIVERY,
            label: "Update delivery",
            description: "Change the broadband delivery status",
            audience: Audience::Operations,
        },
        Action {
            permission: REVEAL_PASSWORDS,
            label: "Reveal passwords",
            description: "Show subscriber, modem and Wi-Fi passwords",
            audience: Audience::Operations,
        },
    ],
};
