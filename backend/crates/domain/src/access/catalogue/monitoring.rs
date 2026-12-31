//! Live monitoring: live link health, ping checks and monitoring switches.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See live link status.
pub const VIEW: Permission = Permission::define("monitoring.view");
/// Start a live ping check.
pub const PING: Permission = Permission::define("monitoring.ping");
/// Switch monitoring on or off for a link.
pub const TOGGLE: Permission = Permission::define("monitoring.toggle");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "monitoring",
    label: "Live monitoring",
    description: "Live link health, ping checks and monitoring switches",
    group: ModuleGroup::Network,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See live link status",
            audience: Audience::Both,
        },
        Action {
            permission: PING,
            label: "Run ping",
            description: "Start a live ping check",
            audience: Audience::Operations,
        },
        Action {
            permission: TOGGLE,
            label: "Turn on or off",
            description: "Switch monitoring on or off for a link",
            audience: Audience::Operations,
        },
    ],
};
