//! Which mail server sends emails, and which mailbox receives them.

use std::str::FromStr;

use super::env_reader::{ConfigError, optional, parsed_or, required};

/// How the connection to a mail server is protected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MailSecurity {
    /// Encrypted from the first byte. Usual for ports 465 and 993.
    Tls,
    /// Starts open and is encrypted before anything private is said. Usual for
    /// port 587.
    StartTls,
    /// Not encrypted. Only for a server on the same computer.
    None,
}

impl FromStr for MailSecurity {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim() {
            "tls" => Ok(Self::Tls),
            "starttls" => Ok(Self::StartTls),
            "none" => Ok(Self::None),
            _ => Err("write tls, starttls or none"),
        }
    }
}

/// The server that sends emails.
#[derive(Clone)]
pub struct SmtpSettings {
    /// Its name, such as `smtp.example.com`.
    pub host: String,
    /// Its port.
    pub port: u16,
    /// How the connection is protected.
    pub security: MailSecurity,
    /// User name and password. Empty for a server that asks for none.
    pub login: Option<(String, String)>,
    /// Who emails come from, such as `Support <support@example.com>`.
    pub from: String,
}

/// The mailbox whose emails become tickets.
#[derive(Clone)]
pub struct ImapSettings {
    /// Name of its server, such as `imap.example.com`.
    pub host: String,
    /// Port of its server.
    pub port: u16,
    /// Whether the connection is encrypted. `StartTls` is not offered.
    pub security: MailSecurity,
    /// User name.
    pub user: String,
    /// Password.
    pub password: String,
    /// The folder to read.
    pub folder: String,
}

impl SmtpSettings {
    /// Reads the settings. Without a host, no emails are sent.
    pub(super) fn from_env() -> Result<Option<Self>, ConfigError> {
        let Some(host) = optional("SMTP_HOST") else {
            return Ok(None);
        };
        let login = match optional("SMTP_USER") {
            Some(user) => Some((user, required("SMTP_PASSWORD")?)),
            None => None,
        };
        Ok(Some(Self {
            host,
            port: parsed_or("SMTP_PORT", 587)?,
            security: parsed_or("SMTP_SECURITY", MailSecurity::StartTls)?,
            login,
            from: optional("MAIL_FROM").ok_or(ConfigError::Missing("MAIL_FROM"))?,
        }))
    }
}

impl ImapSettings {
    /// Reads the settings. Without a host, no emails are received.
    pub(super) fn from_env() -> Result<Option<Self>, ConfigError> {
        let Some(host) = optional("IMAP_HOST") else {
            return Ok(None);
        };
        let security = parsed_or("IMAP_SECURITY", MailSecurity::Tls)?;
        if security == MailSecurity::StartTls {
            return Err(ConfigError::Invalid {
                name: "IMAP_SECURITY",
                reason: "write tls or none".to_owned(),
            });
        }
        Ok(Some(Self {
            host,
            port: parsed_or("IMAP_PORT", 993)?,
            security,
            user: required("IMAP_USER")?,
            password: required("IMAP_PASSWORD")?,
            folder: optional("IMAP_FOLDER").unwrap_or_else(|| "INBOX".to_owned()),
        }))
    }
}
