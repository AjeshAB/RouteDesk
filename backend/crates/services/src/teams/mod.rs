//! Managing teams and the people in them.

mod create_team;
mod get_team;
mod list_team_members;
mod list_teams;
mod member_rules;
mod record_team_changes;
mod remove_team_member;
mod set_team_member;
mod shared;
mod update_team;

pub use create_team::create_team;
pub use get_team::get_team;
pub use list_team_members::list_team_members;
pub use list_teams::list_teams;
pub(crate) use record_team_changes::record_team_changes;
pub use remove_team_member::remove_team_member;
pub use set_team_member::set_team_member;
pub use update_team::update_team;
