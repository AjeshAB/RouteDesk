//! What every service needs to do its work.

use std::sync::Arc;

use domain::sessions::SessionPolicy;
use integrations::mail::Mailer;
use sqlx::PgPool;

/// Shared resources and settings. Cheap to clone.
#[derive(Clone)]
pub struct AppContext {
    /// Database connections.
    pub pool: PgPool,
    /// Sends email.
    pub mailer: Arc<dyn Mailer>,
    /// Public address of the site, used to build links in emails.
    pub app_origin: String,
    /// How long logins last.
    pub session_policy: SessionPolicy,
}
