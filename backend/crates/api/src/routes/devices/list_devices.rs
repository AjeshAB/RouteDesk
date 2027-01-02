//! `GET /api/devices`

use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use domain::{
    sessions::DeviceSession,
    shared::{Page, PageRequest},
};
use serde::{Deserialize, Serialize};
use services::devices;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Used within this many minutes counts as online.
const ONLINE_MINUTES: i64 = 5;

/// Limits the list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListDevicesQuery {
    /// Part of a name, email or IP address.
    search: Option<String>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// One logged-in device.
#[derive(Serialize, ToSchema)]
pub struct DeviceResponse {
    /// Id to log the device out with.
    id: Uuid,
    /// Name of the user.
    user_name: String,
    /// Email of the user.
    user_email: String,
    /// Role names of the user.
    role_names: Vec<String>,
    /// IP address at login.
    ip: String,
    /// Browser at login, as it described itself.
    user_agent: String,
    /// Whether a code from an app or a backup code was given at login.
    used_two_factor: bool,
    /// When the user logged in on this device.
    logged_in_at: DateTime<Utc>,
    /// When the device was last used.
    last_active_at: DateTime<Utc>,
    /// Whether it was used in the last few minutes.
    is_online: bool,
    /// Whether this is the device the request came from.
    is_current: bool,
}

impl DeviceResponse {
    /// Shapes a session for the caller, whose own session is `current_id`.
    fn new(session: DeviceSession, current_id: Uuid) -> Self {
        Self {
            is_online: Utc::now() - session.last_seen_at
                < chrono::Duration::minutes(ONLINE_MINUTES),
            is_current: session.id == current_id,
            id: session.id,
            user_name: session.user_name,
            user_email: session.user_email,
            role_names: session.role_names,
            ip: session.ip,
            user_agent: session.user_agent,
            used_two_factor: session.used_two_factor,
            logged_in_at: session.created_at,
            last_active_at: session.last_seen_at,
        }
    }
}

/// Lists the devices that are logged in, most recently used first.
#[utoipa::path(
    get,
    path = "/devices",
    tag = "devices",
    params(ListDevicesQuery),
    responses(
        (status = 200, body = Page<DeviceResponse>),
        (status = "4XX", body = ErrorBody)
    ),
)]
pub async fn list_devices(
    State(state): State<AppState>,
    CurrentUser { actor, session_id }: CurrentUser,
    ApiQuery(query): ApiQuery<ListDevicesQuery>,
) -> ApiResult<Json<Page<DeviceResponse>>> {
    let search = query.search.filter(|text| !text.trim().is_empty());
    let request = PageRequest::new(query.page, query.page_size);
    let page = devices::list_devices(&state.ctx, &actor, search.as_deref(), request).await?;
    Ok(Json(Page {
        items: page
            .items
            .into_iter()
            .map(|session| DeviceResponse::new(session, session_id))
            .collect(),
        total: page.total,
        page: page.page,
        page_size: page.page_size,
    }))
}
