//! Use cases: what RouteDesk can do, one file per use case.
//!
//! A service checks permission first, applies the rules from `domain`, and runs
//! its reads and writes in one transaction. It contains no SQL and knows
//! nothing about HTTP, so the API and command line tools share it.

mod context;
mod error;
mod shared;

pub mod auth;
pub mod devices;
pub mod role_sets;
pub mod roles;
pub mod users;

pub use context::AppContext;
pub use error::{ServiceError, ServiceResult};
