//! NOC wall: down and weak links across all organisations.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// Open the NOC wall.
pub const VIEW: Permission = Permission::define("noc_wall.view");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "noc_wall",
    label: "NOC wall",
    description: "Down and weak links across all organisations",
    group: ModuleGroup::Network,
    actions: &[Action {
        permission: VIEW,
        label: "View",
        description: "Open the NOC wall",
        audience: Audience::Operations,
    }],
};
