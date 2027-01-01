//! Tickets: new connection, link down and recurring payment tickets.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See tickets.
pub const VIEW: Permission = Permission::define("tickets.view");
/// Raise a ticket.
pub const CREATE: Permission = Permission::define("tickets.create");
/// Work on tickets and change their status.
pub const EDIT: Permission = Permission::define("tickets.edit");
/// Assign tickets to team members.
pub const ASSIGN: Permission = Permission::define("tickets.assign");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "tickets",
    label: "Tickets",
    description: "New connection, link down and recurring payment tickets",
    group: ModuleGroup::Work,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See tickets",
            audience: Audience::Both,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Raise a ticket",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Work on tickets and change their status",
            audience: Audience::Operations,
        },
        Action {
            permission: ASSIGN,
            label: "Assign",
            description: "Assign tickets to team members",
            audience: Audience::Operations,
        },
    ],
};
