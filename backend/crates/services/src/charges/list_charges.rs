//! Listing prices.

use domain::{
    access::{Actor, catalogue::charges},
    charges::{Charge, ChargeOwner, ChargeSide, MonthlyTotal, monthly_totals},
};

use super::shared::load_owner;
use crate::{AppContext, ServiceResult};

/// The charges of a record, and what they come to per month.
#[derive(Debug)]
pub struct ChargeOverview {
    /// Charges, oldest first.
    pub charges: Vec<Charge>,
    /// Running charges per month, for each currency.
    pub monthly: Vec<MonthlyTotal>,
}

/// Lists the charges of a project, location or link. Leaves out what customers
/// pay or what ISPs cost if the person may not see it.
pub async fn list_charges(
    ctx: &AppContext,
    actor: &Actor,
    owner: ChargeOwner,
) -> ServiceResult<ChargeOverview> {
    actor.require_any(&[charges::VIEW, charges::VIEW_COSTS])?;
    let mut conn = ctx.pool.acquire().await?;
    load_owner(&mut conn, actor, owner).await?;
    let mut list = db::charges::list(&mut conn, owner).await?;
    list.retain(|charge| {
        actor.permissions.contains(match charge.details.side {
            ChargeSide::Customer => charges::VIEW,
            ChargeSide::Isp => charges::VIEW_COSTS,
        })
    });
    let monthly = monthly_totals(&list, chrono::Utc::now().date_naive());
    Ok(ChargeOverview {
        charges: list,
        monthly,
    })
}
