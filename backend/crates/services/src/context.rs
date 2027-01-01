//! What every service needs to do its work.

use std::sync::Arc;

use common::security::SecretBox;
use domain::sessions::SessionPolicy;
use integrations::{
    files::FileStore,
    mail::{Inbox, Mailer},
    ping::Pinger,
};
use sqlx::PgPool;

/// Shared resources and settings. Cheap to clone.
#[derive(Clone)]
pub struct AppContext {
    /// Database connections.
    pub pool: PgPool,
    /// Sends email.
    pub mailer: Arc<dyn Mailer>,
    /// The mailbox whose emails become tickets, if there is one.
    pub inbox: Option<Arc<dyn Inbox>>,
    /// Keeps the content of uploaded files.
    pub files: Arc<dyn FileStore>,
    /// Pings a link when somebody asks for it.
    pub pinger: Arc<dyn Pinger>,
    /// Public address of the site, used to build links in emails.
    pub app_origin: String,
    /// Encrypts passwords that have to be read again, such as those of Wi-Fi.
    pub secret_box: SecretBox,
    /// How long logins last.
    pub session_policy: SessionPolicy,
}
