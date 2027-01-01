//! Who may see and change what belongs to a record, such as its contacts and files.

use domain::{
    access::{
        Actor, Permission,
        catalogue::{isps, links, locations, projects, tickets},
    },
    change_log::EntityType,
    shared::{RecordOwner, RecordOwnerKind},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult, customer_tickets::load_customer_ticket, isps::load_isp, links::load_link,
    locations::load_location, projects::load_project, tickets::load_ticket,
};

/// What someone wants to do with them.
#[derive(Clone, Copy)]
pub(crate) enum OwnerAccess {
    /// Read them.
    View,
    /// Add, change or remove one.
    Edit,
    /// Add something new. Customers may do this with their tickets.
    Add,
}

/// Checks that the person may see or change the record that they belong to, and
/// that the record exists. They follow the permissions of their owner.
pub(crate) async fn require_owner(
    conn: &mut PgConnection,
    actor: &Actor,
    owner: RecordOwner,
    access: OwnerAccess,
) -> ServiceResult<()> {
    let (view, edit): (Permission, Permission) = match owner.kind {
        RecordOwnerKind::Project => (projects::VIEW, projects::EDIT),
        RecordOwnerKind::Location => (locations::VIEW, locations::EDIT),
        RecordOwnerKind::Isp => (isps::VIEW, isps::EDIT),
        RecordOwnerKind::Link => (links::VIEW, links::EDIT),
        RecordOwnerKind::Ticket => (tickets::VIEW, tickets::EDIT),
    };
    actor.require(match access {
        OwnerAccess::View => view,
        // Their own way to add to a ticket is to answer in it.
        OwnerAccess::Add if actor.is_customer() && owner.kind == RecordOwnerKind::Ticket => {
            tickets::CREATE
        }
        OwnerAccess::Add | OwnerAccess::Edit => edit,
    })?;
    match owner.kind {
        RecordOwnerKind::Project => drop(load_project(conn, actor, owner.id).await?),
        RecordOwnerKind::Location => drop(load_location(conn, actor, owner.id).await?),
        RecordOwnerKind::Isp => drop(load_isp(conn, owner.id).await?),
        RecordOwnerKind::Link => drop(load_link(conn, actor, owner.id).await?),
        RecordOwnerKind::Ticket if actor.is_customer() => {
            drop(load_customer_ticket(conn, actor, owner.id).await?);
        }
        RecordOwnerKind::Ticket => drop(load_ticket(conn, actor, owner.id).await?),
    }
    Ok(())
}

/// The record in whose history a change appears.
pub(crate) fn history_of(owner: RecordOwner) -> (EntityType, Uuid) {
    let entity_type = match owner.kind {
        RecordOwnerKind::Project => EntityType::Project,
        RecordOwnerKind::Location => EntityType::Location,
        RecordOwnerKind::Isp => EntityType::Isp,
        RecordOwnerKind::Link => EntityType::Link,
        RecordOwnerKind::Ticket => EntityType::Ticket,
    };
    (entity_type, owner.id)
}
