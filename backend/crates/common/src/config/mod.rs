//! Settings, read once from environment variables when a program starts.

mod app_config;
mod env_reader;
mod file_storage;

pub use app_config::AppConfig;
pub use env_reader::ConfigError;
pub use file_storage::{BucketSettings, FileStorage};
