//! Changing a saved filter of the NOC wall.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes, EntityType},
    noc_wall::{WallFilter, WallFilterInput},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{check_input, load_filter, logged, require_wall};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Changes a filter. Only its maker can take a shared filter back, because it
/// would be gone for the person who does it otherwise.
pub async fn update_wall_filter(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: WallFilterInput,
) -> ServiceResult<WallFilter> {
    require_wall(actor)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_filter(&mut tx, actor, id).await?;
    before.require_changeable(actor)?;
    let input = check_input(actor, input)?;
    if before.is_shared && !input.is_shared && before.owner_id != Some(actor.user_id) {
        return Err(DomainError::Conflict(
            "Only the person who made this filter can stop sharing it. You can save a copy for \
             yourself."
                .to_owned(),
        )
        .into());
    }
    db::noc_wall_filters::update(&mut tx, id, &input).await?;
    let after = load_filter(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::NocWallFilter, id),
        ChangeAction::Updated,
        Changes::between(Some(&logged(&before)), Some(&logged(&after))),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
