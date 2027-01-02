//! Use cases: what RouteDesk can do, one file per use case.
//!
//! A service checks permission first, applies the rules from `domain`, and runs
//! its reads and writes in one transaction. It contains no SQL and knows
//! nothing about HTTP, so the API and command line tools share it.

mod context;
mod error;
mod shared;

pub mod alerts;
pub mod auth;
pub mod billing_profiles;
pub mod charges;
pub mod contact_requests;
pub mod contacts;
pub mod customer_tickets;
pub mod dashboard;
pub mod demo;
pub mod devices;
pub mod email_reports;
pub mod expenses;
pub mod fields;
pub mod files;
pub mod history;
pub mod invoices;
pub mod isp_payments;
pub mod isps;
pub mod link_credentials;
pub mod link_equipment;
pub mod links;
pub mod lists;
pub mod locations;
pub mod mail_logs;
pub mod monitoring;
pub mod noc_wall;
pub mod projects;
pub mod reference;
pub mod reports;
pub mod role_sets;
pub mod roles;
pub mod saved_replies;
pub mod search;
pub mod sellers;
pub mod site_imports;
pub mod tax_categories;
pub mod teams;
pub mod ticket_emails;
pub mod ticket_rules;
pub mod ticket_settings;
pub mod ticket_targets;
pub mod ticket_views;
pub mod tickets;
pub mod two_factor;
pub mod users;
pub mod work_calendars;

pub use context::AppContext;
pub use error::{ServiceError, ServiceResult};
