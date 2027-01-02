//! Two-step sign-in: a code from an authenticator app after the password.
//!
//! The arithmetic of the codes lives in `common::security`. Here are the rules:
//! what a typed code is, how many wrong codes are allowed, and what people see.

mod models;
mod policy;
mod sign_in_code;

pub use models::{TwoFactorSetup, TwoFactorStatus};
pub use policy::{BACKUP_CODE_COUNT, CHALLENGE_MINUTES, CodeAttempts};
pub use sign_in_code::{SignInCode, format_backup_code};
