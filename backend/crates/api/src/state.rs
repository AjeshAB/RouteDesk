//! What every handler can reach.

use common::config::AppConfig;
use services::AppContext;

/// Settings that only matter to the HTTP layer.
#[derive(Debug, Clone)]
pub struct HttpSettings {
    /// Origin that browser requests must come from.
    pub app_origin: String,
    /// Whether the session cookie is limited to HTTPS.
    pub cookie_secure: bool,
    /// Number of our reverse proxies that add to `X-Forwarded-For`.
    pub trusted_proxy_hops: usize,
}

impl From<&AppConfig> for HttpSettings {
    fn from(config: &AppConfig) -> Self {
        Self {
            app_origin: config.app_origin.clone(),
            cookie_secure: config.cookie_secure,
            trusted_proxy_hops: config.trusted_proxy_hops,
        }
    }
}

/// Shared state. Cheap to clone.
#[derive(Clone)]
pub struct AppState {
    /// What services need.
    pub ctx: AppContext,
    /// What the HTTP layer needs.
    pub http: HttpSettings,
}
