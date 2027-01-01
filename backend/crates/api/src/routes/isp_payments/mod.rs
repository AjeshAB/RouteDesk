//! What ISPs have to be paid, what they were paid, and refunds.

mod create_isp_payment;
mod create_isp_refund;
mod delete_isp_refund;
mod get_isp_payment;
mod list_isp_dues;
mod list_isp_payments;
mod list_isp_refunds;
mod reject_isp_payment;
mod update_isp_payment;
mod update_isp_refund;
mod waive_isp_dues;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::state::AppState;

/// The endpoints of this feature.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_isp_dues::list_isp_dues))
        .routes(routes!(waive_isp_dues::waive_isp_dues))
        .routes(routes!(
            list_isp_payments::list_isp_payments,
            create_isp_payment::create_isp_payment
        ))
        .routes(routes!(
            get_isp_payment::get_isp_payment,
            update_isp_payment::update_isp_payment
        ))
        .routes(routes!(reject_isp_payment::reject_isp_payment))
        .routes(routes!(create_isp_refund::create_isp_refund))
        .routes(routes!(list_isp_refunds::list_isp_refunds))
        .routes(routes!(
            update_isp_refund::update_isp_refund,
            delete_isp_refund::delete_isp_refund
        ))
}
