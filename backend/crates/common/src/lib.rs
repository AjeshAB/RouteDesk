//! Code that every backend program needs: settings and security helpers.
//!
//! Nothing here knows about RouteDesk's features. If a helper mentions users,
//! links or tickets, it belongs in `domain` or `services` instead.

pub mod config;
pub mod security;
