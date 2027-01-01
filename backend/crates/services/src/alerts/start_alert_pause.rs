//! Starting a pause.

use chrono::Utc;
use domain::{
    access::{Actor, catalogue::alerts},
    alerts::{AlertOwner, AlertPauseInput},
    change_log::{ChangeAction, Changes, EntityType},
};
use uuid::Uuid;

use super::shared::load_target;
use crate::{AppContext, ServiceResult, shared::record_change};

/// Keeps alerts about a record quiet for a while, such as during planned work.
pub async fn start_alert_pause(
    ctx: &AppContext,
    actor: &Actor,
    owner: AlertOwner,
    input: AlertPauseInput,
) -> ServiceResult<()> {
    actor.require(alerts::EDIT)?;
    let input = input.checked(Utc::now())?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    load_target(&mut tx, actor, owner).await?;
    db::alert_pauses::insert(&mut tx, id, owner, &input, actor.user_id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::AlertPause, id),
        ChangeAction::Created,
        Changes::default()
            .initial("owner", &owner)
            .initial("until", &input.ends_at)
            .initial("reason", &input.reason),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
