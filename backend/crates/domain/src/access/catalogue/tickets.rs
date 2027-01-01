//! Tickets: requests and problems, and who works on them.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See tickets.
pub const VIEW: Permission = Permission::define("tickets.view");
/// Raise a ticket. Customers also need it to answer.
pub const CREATE: Permission = Permission::define("tickets.create");
/// Work on tickets and change their status.
pub const EDIT: Permission = Permission::define("tickets.edit");
/// Assign tickets to team members.
pub const ASSIGN: Permission = Permission::define("tickets.assign");
/// Share saved views with all staff.
pub const SHARE_VIEWS: Permission = Permission::define("tickets.share_views");
/// Remove a ticket.
pub const DELETE: Permission = Permission::define("tickets.delete");
/// Change statuses, types, priorities and other settings of the helpdesk.
pub const CONFIGURE: Permission = Permission::define("tickets.configure");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "tickets",
    label: "Tickets",
    description: "Requests and problems, and who works on them",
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
            description: "Raise a ticket. Customers can also answer in theirs",
            audience: Audience::Both,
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
            description: "As a Lead, decide who in the team works on a ticket",
            audience: Audience::Operations,
        },
        Action {
            permission: SHARE_VIEWS,
            label: "Share views",
            description: "Save ticket views that all staff see, and change them",
            audience: Audience::Operations,
        },
        Action {
            permission: DELETE,
            label: "Delete",
            description: "Remove a ticket with its notes and files",
            audience: Audience::Operations,
        },
        Action {
            permission: CONFIGURE,
            label: "Change settings",
            description: "Change ticket statuses, types, priorities and other settings",
            audience: Audience::Operations,
        },
    ],
};
