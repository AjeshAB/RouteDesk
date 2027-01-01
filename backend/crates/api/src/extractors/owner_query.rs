//! Naming a record in the address of a request.

use domain::shared::{RecordOwner, RecordOwnerKind};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

/// The record that contacts or files belong to.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct OwnerQuery {
    /// Kind of record.
    owner_kind: RecordOwnerKind,
    /// Its id.
    owner_id: Uuid,
}

impl From<OwnerQuery> for RecordOwner {
    fn from(query: OwnerQuery) -> Self {
        Self {
            kind: query.owner_kind,
            id: query.owner_id,
        }
    }
}
