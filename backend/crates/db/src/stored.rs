//! Reading values that are stored as text but have a fixed set of meanings.

use std::str::FromStr;

/// Reads a stored name, such as a stage or a status. CHECK constraints keep
/// other values out.
pub(crate) fn parse_stored<T: FromStr<Err = String>>(value: &str) -> sqlx::Result<T> {
    value
        .parse()
        .map_err(|error: String| sqlx::Error::Decode(error.into()))
}
