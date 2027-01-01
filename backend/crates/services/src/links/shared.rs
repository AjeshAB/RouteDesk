//! Helpers for the services of links.

use domain::{
    access::Actor,
    fields::RecordKind,
    links::{Link, LinkInput},
    lists::ListKey,
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceError, ServiceResult,
    shared::{explain_constraint, load_choice, load_fields},
};

/// Loads a link, if the person can see its project. Others are told that it does
/// not exist.
pub(crate) async fn load_link(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Link> {
    let found = db::links::find(conn, id, actor.limited_to()).await?;
    Ok(found.ok_or(DomainError::NotFound("The link"))?)
}

/// Loads a link and makes other changes to links of its location wait.
pub(super) async fn load_link_locked(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<Link> {
    let location_id = load_link(conn, actor, id).await?.location_id;
    db::locations::lock(conn, location_id).await?;
    // Loaded again, because it may have changed while this waited.
    load_link(conn, actor, id).await
}

/// Cleans and checks input, including its choices from lists.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    input: LinkInput,
) -> ServiceResult<LinkInput> {
    let fields = load_fields(conn, RecordKind::Link).await?;
    let input = input.checked(&fields)?;
    load_choice(
        conn,
        "connection_type_id",
        ListKey::ConnectionType,
        input.connection_type_id,
    )
    .await?;
    Ok(input)
}

/// Checks that a role exists and is free at the location.
///
/// Most roles can be held by one link at a time. With two primary links, nobody
/// could tell whether a site runs on its backup. Lock the location first.
pub(super) async fn require_role_free(
    conn: &mut PgConnection,
    location_id: Uuid,
    role_id: Option<Uuid>,
    except_link_id: Option<Uuid>,
) -> ServiceResult<()> {
    let Some(role) = load_choice(conn, "role_id", ListKey::LinkRole, role_id).await? else {
        return Ok(());
    };
    if role.is_single
        && db::links::is_role_taken(conn, location_id, role.id, except_link_id).await?
    {
        return Err(DomainError::field(
            "role_id",
            format!(
                "This location already has a link with the role {}. Change that one first.",
                role.label
            ),
        )
        .into());
    }
    Ok(())
}

/// Explains a failed write when the chosen ISP is gone.
pub(super) fn explain_isp_gone(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "links_isp_fkey",
        DomainError::field("isp_id", "Choose an ISP."),
    )
}
