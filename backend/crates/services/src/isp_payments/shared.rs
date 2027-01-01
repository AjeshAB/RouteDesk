//! Helpers for the services of ISP payments.

use std::collections::HashMap;

use domain::{
    isp_payments::{
        IspCost, IspPaymentDetails, IspPaymentStatus, IspRefundStatus, PaidPeriod, due_day,
    },
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{ServiceError, ServiceResult, shared::explain_constraint};

/// Loads a payment.
pub(crate) async fn load_payment(
    conn: &mut PgConnection,
    id: Uuid,
) -> ServiceResult<IspPaymentDetails> {
    let found = db::isp_payments::find(conn, id).await?;
    Ok(found.ok_or(DomainError::NotFound("The payment"))?)
}

/// Loads a payment that counts, and makes other changes to it wait.
pub(super) async fn load_paid_locked(
    conn: &mut PgConnection,
    id: Uuid,
) -> ServiceResult<IspPaymentDetails> {
    db::isp_payments::lock(conn, id).await?;
    let payment = load_payment(conn, id).await?;
    if payment.payment.status != IspPaymentStatus::Paid {
        return Err(DomainError::Conflict(
            "Only a payment that counts can be changed. Record it again instead.".to_owned(),
        )
        .into());
    }
    Ok(payment)
}

/// Loads the costs that periods belong to, by their ids.
pub(super) async fn load_costs(
    conn: &mut PgConnection,
    periods: impl Iterator<Item = PaidPeriod>,
) -> ServiceResult<HashMap<Uuid, IspCost>> {
    let ids: Vec<_> = periods.map(|period| period.charge_id).collect();
    let costs: HashMap<_, _> = db::isp_costs::list(conn, Some(&ids))
        .await?
        .into_iter()
        .map(|cost| (cost.charge.id, cost))
        .collect();
    if ids.iter().any(|id| !costs.contains_key(id)) {
        return Err(DomainError::NotFound("The cost").into());
    }
    Ok(costs)
}

/// The days that are really settled, and the day by which they had to be paid. What
/// is paid once has a single day, so that it cannot be paid again for another.
pub(super) fn settle(cost: &IspCost, period: PaidPeriod) -> (PaidPeriod, chrono::NaiveDate) {
    let period = cost.single_day().map_or(period, |day| PaidPeriod {
        period_start: day,
        period_end: day,
        ..period
    });
    let timing = cost.charge.details.cycle.timing;
    let due_on = due_day(timing, period.period_start, period.period_end);
    (period, due_on)
}

/// Explains a failed write when a period was settled already.
pub(super) fn explain_settled(error: sqlx::Error) -> ServiceError {
    explain_constraint(
        error,
        "isp_payment_lines_no_double_payment",
        DomainError::Conflict(
            "Some of these days are paid already. Reload the page to see what is still due."
                .to_owned(),
        ),
    )
}

/// What can still be refunded for a line, leaving out the refund `except`.
pub(super) fn open_for_refund(
    payment: &IspPaymentDetails,
    line_id: Uuid,
    except: Option<Uuid>,
) -> i64 {
    let paid = payment
        .lines
        .iter()
        .find(|line| line.id == line_id)
        .map_or(0, |line| line.details.net + line.details.tax);
    let asked: i64 = payment
        .refunds
        .iter()
        .filter(|refund| {
            refund.line_id == line_id
                && Some(refund.id) != except
                && refund.details.status != IspRefundStatus::Refused
        })
        .map(|refund| refund.details.amount)
        .sum();
    paid - asked
}
