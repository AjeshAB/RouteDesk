//! Who may see and change the contacts of a record.

use domain::{
    access::{
        Actor, Permission,
        catalogue::{isps, links, locations, projects},
    },
    change_log::EntityType,
    contacts::{Contact, ContactOwner, ContactOwnerKind},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult, isps::load_isp, links::load_link, locations::load_location,
    projects::load_project,
};

/// What someone wants to do with contacts.
#[derive(Clone, Copy)]
pub(super) enum Access {
    /// Read them.
    View,
    /// Add, change or remove one.
    Edit,
}

/// Checks that the person may see or change the record that contacts belong to,
/// and that the record exists. Contacts follow the permissions of their owner.
pub(super) async fn require_owner(
    conn: &mut PgConnection,
    actor: &Actor,
    owner: ContactOwner,
    access: Access,
) -> ServiceResult<()> {
    let (view, edit): (Permission, Permission) = match owner.kind {
        ContactOwnerKind::Project => (projects::VIEW, projects::EDIT),
        ContactOwnerKind::Location => (locations::VIEW, locations::EDIT),
        ContactOwnerKind::Isp => (isps::VIEW, isps::EDIT),
        ContactOwnerKind::Link => (links::VIEW, links::EDIT),
    };
    actor.require(match access {
        Access::View => view,
        Access::Edit => edit,
    })?;
    match owner.kind {
        ContactOwnerKind::Project => drop(load_project(conn, actor, owner.id).await?),
        ContactOwnerKind::Location => drop(load_location(conn, actor, owner.id).await?),
        ContactOwnerKind::Isp => drop(load_isp(conn, owner.id).await?),
        ContactOwnerKind::Link => drop(load_link(conn, actor, owner.id).await?),
    }
    Ok(())
}

/// Loads a contact that the person may change.
pub(super) async fn load_editable_contact(
    conn: &mut PgConnection,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<(Contact, ContactOwner)> {
    let (contact, owner) = db::contacts::find(conn, id)
        .await?
        .ok_or(DomainError::NotFound("The contact"))?;
    require_owner(conn, actor, owner, Access::Edit).await?;
    Ok((contact, owner))
}

/// The record in whose history a change to a contact appears.
pub(super) fn history_of(owner: ContactOwner) -> (EntityType, Uuid) {
    let entity_type = match owner.kind {
        ContactOwnerKind::Project => EntityType::Project,
        ContactOwnerKind::Location => EntityType::Location,
        ContactOwnerKind::Isp => EntityType::Isp,
        ContactOwnerKind::Link => EntityType::Link,
    };
    (entity_type, owner.id)
}
