//! Devices on a link.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    fields::{Details, RecordFields},
    shared::{DomainError, Validator},
};

/// A router, modem, SIM card or other device.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Equipment {
    /// Equipment id.
    pub id: Uuid,
    /// The link it belongs to.
    pub link_id: Uuid,
    /// Kind of device.
    pub type_id: Uuid,
    /// Name of that kind.
    pub type_name: String,
    /// Optional details.
    pub details: Details,
}

/// What a person enters for a device.
#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct EquipmentInput {
    /// Kind of device, from the list of equipment types.
    pub type_id: Uuid,
    /// Optional details.
    #[serde(default)]
    pub details: Details,
}

impl EquipmentInput {
    /// Cleans and checks the input. `fields` are those of this kind of record.
    pub fn checked(self, fields: &RecordFields) -> Result<Self, DomainError> {
        let mut validator = Validator::default();
        let details = self.details.checked(fields, &mut validator)?;
        validator.finish()?;
        Ok(Self { details, ..self })
    }
}
