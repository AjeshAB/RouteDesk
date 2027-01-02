//! Made-up records for trying RouteDesk: customers with sites and links, a
//! person for every role, and a day of monitoring.
//!
//! Everything here is invented. Email addresses use the reserved domain
//! `example.com` and pinged addresses come from the ranges kept for
//! documentation, so nothing reaches a real person or network.

mod catalogue;
mod health;
mod people;
mod this_computer;

pub use catalogue::{DEMO_PROJECTS, DemoLink, DemoProject, DemoSite, demo_address};
pub use health::{Health, demo_round_trips};
pub use people::{DEMO_ADMIN_EMAIL, DEMO_PASSWORD, customer_email, demo_name, staff_email};
pub use this_computer::{is_database_on_this_computer, is_on_this_computer};
