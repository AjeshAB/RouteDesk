//! Changing one of our registrations.

use domain::{
    access::{Actor, catalogue::settings},
    change_log::{ChangeAction, Changes, EntityType},
    sellers::{Seller, SellerInput},
};
use uuid::Uuid;

use super::shared::{check_input, load_seller};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Stores a changed seller. Issued invoices keep what was printed on them.
pub async fn update_seller(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: SellerInput,
) -> ServiceResult<Seller> {
    actor.require(settings::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_seller(&mut tx, id).await?;
    let input = check_input(&mut tx, id, input).await?;
    db::sellers::update(&mut tx, id, &input).await?;
    let after = load_seller(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Seller, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
