//! Moving a link to another stage.

use chrono::Utc;
use db::link_stages::NewStageEvent;
use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes, EntityType},
    fields::RecordKind,
    links::{Link, Stage, StageChange},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::shared::{load_link, load_link_locked, require_role_free};
use crate::{
    AppContext, ServiceResult,
    shared::{load_fields, record_change},
    tickets::follow_link,
};

/// Takes a link one step further, or back.
///
/// Each step has its own permission, which the table of steps in `domain` names.
pub async fn move_link(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
    change: StageChange,
) -> ServiceResult<Link> {
    actor.require(domain::access::catalogue::links::VIEW)?;
    let today = Utc::now().date_naive();
    let mut tx = ctx.pool.begin().await?;
    let before = load_link_locked(&mut tx, actor, id).await?;
    let (change, step) = change.checked(before.stage, today)?;
    actor.require(step.permission)?;
    require_details(&mut tx, &before, step.to).await?;
    if before.stage.is_end() {
        // Its role may have gone to another link in the meantime.
        require_role_free(&mut tx, before.location_id, before.role_id, Some(id)).await?;
    }

    let day = change.happened_on.unwrap_or(today);
    let live_on = match (before.stage, step.to) {
        // Unblocking is not a new start.
        (Stage::Blocked, Stage::Live) => before.live_on.or(Some(day)),
        (_, Stage::Live) => Some(day),
        _ => before.live_on,
    };
    let terminated_on = (step.to == Stage::Terminated).then_some(day);
    db::links::set_stage(&mut tx, id, step.to, live_on, terminated_on).await?;
    db::link_stages::insert(
        &mut tx,
        NewStageEvent {
            link_id: id,
            from: Some(before.stage),
            to: step.to,
            note: change.note.as_deref(),
            happened_on: day,
            actor_id: actor.user_id,
        },
    )
    .await?;
    let after = load_link(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, id),
        ChangeAction::Updated,
        Changes::between(Some(&before), Some(&after)),
    )
    .await?;
    follow_link(&mut tx, actor, id, before.stage, after.stage).await?;
    tx.commit().await?;
    Ok(after)
}

/// Refuses a step towards a working link while details that an administrator
/// requires by then are missing. Steps back and endings are always possible.
async fn require_details(conn: &mut PgConnection, link: &Link, to: Stage) -> ServiceResult<()> {
    let is_step_ahead = link.stage.step_to_live() < to.step_to_live();
    if !is_step_ahead || link.stage.step_to_live().is_none() {
        return Ok(());
    }
    let fields = load_fields(conn, RecordKind::Link).await?;
    let missing = fields.missing_at(to, &link.details);
    if missing.is_empty() {
        return Ok(());
    }
    Err(DomainError::Conflict(format!(
        "Edit the link and fill in these details first: {}.",
        missing.join(", ")
    ))
    .into())
}
