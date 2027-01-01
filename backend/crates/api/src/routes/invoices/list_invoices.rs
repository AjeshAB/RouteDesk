//! `GET /api/invoices`

use axum::{Json, extract::State};
use domain::{
    invoices::{Invoice, InvoiceFilter, InvoiceKind, InvoiceStatus},
    shared::{Page, PageRequest},
};
use serde::Deserialize;
use services::invoices;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Limits the list.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListInvoicesQuery {
    /// Part of a number, customer or project name.
    search: Option<String>,
    /// Only invoices of this project.
    project_id: Option<Uuid>,
    /// Only invoices with this status.
    status: Option<InvoiceStatus>,
    /// Only invoices or only credit notes.
    kind: Option<InvoiceKind>,
    /// Page number, starting at 1.
    page: Option<u32>,
    /// Rows per page, up to 100.
    page_size: Option<u32>,
}

/// Lists invoices and credit notes, drafts and newest first.
#[utoipa::path(
    get,
    path = "/invoices",
    tag = "invoices",
    params(ListInvoicesQuery),
    responses((status = 200, body = Page<Invoice>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_invoices(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListInvoicesQuery>,
) -> ApiResult<Json<Page<Invoice>>> {
    let filter = InvoiceFilter {
        search: query.search.filter(|text| !text.trim().is_empty()),
        project_id: query.project_id,
        status: query.status,
        kind: query.kind,
        // The service fills this in for customers.
        visible_to: None,
    };
    let page = PageRequest::new(query.page, query.page_size);
    Ok(Json(
        invoices::list_invoices(&state.ctx, &actor, filter, page).await?,
    ))
}
