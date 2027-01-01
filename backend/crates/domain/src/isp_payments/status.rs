//! Where a payment or a refund stands.

use crate::shared::stored_enum;

stored_enum! {
    /// Whether a payment counts.
    pub enum IspPaymentStatus {
        /// The ISP was paid.
        Paid = "paid",
        /// There was nothing to pay, such as for a free month.
        Waived = "waived",
        /// It did not count after all, so what it was for is due again.
        Rejected = "rejected",
    }
}

stored_enum! {
    /// Where a refund stands.
    pub enum IspRefundStatus {
        /// The ISP was asked for the money.
        Requested = "requested",
        /// The money arrived.
        Received = "received",
        /// The ISP does not pay it back.
        Refused = "refused",
    }
}
