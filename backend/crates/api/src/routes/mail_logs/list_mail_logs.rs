//! `GET /api/mail-logs`

use axum::{Json, extract::State};
use chrono::NaiveDate;
use domain::{
    mail_logs::{MailDirection, MailKind, MailLog, MailLogFilter, MailLogStatus},
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::mail_logs;
use utoipa::IntoParams;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Limits the list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListMailLogsQuery {
    /// Part of an address, a subject or a ticket code.
    search: Option<String>,
    /// Only sent or only received.
    direction: Option<MailDirection>,
    /// Only of this kind.
    kind: Option<MailKind>,
    /// Only in this state.
    status: Option<MailLogStatus>,
    /// Only from this day on.
    from: Option<NaiveDate>,
    /// Only until this day.
    to: Option<NaiveDate>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists the emails that were sent or read, newest first.
#[utoipa::path(
    get,
    path = "/mail-logs",
    tag = "mail_logs",
    params(ListMailLogsQuery),
    responses((status = 200, body = Page<MailLog>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_mail_logs(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListMailLogsQuery>,
) -> ApiResult<Json<Page<MailLog>>> {
    let page = PageRequest::new(query.page, query.page_size);
    let filter = MailLogFilter {
        search: query.search,
        direction: query.direction,
        kind: query.kind,
        status: query.status,
        from: query.from,
        to: query.to,
    };
    Ok(Json(
        mail_logs::list_mail_logs(&state.ctx, &actor, filter, page).await?,
    ))
}
