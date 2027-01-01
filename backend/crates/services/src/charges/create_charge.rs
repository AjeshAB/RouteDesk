//! Adding a price.

use domain::{
    access::{Actor, catalogue::charges},
    change_log::{ChangeAction, Changes},
    charges::{Charge, ChargeInput, ChargeOwner},
};
use uuid::Uuid;

use super::shared::{check_input, edit_permission, history_of, label_of, load_charge, load_owner};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Adds a charge to a project, location or link.
pub async fn create_charge(
    ctx: &AppContext,
    actor: &Actor,
    owner: ChargeOwner,
    input: ChargeInput,
) -> ServiceResult<Charge> {
    actor.require_any(&[charges::EDIT, charges::EDIT_COSTS])?;
    actor.require(edit_permission(input.side))?;
    let mut tx = ctx.pool.begin().await?;
    load_owner(&mut tx, actor, owner).await?;
    let input = check_input(&mut tx, input).await?;
    let id = Uuid::now_v7();
    db::charges::insert(&mut tx, id, owner, &input).await?;
    let created = load_charge(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        history_of(owner, input.side),
        ChangeAction::Updated,
        Changes::between(None, Some(&created)).labelled(label_of(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
