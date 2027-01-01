//! How often the contact form may be used.
//!
//! The form needs no login, so without a limit one person could fill the
//! helpdesk with tickets.

/// Messages that one address may send in an hour.
pub const MAX_PER_ADDRESS_PER_HOUR: i64 = 3;

/// Messages that everyone together may send in an hour. Enough for a busy day,
/// and low enough that a flood of made-up addresses stops soon.
pub const MAX_PER_HOUR: i64 = 30;
