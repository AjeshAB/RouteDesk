//! Changing the details of a link.

use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, Changes, EntityType},
    links::{Link, LinkInput},
};
use uuid::Uuid;

use super::shared::{
    check_input, explain_isp_gone, load_link, load_link_locked, require_role_free,
};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Stores changed details. Moving a link to another stage is a use case of its own.
pub async fn update_link(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    input: LinkInput,
) -> ServiceResult<Link> {
    actor.require(links::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let before = load_link_locked(&mut tx, actor, id).await?;
    let input = check_input(&mut tx, input).await?;
    if !before.stage.is_end() {
        require_role_free(&mut tx, before.location_id, input.role_id, Some(id)).await?;
    }
    db::links::update(&mut tx, id, &input)
        .await
        .map_err(explain_isp_gone)?;
    let after = load_link(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    tx.commit().await?;
    Ok(after)
}
