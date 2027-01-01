//! Listing the changes of a record.

use domain::{
    access::{
        Actor,
        catalogue::{
            alerts, charges, customer_invoices, devices, isp_payments, isps, links, locations,
            noc_wall, projects, roles, settings, teams, tickets, users,
        },
    },
    change_log::{EntityType, HistoryEntry},
    expenses::ExpenseKind,
    shared::{Page, PageRequest},
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult, expenses::load_expense};

/// Lists who changed a record, newest first. For staff who can see the record.
pub async fn list_history(
    ctx: &AppContext,
    actor: &Actor,
    entity_type: EntityType,
    entity_id: Uuid,
    page: PageRequest,
) -> ServiceResult<Page<HistoryEntry>> {
    // Old values can hold internal notes, and names of staff are not for customers.
    actor.require_staff()?;
    actor.require(match entity_type {
        EntityType::User => users::VIEW,
        EntityType::Role | EntityType::RoleSet => roles::VIEW,
        EntityType::Team => teams::VIEW,
        EntityType::Session => devices::VIEW,
        EntityType::Project => projects::VIEW,
        EntityType::Location => locations::VIEW,
        EntityType::Isp => isps::VIEW,
        EntityType::Link => links::VIEW,
        EntityType::Ticket => tickets::VIEW,
        EntityType::TicketView => tickets::SHARE_VIEWS,
        EntityType::NocWallFilter => noc_wall::SHARE_FILTERS,
        EntityType::TicketSetting => tickets::CONFIGURE,
        EntityType::Price => charges::VIEW,
        EntityType::Cost => charges::VIEW_COSTS,
        EntityType::Invoice => customer_invoices::VIEW,
        EntityType::IspPayment => isp_payments::VIEW,
        EntityType::Expense => {
            // The expense itself says which permission is needed.
            let mut conn = ctx.pool.acquire().await?;
            let expense = load_expense(&mut conn, actor, entity_id, ExpenseKind::view).await?;
            expense.details.kind.view()
        }
        EntityType::AlertRule | EntityType::EmailReport | EntityType::AlertPause => alerts::VIEW,
        EntityType::ListOption
        | EntityType::Field
        | EntityType::Seller
        | EntityType::TaxCategory => settings::VIEW,
    })?;
    let mut conn = ctx.pool.acquire().await?;
    let (entries, total) = db::change_log::list(&mut conn, entity_type, entity_id, page).await?;
    Ok(Page::new(entries, total, page))
}
