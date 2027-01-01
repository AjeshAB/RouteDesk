//! Adding a link.

use chrono::Utc;
use db::link_stages::NewStageEvent;
use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, Changes, EntityType},
    links::{Link, NewLink, Stage},
    shared::DomainError,
};
use uuid::Uuid;

use super::shared::{check_input, explain_isp_gone, load_link, require_role_free};
use crate::{AppContext, ServiceResult, locations::load_location, shared::record_change};

/// Adds a link to a location.
///
/// A new one starts with a request. One that works already starts live, so that
/// existing sites can be entered without walking through the installation.
pub async fn create_link(ctx: &AppContext, actor: &Actor, new: NewLink) -> ServiceResult<Link> {
    actor.require(links::CREATE)?;
    let today = Utc::now().date_naive();
    if new.live_on.is_some_and(|day| day > today) {
        return Err(DomainError::field("live_on", "This day is in the future.").into());
    }
    let (stage, live_on, note) = if new.is_installed {
        (Stage::Live, new.live_on, Some("Already installed"))
    } else {
        (Stage::Requested, None, None)
    };

    let mut tx = ctx.pool.begin().await?;
    load_location(&mut tx, actor, new.location_id).await?;
    db::locations::lock(&mut tx, new.location_id).await?;
    let input = check_input(&mut tx, new.link).await?;
    require_role_free(&mut tx, new.location_id, input.role_id, None).await?;

    let id = Uuid::now_v7();
    db::links::insert(&mut tx, id, new.location_id, stage, live_on, &input)
        .await
        .map_err(explain_isp_gone)?;
    db::link_stages::insert(
        &mut tx,
        NewStageEvent {
            link_id: id,
            from: None,
            to: stage,
            note,
            happened_on: live_on.unwrap_or(today),
            actor_id: actor.user_id,
        },
    )
    .await?;
    let created = load_link(&mut tx, actor, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Link, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    tx.commit().await?;
    Ok(created)
}
