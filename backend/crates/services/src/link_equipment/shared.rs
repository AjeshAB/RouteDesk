//! Helpers for the services of equipment.

use domain::{
    access::Actor,
    fields::RecordKind,
    links::{Equipment, EquipmentInput},
    lists::ListKey,
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult,
    links::load_link,
    shared::{load_choice, load_fields},
};

/// Loads a device, if the person can see its link.
pub(super) async fn load_equipment(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Equipment> {
    let equipment = db::equipment::find(conn, id)
        .await?
        .ok_or(DomainError::NotFound("The device"))?;
    load_link(conn, actor, equipment.link_id).await?;
    Ok(equipment)
}

/// Cleans and checks input, including its type.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    input: EquipmentInput,
) -> ServiceResult<EquipmentInput> {
    let fields = load_fields(conn, RecordKind::Equipment).await?;
    let input = input.checked(&fields)?;
    load_choice(conn, "type_id", ListKey::EquipmentType, Some(input.type_id)).await?;
    Ok(input)
}
