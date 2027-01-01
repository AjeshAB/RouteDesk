//! The made-up Admin who adds the demo records.

use domain::{
    access::Actor,
    demo::{DEMO_ADMIN_EMAIL, demo_name},
    shared::DomainError,
};

use crate::{AppContext, ServiceResult, shared::load_actor, users::create_first_admin};

/// Finds the demo Admin, or adds them. Also says whether they are new.
pub(super) async fn demo_admin(
    ctx: &AppContext,
    password_hash: &str,
) -> ServiceResult<(Actor, bool)> {
    let mut conn = ctx.pool.acquire().await?;
    let existing = db::users::find_credentials_by_email(&mut conn, DEMO_ADMIN_EMAIL).await?;
    let (id, is_new) = match existing {
        Some(credentials) => (credentials.id, false),
        None => {
            let created = create_first_admin(ctx, DEMO_ADMIN_EMAIL, &demo_name(0)).await?;
            db::users::set_password(&mut conn, created.user.id, password_hash, false).await?;
            (created.user.id, true)
        }
    };
    let actor = load_actor(&mut conn, id)
        .await?
        .filter(|actor| actor.is_admin)
        .ok_or_else(|| {
            DomainError::Conflict(format!(
                "{DEMO_ADMIN_EMAIL} exists but is not an Admin. Give them the Admin role or remove them, then run this again."
            ))
        })?;
    Ok((actor, is_new))
}
