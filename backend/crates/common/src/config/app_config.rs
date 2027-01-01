//! The settings of the API and its command line tools.

use std::net::{Ipv4Addr, SocketAddr};

use super::{
    FileStorage, ImapSettings, SmtpSettings,
    env_reader::{ConfigError, parsed_or, required},
};
use crate::security::SecretBox;

/// Every setting the API uses. `backend/.env.example` explains each one.
#[derive(Clone)]
pub struct AppConfig {
    /// PostgreSQL connection string.
    pub database_url: String,
    /// Address the API listens on.
    pub bind_address: SocketAddr,
    /// Origin that browser requests must come from, without a trailing slash.
    pub app_origin: String,
    /// Whether the session cookie is limited to HTTPS.
    pub cookie_secure: bool,
    /// Number of our reverse proxies that add to `X-Forwarded-For`. The frontend
    /// server does not count, because it only passes the header on.
    pub trusted_proxy_hops: usize,
    /// Encrypts stored Wi-Fi and router passwords.
    pub secret_box: SecretBox,
    /// Where uploaded files are kept.
    pub file_storage: FileStorage,
    /// The server that sends emails. Without one, they are written to the log.
    pub smtp: Option<SmtpSettings>,
    /// The mailbox whose emails become tickets, if there is one.
    pub imap: Option<ImapSettings>,
    /// Hours without use after which a session ends.
    pub session_idle_hours: u32,
    /// Days after which a session always ends.
    pub session_max_days: u32,
}

impl AppConfig {
    /// Reads the settings, loading a local `.env` file first if there is one.
    pub fn from_env() -> Result<Self, ConfigError> {
        // A missing .env file is normal in production, so the result is ignored.
        let _ = dotenvy::dotenv();

        Ok(Self {
            database_url: required("DATABASE_URL")?,
            bind_address: parsed_or(
                "API_BIND_ADDRESS",
                SocketAddr::from((Ipv4Addr::LOCALHOST, 8080)),
            )?,
            app_origin: required("APP_ORIGIN")?.trim_end_matches('/').to_owned(),
            // Defaults to the safe value, so forgetting it in production does no harm.
            cookie_secure: parsed_or("COOKIE_SECURE", true)?,
            trusted_proxy_hops: parsed_or("TRUSTED_PROXY_HOPS", 0)?,
            secret_box: SecretBox::from_hex(&required("SECRETS_KEY")?).map_err(|error| {
                ConfigError::Invalid {
                    name: "SECRETS_KEY",
                    reason: error.to_string(),
                }
            })?,
            file_storage: FileStorage::from_env()?,
            smtp: SmtpSettings::from_env()?,
            imap: ImapSettings::from_env()?,
            session_idle_hours: parsed_or("SESSION_IDLE_HOURS", 24)?,
            session_max_days: parsed_or("SESSION_MAX_DAYS", 30)?,
        })
    }
}
