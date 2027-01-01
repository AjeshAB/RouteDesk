//! Settings, read once from environment variables when a program starts.

mod app_config;
mod env_reader;
mod file_storage;
mod mail_settings;
mod worker_config;

pub use app_config::AppConfig;
pub use env_reader::ConfigError;
pub use file_storage::{BucketSettings, FileStorage};
pub use mail_settings::{ImapSettings, MailSecurity, SmtpSettings};
pub use worker_config::WorkerConfig;
