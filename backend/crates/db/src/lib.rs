//! PostgreSQL access.
//!
//! One file per record type holds all the SQL for that record. Functions take a
//! `&mut PgConnection`, so the caller decides what belongs in one transaction.
//! No business rules live here.

mod alert_owner;
mod constraint;
mod pool;
mod stored;

pub mod alert_emails;
pub mod alert_facts;
pub mod alert_pauses;
pub mod alert_recipients;
pub mod alert_rules;
pub mod alerts;
pub mod billing_profiles;
pub mod change_log;
pub mod charges;
pub mod contacts;
pub mod countries;
pub mod custom_fields;
pub mod customer_tickets;
pub mod dashboard;
pub mod equipment;
pub mod expenses;
pub mod failed_logins;
pub mod field_settings;
pub mod file_removals;
pub mod files;
pub mod invoice_lines;
pub mod invoices;
pub mod isp_costs;
pub mod isp_payment_lines;
pub mod isp_payments;
pub mod isp_refunds;
pub mod isps;
pub mod link_check_slots;
pub mod link_checks;
pub mod link_credentials;
pub mod link_groups;
pub mod link_monitors;
pub mod link_report;
pub mod link_stages;
pub mod link_status_periods;
pub mod links;
pub mod lists;
pub mod live_links;
pub mod locations;
pub mod monitor_filters;
pub mod number_series;
pub mod password_resets;
pub mod payments;
pub mod projects;
pub mod report_entries;
pub mod role_sets;
pub mod roles;
pub mod saved_replies;
pub mod search;
pub mod sellers;
pub mod sessions;
pub mod site_imports;
pub mod staff_absences;
pub mod tax_categories;
pub mod teams;
pub mod ticket_alert_facts;
pub mod ticket_assignees;
pub mod ticket_clocks;
pub mod ticket_entries;
pub mod ticket_entry_types;
pub mod ticket_outages;
pub mod ticket_priorities;
pub mod ticket_rules;
pub mod ticket_search;
pub mod ticket_settings;
pub mod ticket_sharing;
pub mod ticket_statuses;
pub mod ticket_targets;
pub mod ticket_timer;
pub mod ticket_types;
pub mod ticket_views;
pub mod ticket_watchers;
pub mod tickets;
pub mod users;
pub mod work_calendars;

pub use constraint::violated_constraint;
pub use pool::{MIGRATOR, connect};
