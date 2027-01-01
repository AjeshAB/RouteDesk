//! Office expenses: day to day office spending.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See office expenses.
pub const VIEW: Permission = Permission::define("office_expenses.view");
/// Add an expense.
pub const CREATE: Permission = Permission::define("office_expenses.create");
/// Change an expense.
pub const EDIT: Permission = Permission::define("office_expenses.edit");
/// Remove an expense.
pub const DELETE: Permission = Permission::define("office_expenses.delete");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "office_expenses",
    label: "Office expenses",
    description: "Day to day office spending",
    group: ModuleGroup::Finance,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See office expenses",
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
