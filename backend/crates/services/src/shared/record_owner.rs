//! Who may see and change what belongs to a record, such as its contacts and files.

use domain::{
    access::{
        Actor, Permission,
        catalogue::{isp_payments, isps, links, locations, projects, tickets},
    },
    change_log::EntityType,
    expenses::ExpenseKind,
    shared::{RecordOwner, RecordOwnerKind},
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult, customer_tickets::load_customer_ticket, expenses::load_expense,
    isp_payments::load_payment, isps::load_isp, links::load_link, locations::load_location,
    projects::load_project, tickets::load_ticket,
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
        RecordOwnerKind::IspPayment | RecordOwnerKind::Expense => {
            return require_internal_owner(conn, actor, owner, access).await;
        }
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
        // These have left already.
        RecordOwnerKind::IspPayment | RecordOwnerKind::Expense => {}
    }
    Ok(())
}

/// The same for records that customers never see. Whoever may create one may also
/// add its first files, without the permission to change it.
async fn require_internal_owner(
    conn: &mut PgConnection,
    actor: &Actor,
    owner: RecordOwner,
    access: OwnerAccess,
) -> ServiceResult<()> {
    actor.require_staff()?;
    if owner.kind == RecordOwnerKind::IspPayment {
        actor.require(isp_payments::VIEW)?;
        match access {
            OwnerAccess::View => {}
            OwnerAccess::Add => actor.require_any(&[isp_payments::CREATE, isp_payments::EDIT])?,
            OwnerAccess::Edit => actor.require(isp_payments::EDIT)?,
        }
        load_payment(conn, owner.id).await?;
        return Ok(());
    }
    let expense = load_expense(conn, actor, owner.id, ExpenseKind::view).await?;
    let kind = expense.details.kind;
    match access {
        OwnerAccess::View => {}
        OwnerAccess::Add => actor.require_any(&[kind.create(), kind.edit()])?,
        OwnerAccess::Edit => actor.require(kind.edit())?,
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
        RecordOwnerKind::IspPayment => EntityType::IspPayment,
        RecordOwnerKind::Expense => EntityType::Expense,
    };
    (entity_type, owner.id)
}
