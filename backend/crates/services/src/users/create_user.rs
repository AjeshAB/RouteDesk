//! Adding a user.

use common::security::generate_temporary_password;
use domain::{
    access::{Actor, catalogue::users},
    change_log::{ChangeAction, ChangeEntry, Changes, EntityType},
    roles::Role,
    shared::DomainError,
    users::{User, UserInput},
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::access_rules::{load_picked_roles, require_can_manage, require_projects_fit};
use crate::{AppContext, ServiceError, ServiceResult, shared::passwords};

/// A new user and the password to pass on to them.
pub struct CreatedUser {
    /// The user.
    pub user: User,
    /// Shown once. It has to be replaced at the first login.
    pub temporary_password: String,
}

/// Adds a user with a temporary password.
pub async fn create_user(
    ctx: &AppContext,
    actor: &Actor,
    input: &UserInput,
) -> ServiceResult<CreatedUser> {
    actor.require(users::CREATE)?;
    let mut tx = ctx.pool.begin().await?;
    let roles = load_picked_roles(&mut tx, input).await?;
    require_can_manage(actor, &roles)?;
    require_projects_fit(actor, input, &roles)?;
    let created = store_user(&mut tx, Some(actor.user_id), input, &roles).await?;
    tx.commit().await?;
    Ok(created)
}

/// Stores a new user whose roles have been checked already.
pub(super) async fn store_user(
    conn: &mut PgConnection,
    actor_id: Option<Uuid>,
    input: &UserInput,
    roles: &[Role],
) -> ServiceResult<CreatedUser> {
    let temporary_password = generate_temporary_password().map_err(ServiceError::random)?;
    let hash = passwords::hash(temporary_password.clone()).await?;
    let id = Uuid::now_v7();

    db::users::insert(conn, id, input, &hash)
        .await
        .map_err(explain_failed_write)?;

    let user = db::users::find(conn, id)
        .await?
        .ok_or(DomainError::NotFound("The user"))?;
    let role_names: Vec<&str> = roles.iter().map(|role| role.name.as_str()).collect();
    db::change_log::insert(
        conn,
        ChangeEntry {
            actor_id,
            entity_type: EntityType::User,
            entity_id: id,
            action: ChangeAction::Created,
            changes: Changes::default()
                .initial("email", &input.email)
                .initial("full_name", &input.full_name)
                .initial("is_active", &input.is_active)
                .initial("roles", &role_names)
                .compare("projects", &Vec::new(), &project_names(&user)),
        },
    )
    .await?;
    Ok(CreatedUser {
        user,
        temporary_password,
    })
}

/// Names of the projects a user can see, for the change log.
pub(super) fn project_names(user: &User) -> Vec<&str> {
    user.projects
        .iter()
        .map(|project| project.name.as_str())
        .collect()
}

/// Explains why the database refused to store a user.
pub(super) fn explain_failed_write(error: sqlx::Error) -> ServiceError {
    match db::violated_constraint(&error) {
        Some("users_email_unique") => {
            DomainError::field("email", "Another user already has this email address.").into()
        }
        Some("user_projects_project_id_fkey") => {
            DomainError::field("project_ids", "A chosen project no longer exists.").into()
        }
        _ => error.into(),
    }
}
