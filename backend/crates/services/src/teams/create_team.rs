//! Adding a team.

use domain::{
    access::{Actor, catalogue::teams},
    change_log::{ChangeAction, Changes, EntityType},
    teams::{Team, TeamInput},
};
use uuid::Uuid;

use super::shared::{explain_name_taken, load_team, require_roles_fit};
use crate::{AppContext, ServiceResult, shared::record_change};

/// Adds a team without people.
pub async fn create_team(ctx: &AppContext, actor: &Actor, input: TeamInput) -> ServiceResult<Team> {
    actor.require(teams::CREATE)?;
    let input = input.checked()?;
    let id = Uuid::now_v7();
    let mut tx = ctx.pool.begin().await?;
    require_roles_fit(&mut tx, actor, &input).await?;
    db::teams::insert(&mut tx, id, &input)
        .await
        .map_err(explain_name_taken)?;
    let team = load_team(&mut tx, id).await?;
    record_change(
        &mut tx,
        actor,
        (EntityType::Team, id),
        ChangeAction::Created,
        Changes::between(None, Some(&team)),
    )
    .await?;
    tx.commit().await?;
    Ok(team)
}
