//! Location expenses: one-off payments per location.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See location expenses.
pub const VIEW: Permission = Permission::define("location_expenses.view");
/// Add an expense.
pub const CREATE: Permission = Permission::define("location_expenses.create");
/// Change an expense.
pub const EDIT: Permission = Permission::define("location_expenses.edit");
/// Remove an expense.
pub const DELETE: Permission = Permission::define("location_expenses.delete");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "location_expenses",
    label: "Location expenses",
    description: "One-off payments per location",
    group: ModuleGroup::Finance,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See location expenses",
            audience: Audience::Operations,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Add an expense",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change an expense",
            audience: Audience::Operations,
        },
        Action {
            permission: DELETE,
            label: "Delete",
            description: "Remove an expense",
            audience: Audience::Operations,
        },
    ],
};
