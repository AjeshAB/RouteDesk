//! RouteDesk's business rules.
//!
//! This crate knows nothing about HTTP or SQL. Rules here are plain functions
//! and types, so they can be read and tested on their own.
//!
//! - [`access`]: modules, permissions and what a signed-in person may do
//! - [`users`], [`roles`], [`teams`], [`sessions`]: the records and their rules
//! - [`two_factor`]: codes from an authenticator app after the password
//! - [`projects`], [`locations`], [`isps`], [`links`], [`contacts`]: customers,
//!   their sites and their internet links
//! - [`charges`], [`tax`], [`sellers`], [`invoices`]: prices and billing
//! - [`isp_payments`], [`expenses`], [`reports`]: what we pay, and what is left
//! - [`fields`]: the optional details of those records
//! - [`files`]: photos, invoices and other files of those records
//! - [`lists`], [`places`]: choices offered on screen
//! - [`site_imports`]: reading locations and links from a spreadsheet
//! - [`tickets`], [`ticket_emails`], [`ticket_rules`], [`ticket_targets`],
//!   [`saved_replies`], [`work_calendars`]: the helpdesk, its emails, its automation
//!   and its clock
//! - [`email_reports`]: lists that go out by email every day, week or month
//! - [`dashboard`]: what customers see first
//! - [`contact_requests`]: messages from the contact form of the public website
//! - [`search`]: one search over all of these records
//! - [`change_log`]: what is recorded when something changes
//! - [`shared`]: validation, paging and the common error type

pub mod access;
pub mod alerts;
pub mod change_log;
pub mod charges;
pub mod contact_requests;
pub mod contacts;
pub mod dashboard;
pub mod demo;
pub mod email_reports;
pub mod expenses;
pub mod fields;
pub mod files;
pub mod invoices;
pub mod isp_payments;
pub mod isps;
pub mod links;
pub mod lists;
pub mod locations;
pub mod mail_logs;
pub mod monitoring;
pub mod noc_wall;
pub mod places;
pub mod projects;
pub mod reports;
pub mod roles;
pub mod saved_replies;
pub mod search;
pub mod sellers;
pub mod sessions;
pub mod shared;
pub mod site_imports;
pub mod tax;
pub mod teams;
pub mod ticket_emails;
pub mod ticket_rules;
pub mod ticket_targets;
pub mod tickets;
pub mod two_factor;
pub mod users;
pub mod work_calendars;
