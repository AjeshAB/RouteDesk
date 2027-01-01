//! Making invoices without waiting for the timer.

use domain::access::{Actor, catalogue::customer_invoices};
use uuid::Uuid;

use super::run_billing::{BillingRun, bill_project};
use crate::{AppContext, ServiceResult, projects::load_project};

/// Makes the invoices of a project that are due today. Says what is in the way of
/// others.
pub async fn create_due_invoices(
    ctx: &AppContext,
    actor: &Actor,
    project_id: Uuid,
) -> ServiceResult<BillingRun> {
    actor.require(customer_invoices::CREATE)?;
    let mut tx = ctx.pool.begin().await?;
    load_project(&mut tx, actor, project_id).await?;
    let run = bill_project(&mut tx, Some(actor), project_id).await?;
    tx.commit().await?;
    Ok(run)
}
