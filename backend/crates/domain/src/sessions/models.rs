//! Session records.

use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Where a request came from.
#[derive(Debug, Clone)]
pub struct ClientInfo {
    /// IP address.
    pub ip: String,
    /// Browser's description of itself. Can be anything, so never trust it.
    pub user_agent: String,
}

/// One logged-in device.
#[derive(Debug, Clone)]
pub struct DeviceSession {
    /// Session id. Safe to show, unlike the session's secret token.
    pub id: Uuid,
    /// Who is logged in.
    pub user_id: Uuid,
    /// Their name.
    pub user_name: String,
    /// Their email.
    pub user_email: String,
    /// Their role names.
    pub role_names: Vec<String>,
    /// IP address at login.
    pub ip: String,
    /// Browser at login.
    pub user_agent: String,
    /// Whether they gave a code from their app or a backup code at login.
    pub used_two_factor: bool,
    /// When they logged in.
    pub created_at: DateTime<Utc>,
    /// Last request, to within a minute.
    pub last_seen_at: DateTime<Utc>,
}
