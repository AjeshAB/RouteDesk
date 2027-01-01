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
/// Complete an installation or report that it failed.
pub const UPDATE_DELIVERY: Permission = Permission::define("links.update_delivery");
/// Approve or refuse the order of a new link.
pub const APPROVE_ORDER: Permission = Permission::define("links.approve_order");
/// Accept an installed link, or send it back.
pub const ACCEPT: Permission = Permission::define("links.accept");
/// Show Wi-Fi passwords.
pub const REVEAL_WIFI_PASSWORDS: Permission = Permission::define("links.reveal_wifi_passwords");
/// Show router, ISP portal and connection passwords.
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
            label: "Update installation",
            description: "Complete an installation or report that it failed",
            audience: Audience::Operations,
        },
        Action {
            permission: APPROVE_ORDER,
            label: "Approve orders",
            description: "Approve or refuse the order of a new link",
            audience: Audience::Operations,
        },
        Action {
            permission: ACCEPT,
            label: "Accept links",
            description: "Accept an installed link, or send it back",
            audience: Audience::Operations,
        },
        Action {
            permission: REVEAL_WIFI_PASSWORDS,
            label: "Reveal Wi-Fi passwords",
            description: "Show Wi-Fi passwords",
            audience: Audience::Operations,
        },
        Action {
            permission: REVEAL_PASSWORDS,
            label: "Reveal other passwords",
            description: "Show router, ISP portal and connection passwords",
            audience: Audience::Operations,
        },
    ],
};
