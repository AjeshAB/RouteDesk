//! Naming the record whose rules or pauses are meant.

use domain::alerts::{AlertOwner, AlertOwnerKind};
use serde::Deserialize;
use utoipa::IntoParams;
use uuid::Uuid;

/// Names the record.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AlertOwnerQuery {
    /// Kind of record.
    owner_kind: AlertOwnerKind,
    /// Its id. Leave out for the company.
    owner_id: Option<Uuid>,
}

impl From<AlertOwnerQuery> for AlertOwner {
    fn from(query: AlertOwnerQuery) -> Self {
        match query.owner_kind {
            AlertOwnerKind::Company => Self::COMPANY,
            kind => Self {
                kind,
                id: query.owner_id,
            },
        }
    }
}
