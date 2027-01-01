//! Adding one of our registrations.

use domain::{
    access::{Actor, catalogue::settings},
    change_log::{ChangeAction, Changes, EntityType},
    sellers::{Seller, SellerInput},
};
use uuid::Uuid;

use super::shared::{check_input, load_seller};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Adds a seller. The first one becomes the default.
pub async fn create_seller(
    ctx: &AppContext,
    actor: &Actor,
    input: SellerInput,
) -> ServiceResult<Seller> {
    actor.require(settings::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let id = Uuid::now_v7();
    let input = check_input(&mut tx, id, input).await?;
    db::sellers::insert(&mut tx, id, &input).await?;
    let created = load_seller(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Seller, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
