//! Listing the changes of a record.

use domain::{
    access::{
        Actor,
        catalogue::{
            alerts, charges, customer_invoices, devices, isps, links, locations, projects, roles,
            settings, teams, users,
        },
    },
    change_log::{EntityType, HistoryEntry},
    shared::{DomainError, Page, PageRequest},
};
use uuid::Uuid;

use crate::{AppContext, ServiceResult};

/// Lists who changed a record, newest first. For staff who can see the record.
pub async fn list_history(
    ctx: &AppContext,
    actor: &Actor,
    entity_type: EntityType,
    entity_id: Uuid,
    page: PageRequest,
) -> ServiceResult<Page<HistoryEntry>> {
    // Old values can hold internal notes, and names of staff are not for customers.
    if actor.is_customer() {
        return Err(
            DomainError::Forbidden("You do not have permission to do this.".to_owned()).into(),
        );
    }
    actor.require(match entity_type {
        EntityType::User => users::VIEW,
        EntityType::Role | EntityType::RoleSet => roles::VIEW,
        EntityType::Team => teams::VIEW,
        EntityType::Session => devices::VIEW,
        EntityType::Project => projects::VIEW,
        EntityType::Location => locations::VIEW,
        EntityType::Isp => isps::VIEW,
        EntityType::Link => links::VIEW,
        EntityType::Price => charges::VIEW,
        EntityType::Cost => charges::VIEW_COSTS,
        EntityType::Invoice => customer_invoices::VIEW,
        EntityType::AlertRule | EntityType::AlertPause => alerts::VIEW,
        EntityType::ListOption
        | EntityType::Field
        | EntityType::Seller
        | EntityType::TaxCategory => settings::VIEW,
    })?;
    let mut conn = ctx.pool.acquire().await?;
    let (entries, total) = db::change_log::list(&mut conn, entity_type, entity_id, page).await?;
    Ok(Page::new(entries, total, page))
}
