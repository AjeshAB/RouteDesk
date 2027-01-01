//! `GET /api/charges`

use axum::{Json, extract::State};
use domain::charges::{Charge, ChargeOwner, ChargeOwnerKind, MonthlyTotal};
use serde::{Deserialize, Serialize};
use services::charges;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::{ApiQuery, CurrentUser},
    state::AppState,
};

/// Names the record.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ListChargesQuery {
    /// Kind of record.
    owner_kind: ChargeOwnerKind,
    /// Its id.
    owner_id: Uuid,
}

/// The charges of a record. Prices or costs are missing if the person may not see
/// them.
#[derive(Serialize, ToSchema)]
pub struct ChargesResponse {
    /// Charges, oldest first.
    items: Vec<Charge>,
    /// Running charges per month, for each currency.
    monthly: Vec<MonthlyTotal>,
}

/// Lists what a project, location or link costs the customer and us.
#[utoipa::path(
    get,
    path = "/charges",
    tag = "charges",
    params(ListChargesQuery),
    responses((status = 200, body = ChargesResponse), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_charges(
    State(state): State<AppState>,
    CurrentUser { actor, .. }: CurrentUser,
    ApiQuery(query): ApiQuery<ListChargesQuery>,
) -> ApiResult<Json<ChargesResponse>> {
    let owner = ChargeOwner {
        kind: query.owner_kind,
        id: query.owner_id,
    };
    let overview = charges::list_charges(&state.ctx, &actor, owner).await?;
    Ok(Json(ChargesResponse {
        items: overview.charges,
        monthly: overview.monthly,
    }))
}
