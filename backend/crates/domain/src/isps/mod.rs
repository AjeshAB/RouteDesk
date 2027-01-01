//! Internet providers. Their support details are entered once and shown on
//! every link they supply.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    fields::{Details, RecordFields},
    shared::{DomainError, Validator, tidy_required},
};

/// An internet provider.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Isp {
    /// ISP id.
    pub id: Uuid,
    /// Unique name.
    pub name: String,
    /// Whether it is offered for new links.
    pub is_active: bool,
    /// Optional details.
    pub details: Details,
    /// Number of links it supplies.
    pub link_count: i64,
}

/// What a person enters for an ISP. Only the name is required.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct IspInput {
    /// Unique name.
    pub name: String,
    /// Whether it is offered for new links.
    pub is_active: bool,
    /// Optional details.
    #[serde(default)]
    pub details: Details,
}

impl IspInput {
    /// Cleans and checks the input. `fields` are those of this kind of record.
    pub fn checked(self, fields: &RecordFields) -> Result<Self, DomainError> {
        let mut validator = Validator::default();
        let name = tidy_required(&self.name);
        validator.text("name", &name, 80);
        let details = self.details.checked(fields, &mut validator)?;
        validator.finish()?;
        Ok(Self {
            name,
            details,
            ..self
        })
    }
}
