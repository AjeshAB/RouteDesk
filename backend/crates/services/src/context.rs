//! What every service needs to do its work.

use std::sync::Arc;

use common::security::SecretBox;
use domain::sessions::SessionPolicy;
use integrations::{files::FileStore, mail::Mailer};
use sqlx::PgPool;

/// Shared resources and settings. Cheap to clone.
#[derive(Clone)]
pub struct AppContext {
    /// Database connections.
    pub pool: PgPool,
    /// Sends email.
    pub mailer: Arc<dyn Mailer>,
    /// Keeps the content of uploaded files.
    pub files: Arc<dyn FileStore>,
    /// Public address of the site, used to build links in emails.
    pub app_origin: String,
    /// Encrypts passwords that have to be read again, such as those of Wi-Fi.
    pub secret_box: SecretBox,
    /// How long logins last.
    pub session_policy: SessionPolicy,
}
