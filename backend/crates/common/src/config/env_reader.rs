//! Reading and parsing single environment variables.

use std::{env, fmt::Display, str::FromStr};

/// A setting is missing or cannot be understood.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// A setting without a default was not provided.
    #[error("setting {0} is missing; see backend/.env.example")]
    Missing(&'static str),
    /// A setting was provided but has the wrong format.
    #[error("setting {name} is invalid: {reason}")]
    Invalid {
        /// Name of the environment variable.
        name: &'static str,
        /// Why it was refused. Never contains the value, which may be secret.
        reason: String,
    },
}

/// Reads a setting that has no safe default.
pub(super) fn required(name: &'static str) -> Result<String, ConfigError> {
    env::var(name).map_err(|_| ConfigError::Missing(name))
}

/// Reads a setting that can be left out. An empty one counts as left out.
pub(super) fn optional(name: &'static str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.trim().is_empty())
}

/// Reads and parses a setting, falling back to `default` when it is not set.
pub(super) fn parsed_or<T>(name: &'static str, default: T) -> Result<T, ConfigError>
where
    T: FromStr,
    T::Err: Display,
{
    match env::var(name) {
        Ok(value) => value.parse().map_err(|error: T::Err| ConfigError::Invalid {
            name,
            reason: error.to_string(),
        }),
        Err(_) => Ok(default),
    }
}
