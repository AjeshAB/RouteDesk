//! Teams: who works where, and who leads.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See teams and who is in them.
pub const VIEW: Permission = Permission::define("teams.view");
/// Add a team.
pub const CREATE: Permission = Permission::define("teams.create");
/// Change a team and the roles it gives.
pub const EDIT: Permission = Permission::define("teams.edit");
/// Add people to teams and remove them.
pub const MANAGE_MEMBERS: Permission = Permission::define("teams.manage_members");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "teams",
    label: "Teams",
    description: "Teams of staff, with leads and employees",
    group: ModuleGroup::Administration,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See teams and who is in them",
            audience: Audience::Operations,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Add a team",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change a team and the roles it gives",
            audience: Audience::Operations,
        },
        Action {
            permission: MANAGE_MEMBERS,
            label: "Manage people",
            description: "Add and remove people. Finding them also needs \"Users: View\".",
            audience: Audience::Operations,
        },
    ],
};
