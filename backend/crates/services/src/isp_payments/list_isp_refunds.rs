//! Listing refunds from ISPs.

use domain::{
    access::{Actor, catalogue::isp_payments},
    isp_payments::{IspRefund, IspRefundFilter},
    shared::{Page, PageRequest},
};

use crate::{AppContext, ServiceResult};

/// Lists refunds, newest request first.
pub async fn list_isp_refunds(
    ctx: &AppContext,
    actor: &Actor,
    filter: &IspRefundFilter,
    page: PageRequest,
) -> ServiceResult<Page<IspRefund>> {
    actor.require_staff()?;
    actor.require(isp_payments::VIEW)?;
    let mut conn = ctx.pool.acquire().await?;
    let (refunds, total) = db::isp_refunds::list(&mut conn, filter, page).await?;
    Ok(Page::new(refunds, total, page))
}
