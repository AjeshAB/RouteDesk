//! Tests of the API as callers see it, each against its own fresh database.
//!
//! One test program with a file per feature, which builds and runs faster than
//! one program per file.

// A failed unwrap is how a test's set-up reports a problem.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod auth;
mod devices;
mod modules;
mod password_reset;
mod role_sets;
mod roles;
mod support;
mod users;
