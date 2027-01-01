//! Opening a payment to an ISP.

use domain::{
    access::{Actor, catalogue::isp_payments},
    isp_payments::IspPaymentDetails,
};
use uuid::Uuid;

use super::shared::load_payment;
use crate::{AppContext, ServiceResult};

/// Loads a payment with what it was for and its refunds.
pub async fn get_isp_payment(
    ctx: &AppContext,
    actor: &Actor,
    id: Uuid,
) -> ServiceResult<IspPaymentDetails> {
    actor.require_staff()?;
    actor.require(isp_payments::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    load_payment(&mut conn, id).await
}
