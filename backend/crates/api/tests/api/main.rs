//! Tests of the API as callers see it, each against its own fresh database.
//!
//! One test program with a file per feature, which builds and runs faster than
//! one program per file.

// A failed unwrap is how a test's set-up reports a problem.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod alerts;
mod auth;
mod billing_profiles;
mod charges;
mod contact_requests;
mod contacts;
mod customer_tickets;
mod dashboard;
mod demo;
mod devices;
mod email_reports;
mod expenses;
mod fields;
mod files;
mod history;
mod invoices;
mod isp_payments;
mod isps;
mod link_credentials;
mod link_tickets;
mod links;
mod lists;
mod locations;
mod mail_logs;
mod modules;
mod monitoring;
mod monitoring_load;
mod monitoring_tickets;
mod noc_wall;
mod password_reset;
mod payment_tickets;
mod projects;
mod reports;
mod role_sets;
mod roles;
mod saved_replies;
mod search;
mod sellers;
mod site_imports;
mod support;
mod tax_categories;
mod teams;
mod ticket_alerts;
mod ticket_emails;
mod ticket_outages;
mod ticket_rules;
mod ticket_search;
mod ticket_settings;
mod ticket_sharing;
mod ticket_targets;
mod ticket_views;
mod tickets;
mod two_factor;
mod users;
