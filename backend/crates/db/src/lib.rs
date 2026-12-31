//! PostgreSQL access.
//!
//! One file per record type holds all the SQL for that record. Functions take a
//! `&mut PgConnection`, so the caller decides what belongs in one transaction.
//! No business rules live here.

mod constraint;
mod pool;

pub mod change_log;
pub mod failed_logins;
pub mod password_resets;
pub mod role_sets;
pub mod roles;
pub mod sessions;
pub mod users;

pub use constraint::violated_constraint;
pub use pool::{MIGRATOR, connect};
