//! Who may see and change prices, and what has to be right about them.

use domain::{
    access::{Actor, Permission, catalogue::charges},
    change_log::EntityType,
    charges::{Charge, ChargeInput, ChargeOwner, ChargeOwnerKind, ChargeSide},
    lists::ListKey,
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult, links::load_link, locations::load_location, projects::load_project,
    shared::load_choice,
};

/// What it takes to change charges of a side.
pub(super) fn edit_permission(side: ChargeSide) -> Permission {
    match side {
        ChargeSide::Customer => charges::EDIT,
        ChargeSide::Isp => charges::EDIT_COSTS,
    }
}

/// Checks that the record that charges belong to exists.
pub(super) async fn load_owner(
    conn: &mut PgConnection,
    actor: &Actor,
    owner: ChargeOwner,
) -> ServiceResult<()> {
    match owner.kind {
        ChargeOwnerKind::Project => drop(load_project(conn, actor, owner.id).await?),
        ChargeOwnerKind::Location => drop(load_location(conn, actor, owner.id).await?),
        ChargeOwnerKind::Link => drop(load_link(conn, actor, owner.id).await?),
    }
    Ok(())
}

/// Loads a charge that the person may change.
pub(super) async fn load_editable_charge(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Charge> {
    actor.require_any(&[charges::EDIT, charges::EDIT_COSTS])?;
    let charge = load_charge(conn, id).await?;
    actor.require(edit_permission(charge.details.side))?;
    load_owner(conn, actor, charge.owner).await?;
    Ok(charge)
}

/// Loads a charge.
pub(super) async fn load_charge(conn: &mut PgConnection, id: Uuid) -> ServiceResult<Charge> {
    let found = db::charges::find(conn, id).await?;
    Ok(found.ok_or(DomainError::NotFound("The charge"))?)
}

/// Cleans and checks input, including its choices.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    input: ChargeInput,
) -> ServiceResult<ChargeInput> {
    let input = input.checked()?;
    load_choice(conn, "type_id", ListKey::ChargeType, Some(input.type_id)).await?;
    if let Some(id) = input.tax_category_id
        && db::tax_categories::find(conn, id).await?.is_none()
    {
        return Err(DomainError::field("tax_category_id", "Choose one of the options.").into());
    }
    Ok(input)
}

/// The history in which a change to a charge appears. Prices and costs are kept
/// apart, because some people may only see one of them.
pub(super) fn history_of(owner: ChargeOwner, side: ChargeSide) -> (EntityType, Uuid) {
    let entity_type = match side {
        ChargeSide::Customer => EntityType::Price,
        ChargeSide::Isp => EntityType::Cost,
    };
    (entity_type, owner.id)
}

/// Name of a charge in the history.
pub(super) fn label_of(charge: &Charge) -> &str {
    charge
        .details
        .description
        .as_deref()
        .unwrap_or(&charge.type_name)
}
