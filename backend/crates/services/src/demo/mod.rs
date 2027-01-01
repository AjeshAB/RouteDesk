//! Filling a new installation with made-up records, for trying RouteDesk.
//!
//! The records go through the same services as the API, so they pass the same
//! checks and appear in the change log. Never run this on a live site: every
//! demo login shares a password that is written in the README.

mod add_demo_checks;
mod add_demo_people;
mod add_demo_sites;
mod demo_admin;
mod seed_demo;

pub use add_demo_people::DemoPerson;
pub use seed_demo::{DemoSummary, seed_demo};
