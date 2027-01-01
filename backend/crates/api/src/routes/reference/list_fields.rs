//! `GET /api/fields`

use axum::Json;
use domain::fields::{Field, RecordKind};
use serde::Serialize;
use services::reference;
use utoipa::ToSchema;

use crate::{
    error::{ApiResult, ErrorBody},
    extractors::CurrentUser,
};

/// The optional details of one kind of record.
#[derive(Serialize, ToSchema)]
pub struct RecordFieldsResponse {
    /// Kind of record.
    record: RecordKind,
    /// Its fields, by heading.
    groups: Vec<FieldGroupResponse>,
}

/// Fields under one heading.
#[derive(Serialize, ToSchema)]
pub struct FieldGroupResponse {
    /// Stable name of the group.
    key: &'static str,
    /// Heading.
    label: &'static str,
    /// Its fields, in order.
    fields: Vec<Field>,
}

/// Describes the optional details of every kind of record. Forms are built from it.
#[utoipa::path(
    get,
    path = "/fields",
    tag = "reference",
    responses((status = 200, body = Vec<RecordFieldsResponse>), (status = "4XX", body = ErrorBody)),
)]
pub async fn list_fields(
    CurrentUser { actor, .. }: CurrentUser,
) -> ApiResult<Json<Vec<RecordFieldsResponse>>> {
    let records = reference::list_fields(&actor)
        .into_iter()
        .map(|item| RecordFieldsResponse {
            record: item.record,
            groups: item
                .groups
                .into_iter()
                .map(|(key, label, fields)| FieldGroupResponse { key, label, fields })
                .collect(),
        })
        .collect();
    Ok(Json(records))
}
