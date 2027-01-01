//! Saving a new filter of the NOC wall.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes, EntityType},
    noc_wall::{WallFilter, WallFilterInput},
};
use uuid::Uuid;

use super::shared::{check_input, load_filter, logged, require_wall};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Saves a filter for the person, or for everyone who sees the wall.
pub async fn create_wall_filter(
    ctx: &AppContext,
    actor: &Actor,
    input: WallFilterInput,
) -> ServiceResult<WallFilter> {
    require_wall(actor)?;
    let input = check_input(actor, input)?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    db::noc_wall_filters::insert(&mut tx, id, actor.user_id, &input).await?;
    let created = load_filter(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::NocWallFilter, id),
        ChangeAction::Created,
        Changes::between(None, Some(&logged(&created))),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
