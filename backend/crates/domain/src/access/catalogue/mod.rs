//! The list of modules and their permissions: the single source of truth.
//!
//! The role editor, the permission checks and the frontend are all driven by
//! this list. To add a module:
//!
//! 1. Add a file here, copying the shape of `users.rs`. Its first action must
//!    be `view`.
//! 2. Declare it below and add its `MODULE` to [`MODULES`].
//!
//! It then appears in the role editor by itself. The protected Admin role gets
//! it automatically; other roles start without it.

pub mod alerts;
pub mod charges;
pub mod customer_invoices;
pub mod dashboard;
mod definition;
pub mod devices;
pub mod isp_payments;
pub mod isps;
pub mod links;
pub mod location_expenses;
pub mod locations;
pub mod mail_logs;
pub mod monitoring;
pub mod network_accounts;
pub mod noc_wall;
pub mod office_expenses;
pub mod projects;

pub mod reports;
pub mod roles;
pub mod settings;
pub mod teams;
pub mod ticket_reports;
pub mod tickets;
pub mod users;

pub use definition::{Action, Audience, Module, ModuleGroup};

/// Every module, in the order people see them.
pub const MODULES: &[Module] = &[
    dashboard::MODULE,
    projects::MODULE,
    locations::MODULE,
    links::MODULE,
    isps::MODULE,
    monitoring::MODULE,
    noc_wall::MODULE,
    alerts::MODULE,
    tickets::MODULE,
    ticket_reports::MODULE,
    charges::MODULE,
    customer_invoices::MODULE,
    isp_payments::MODULE,
    office_expenses::MODULE,
    location_expenses::MODULE,
    reports::MODULE,
    users::MODULE,
    teams::MODULE,
    roles::MODULE,
    settings::MODULE,
    mail_logs::MODULE,
    network_accounts::MODULE,
    devices::MODULE,
];

/// Every action of every module.
pub fn actions() -> impl Iterator<Item = &'static Action> {
    MODULES.iter().flat_map(|module| module.actions)
}

/// Finds an action and its module from a stored permission key.
pub fn find_action(key: &str) -> Option<(&'static Module, &'static Action)> {
    MODULES.iter().find_map(|module| {
        module
            .actions
            .iter()
            .find(|action| action.permission.key() == key)
            .map(|action| (module, action))
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn permission_keys_are_unique() {
        let mut seen = HashSet::new();
        for action in actions() {
            assert!(seen.insert(action.permission), "{:?}", action.permission);
        }
    }

    #[test]
    fn every_module_starts_with_view_and_uses_its_own_prefix() {
        for module in MODULES {
            assert_eq!(
                module.view_permission().key(),
                format!("{}.view", module.key)
            );
            for action in module.actions {
                let prefix = format!("{}.", module.key);
                assert!(action.permission.key().starts_with(&prefix));
            }
        }
    }
}
