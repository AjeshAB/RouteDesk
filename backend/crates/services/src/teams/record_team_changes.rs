//! Writing changes of team membership to the change log.

use std::collections::BTreeMap;

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes, EntityType},
    shared::DomainError,
    users::User,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceResult, shared::record_change, users::team_names};

/// What a user is in each of their teams.
fn positions(user: Option<&User>) -> BTreeMap<Uuid, &'static str> {
    user.iter()
        .flat_map(|user| &user.teams)
        .map(|team| (team.id, team.position.as_str()))
        .collect()
}

/// Notes in the history of each team who joined, left or changed position.
///
/// `before` is empty for a new user. The user's own history is written by the
/// caller, together with the other fields.
pub(crate) async fn record_team_changes(
    conn: &mut PgConnection,
    actor: Option<&Actor>,
    before: Option<&User>,
    after: &User,
) -> ServiceResult<()> {
    let (from, to) = (positions(before), positions(Some(after)));
    let mut team_ids: Vec<Uuid> = from.keys().chain(to.keys()).copied().collect();
    team_ids.sort_unstable();
    team_ids.dedup();
    for team_id in team_ids {
        let changes = Changes::default()
            .compare("position_in_team", &from.get(&team_id), &to.get(&team_id))
            .labelled(&after.full_name);
        record_change(
            conn,
            actor,
            (EntityType::Team, team_id),
            ChangeAction::Updated,
            changes,
        )
        .await?;
    }
    Ok(())
}

/// Notes a change made on the team's side, in the histories of both the person
/// and the team.
pub(super) async fn record_membership(
    conn: &mut PgConnection,
    actor: &Actor,
    before: &User,
) -> ServiceResult<()> {
    let after = db::users::find(conn, before.id)
        .await?
        .ok_or(DomainError::NotFound("The user"))?;
    record_team_changes(conn, Some(actor), Some(before), &after).await?;
    record_change(
        conn,
        actor,
        (EntityType::User, before.id),
        ChangeAction::Updated,
        Changes::default().compare("teams", &team_names(before), &team_names(&after)),
    )
    .await
}
