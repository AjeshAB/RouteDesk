//! NOC wall: down and weak links across all projects.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// Open the NOC wall.
pub const VIEW: Permission = Permission::define("noc_wall.view");
/// Save filters of the wall for everyone who sees it.
pub const SHARE_FILTERS: Permission = Permission::define("noc_wall.share_filters");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "noc_wall",
    label: "NOC wall",
    description: "Down and weak links across all projects",
    group: ModuleGroup::Network,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "Open the NOC wall",
            audience: Audience::Operations,
        },
        Action {
            permission: SHARE_FILTERS,
            label: "Share filters",
            description: "Save filters of the wall for everyone who sees it",
            audience: Audience::Operations,
        },
    ],
};
