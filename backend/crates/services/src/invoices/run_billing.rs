//! Making the invoices that are due.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes, EntityType},
    invoices::{NewInvoice, Party, PlannedInvoice, plan_invoices},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use super::shared::{issue_draft, load_billing_data};
use crate::{
    AppContext, ServiceError, ServiceResult,
    shared::{company_day, record_change},
};

/// What a billing run did.
#[derive(Debug, Default)]
pub struct BillingRun {
    /// Invoices that were made, as draft or issued.
    pub created: Vec<Uuid>,
    /// What could not be invoiced or issued, each with what to do about it.
    pub problems: Vec<String>,
}

/// Makes the invoices that are due for every project. Runs on a timer, so there is
/// nobody whose permission could be checked.
///
/// Each project has its own transaction, so a failure leaves the others alone.
/// It is logged and tried again on the next run.
pub async fn run_all_billing(ctx: &AppContext) -> ServiceResult<()> {
    let projects = {
        let mut conn = ctx.pool.acquire().await?;
        db::charges::list_billed_projects(&mut conn).await?
    };
    for project_id in projects {
        match run_project(ctx, project_id).await {
            Ok(run) if !run.created.is_empty() => {
                tracing::info!(%project_id, invoices = run.created.len(), "created invoices");
            }
            Ok(_) => {}
            Err(error) => tracing::error!(%project_id, %error, "could not create invoices"),
        }
    }
    Ok(())
}

async fn run_project(ctx: &AppContext, project_id: Uuid) -> ServiceResult<BillingRun> {
    let mut tx = ctx.pool.begin().await?;
    let run = bill_project(&mut tx, None, project_id).await?;
    tx.commit().await?;
    Ok(run)
}

/// Makes the invoices of one project that are due today. Safe to run as often as
/// you like, because what is invoiced is not due any more.
pub(super) async fn bill_project(
    conn: &mut PgConnection,
    actor: Option<&Actor>,
    project_id: Uuid,
) -> ServiceResult<BillingRun> {
    db::invoices::lock_project(conn, project_id).await?;
    let data = load_billing_data(conn, project_id).await?;
    let today = company_day(conn).await?.today;
    let plan = plan_invoices(&data, today, today);
    let mut run = BillingRun {
        created: Vec::new(),
        problems: plan.problems,
    };
    for planned in plan.invoices {
        let is_auto_issue = planned.is_auto_issue;
        let seller = data
            .sellers
            .iter()
            .find(|seller| seller.id == planned.seller_id);
        let profile = data
            .profiles
            .iter()
            .find(|profile| profile.id == planned.billing_profile_id);
        let country = |code: &str| data.countries.iter().find(|country| country.code == code);
        let (Some(seller), Some(profile)) = (seller, profile) else {
            continue;
        };
        let (Some(home), Some(abroad)) = (
            country(&seller.details.country_code),
            country(&profile.country_code),
        ) else {
            continue;
        };
        let parties = (
            Party::from_seller(seller, home),
            Party::from_buyer(profile, abroad),
        );
        let id = store_draft(conn, actor, project_id, planned, parties).await?;
        run.created.push(id);
        if is_auto_issue && let Some(problem) = try_to_issue(conn, actor, id).await? {
            run.problems.push(problem);
        }
    }
    Ok(run)
}

async fn store_draft(
    conn: &mut PgConnection,
    actor: Option<&Actor>,
    project_id: Uuid,
    planned: PlannedInvoice,
    (seller, buyer): (Party, Party),
) -> ServiceResult<Uuid> {
    let id = Uuid::now_v7();
    let draft = NewInvoice::draft(project_id, planned, seller, buyer);
    db::invoices::insert(conn, id, &draft).await?;
    let changes = Changes::default()
        .initial("buyer_name", &draft.buyer.name)
        .initial("net", &draft.net());
    record_change(
        conn,
        actor,
        (EntityType::Invoice, id),
        ChangeAction::Created,
        changes,
    )
    .await?;
    Ok(id)
}

/// Issues a new draft. If something is missing on it, it stays a draft and the
/// reason is returned.
async fn try_to_issue(
    conn: &mut PgConnection,
    actor: Option<&Actor>,
    id: Uuid,
) -> ServiceResult<Option<String>> {
    let draft = db::invoices::find(conn, id, None)
        .await?
        .ok_or(DomainError::NotFound("The invoice"))?;
    match issue_draft(conn, actor, &draft).await {
        Ok(()) => Ok(None),
        Err(ServiceError::Domain(problem)) => Ok(Some(problem.to_string())),
        Err(error) => Err(error),
    }
}
