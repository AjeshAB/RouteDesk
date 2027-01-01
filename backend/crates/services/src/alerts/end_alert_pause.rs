//! Ending a pause early.

use domain::{
    access::{Actor, catalogue::alerts},
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::load_target;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Ends a pause now. What is still true is sent on the next run.
pub async fn end_alert_pause(ctx: &AppContext, actor: &Actor, id: Uuid) -> ServiceResult<()> {
    actor.require(alerts::EDIT)?;
    let mut tx = ctx.pool.begin().await?;
    let pause = db::alert_pauses::list_running(&mut tx)
        .await?
        .into_iter()
        .find(|pause| pause.id == id)
        .ok_or(DomainError::NotFound("The pause"))?;
    load_target(&mut tx, actor, pause.owner).await?;
    db::alert_pauses::delete(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::AlertPause, id),
        ChangeAction::Deleted,
        Changes::default(),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
