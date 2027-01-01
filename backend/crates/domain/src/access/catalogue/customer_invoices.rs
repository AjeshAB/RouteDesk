//! Customer invoices: invoices sent to customers.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See invoices.
pub const VIEW: Permission = Permission::define("customer_invoices.view");
/// Create an invoice.
pub const CREATE: Permission = Permission::define("customer_invoices.create");
/// Change, verify or update the status of an invoice.
pub const EDIT: Permission = Permission::define("customer_invoices.edit");
/// Pay their own invoices online.
pub const PAY: Permission = Permission::define("customer_invoices.pay");
/// Download invoices.
pub const EXPORT: Permission = Permission::define("customer_invoices.export");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "customer_invoices",
    label: "Customer invoices",
    description: "Invoices sent to customers",
    group: ModuleGroup::Finance,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See invoices",
            audience: Audience::Both,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Prepare drafts of invoices that are due",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Issue invoices, take them back and record payments",
            audience: Audience::Operations,
        },
        Action {
            permission: PAY,
            label: "Pay online",
            description: "Pay their own invoices online",
            audience: Audience::Customer,
        },
        Action {
            permission: EXPORT,
            label: "Export",
            description: "Download invoices",
            audience: Audience::Operations,
        },
    ],
};
