//! Listing payments to ISPs.

use domain::{
    access::{Actor, catalogue::isp_payments},
    isp_payments::{IspPayment, IspPaymentFilter},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult};

/// Lists payments, newest first.
pub async fn list_isp_payments(
    ctx: &AppContext,
    actor: &Actor,
    filter: &IspPaymentFilter,
    page: PageRequest,
) -> ServiceResult<Page<IspPayment>> {
    actor.require_staff()?;
    actor.require(isp_payments::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let (payments, total) = db::isp_payments::list(&mut conn, filter, page).await?;
    Ok(Page::new(payments, total, page))
}
