//! ISP payments: payments made to internet providers.

use super::{Action, Audience, Module, ModuleGroup};
use crate::access::Permission;

/// See ISP payments.
pub const VIEW: Permission = Permission::define("isp_payments.view");
/// Record a payment and upload proof.
pub const CREATE: Permission = Permission::define("isp_payments.create");
/// Change a payment.
pub const EDIT: Permission = Permission::define("isp_payments.edit");
/// Reject a payment with a reason.
pub const REJECT: Permission = Permission::define("isp_payments.reject");
/// Manage refunds.
pub const REFUND: Permission = Permission::define("isp_payments.refund");

/// The module as shown when editing a role.
pub(super) const MODULE: Module = Module {
    key: "isp_payments",
    label: "ISP payments",
    description: "Payments made to internet providers",
    group: ModuleGroup::Finance,
    actions: &[
        Action {
            permission: VIEW,
            label: "View",
            description: "See ISP payments",
            audience: Audience::Operations,
        },
        Action {
            permission: CREATE,
            label: "Create",
            description: "Record a payment and upload proof",
            audience: Audience::Operations,
        },
        Action {
            permission: EDIT,
            label: "Edit",
            description: "Change a payment",
            audience: Audience::Operations,
        },
        Action {
            permission: REJECT,
            label: "Reject",
            description: "Reject a payment with a reason",
            audience: Audience::Operations,
        },
        Action {
            permission: REFUND,
            label: "Refund",
            description: "Manage refunds",
            audience: Audience::Operations,
        },
    ],
};
