//! Showing which invoices are coming.

use domain::{
    access::{Actor, catalogue::customer_invoices},
    invoices::{BillingPlan, plan_invoices},
    shared::{DomainError, add_days},
};
use uuid::Uuid;

use super::shared::load_billing_data;
use crate::{AppContext, ServiceResult, projects::load_project, shared::company_day};

/// Works out the invoices of a project for the next `days` days, and what stands
/// in the way of others. Stores nothing.
pub async fn preview_invoices(
    ctx: &AppContext,
    actor: &Actor,
    project_id: Uuid,
    days: i64,
) -> ServiceResult<BillingPlan> {
    actor.require(customer_invoices::VIEW)?;
    // What is missing, and prices that may still change, are for staff only.
    if actor.is_customer() {
        return Err(
            DomainError::Forbidden("You do not have permission to do this.".to_owned()).into(),
        );
    }
    let mut conn = ctx.pool.acquire().await?;
    load_project(&mut conn, actor, project_id).await?;
    let data = load_billing_data(&mut conn, project_id).await?;
    let today = company_day(&mut conn).await?.today;
    let until = add_days(today, days.clamp(0, 400));
    Ok(plan_invoices(&data, today, until))
}
