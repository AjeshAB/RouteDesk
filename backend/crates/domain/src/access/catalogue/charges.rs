//! Charges: what customers pay, and what ISPs cost.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See what customers pay.
pub const VIEW: Permission = Permission::define("charges.view");
/// Add, change or remove what customers pay.
pub const EDIT: Permission = Permission::define("charges.edit");
/// See what we pay ISPs.
pub const VIEW_COSTS: Permission = Permission::define("charges.view_costs");
/// Add, change or remove what we pay ISPs.
pub const EDIT_COSTS: Permission = Permission::define("charges.edit_costs");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "charges",
    label: "Prices and costs",
    description: "What customers pay for links, and what ISPs cost",
    group: ModuleGroup::Finance,
    actions: &[
        Action {
            permission: VIEW,
            label: "View prices",
            description: "See what customers pay",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit prices",
            description: "Add, change or remove what customers pay",
            audience: Audience::Operations,
        },
        Action {
            permission: VIEW_COSTS,
            label: "View costs",
            description: "See what we pay ISPs",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT_COSTS,
            label: "Edit costs",
            description: "Add, change or remove what we pay ISPs",
            audience: Audience::Operations,
        },
    ],
};
