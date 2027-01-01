//! What an invoice is waiting for.

use crate::shared::stored_enum;

stored_enum! {
    /// Where an invoice stands. The database works it out
    /// from the amounts and dates when it is read, so it is never stale.
    pub enum InvoiceStatus {
        /// Not sent yet. Can still be thrown away.
        Draft = "draft",
        /// Nothing was paid yet.
        Unpaid = "unpaid",
        /// Some of it was paid.
        PartPaid = "part_paid",
        /// Not fully paid, and the due date has passed.
        Overdue = "overdue",
        /// Nothing is left to pay.
        Paid = "paid",
        /// Taken back completely by credit notes.
        Credited = "credited",
    }
}
