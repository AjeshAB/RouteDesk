//! Taking someone out of a team.

use domain::access::Actor;
use uuid::Uuid;

use super::{
    member_rules::load_for_member_change, record_team_changes::record_membership,
    set_team_member::require_has_role,
};
use crate::{AppContext, ServiceResult};

/// Takes a person out of a team. They lose the role that came with it. Roles
/// given to them directly stay.
pub async fn remove_team_member(
    ctx: &AppContext,
    actor: &Actor,
    team_id: Uuid,
    user_id: Uuid,
) -> ServiceResult<()> {
    let mut tx = ctx.pool.begin().await?;
    let (_, before) = load_for_member_change(&mut tx, actor, team_id, user_id).await?;
    db::teams::remove_member(&mut tx, team_id, user_id).await?;
    require_has_role(&mut tx, &before).await?;
    record_membership(&mut tx, actor, &before).await?;
    tx.commit().await?;
    Ok(())
}
