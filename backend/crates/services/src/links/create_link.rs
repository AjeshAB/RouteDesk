//! Adding a link.

use chrono::Utc;
use db::link_stages::NewStageEvent;
use domain::{
    access::{Actor, catalogue::links},
    change_log::{ChangeAction, Changes, EntityType},
    links::{Link, NewLink, Stage, check_live_on},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::shared::{check_input, explain_isp_gone, load_link, require_role_free};
use crate::{
    AppContext, ServiceResult, locations::load_location, shared::record_change,
    tickets::raise_for_link,
};

/// Adds a link to a location.
///
/// A new one starts with a request. One that works already starts live, so that
/// existing sites can be entered without walking through the installation. A
/// ticket is only raised for the first kind.
pub async fn create_link(ctx: &AppContext, actor: &Actor, new: NewLink) -> ServiceResult<Link> {
    actor.require(links::CREATE)?;
    let mut tx = ctx.pool.begin().await?;
    let raise_ticket = new.raise_ticket && !new.is_installed;
    let created = add_link(&mut tx, actor, new).await?;
    if raise_ticket {
        raise_for_link(&mut tx, actor, &created).await?;
    }
    tx.commit().await?;
    Ok(created)
}

/// Adds a link as part of a larger change. The caller checks the permission and
/// owns the transaction.
pub(crate) async fn add_link(
    conn: &mut PgConnection,
    actor: &Actor,
    new: NewLink,
) -> ServiceResult<Link> {
    let today = Utc::now().date_naive();
    check_live_on(new.live_on, today)?;
    let (stage, live_on, note) = if new.is_installed {
        (Stage::Live, new.live_on, Some("Already installed"))
    } else {
        (Stage::Requested, None, None)
    };

    load_location(conn, actor, new.location_id).await?;
    db::locations::lock(conn, new.location_id).await?;
    let input = check_input(conn, new.link).await?;
    require_role_free(conn, new.location_id, input.role_id, None).await?;

    let id = Uuid::now_v7();
    db::links::insert(conn, id, new.location_id, stage, live_on, &input)
        .await
        .map_err(explain_isp_gone)?;
    db::link_stages::insert(
        conn,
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
    let created = load_link(conn, actor, id).await?;
    record_change(
        conn,
        actor,
        (EntityType::Link, id),
        ChangeAction::Created,
        Changes::between(None, Some(&created)),
    )
    .await?;
    Ok(created)
}
