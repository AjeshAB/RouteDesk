//! Managing teams and the people in them.

mod create_team;
mod get_staff_absence;
mod get_team;
mod list_team_members;
mod list_teams;
mod remove_team_member;
mod set_staff_absence;
mod set_team_member;
mod update_team;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_teams::list_teams, create_team::create_team))
        .routes(routes!(get_team::get_team, update_team::update_team))
        .routes(routes!(
            get_staff_absence::get_staff_absence,
            set_staff_absence::set_staff_absence
        ))
        .routes(routes!(list_team_members::list_team_members))
        .routes(routes!(
            set_team_member::set_team_member,
            remove_team_member::remove_team_member
        ))
}
