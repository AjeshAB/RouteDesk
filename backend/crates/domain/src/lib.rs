//! RouteDesk's business rules.
//!
//! This crate knows nothing about HTTP or SQL. Rules here are plain functions
//! and types, so they can be read and tested on their own.
//!
//! - [`access`]: modules, permissions and what a signed-in person may do
//! - [`users`], [`roles`], [`sessions`]: the records and their rules
//! - [`change_log`]: what is recorded when something changes
//! - [`shared`]: validation, paging and the common error type

pub mod access;
pub mod change_log;
pub mod roles;
pub mod sessions;
pub mod shared;
pub mod users;
