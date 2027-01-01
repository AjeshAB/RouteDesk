//! Narrowing down the lists.

use chrono::NaiveDate;
use uuid::Uuid;

use super::{IspDue, IspPaymentStatus, IspRefundStatus};

/// Limits a list of what is due.
#[derive(Debug, Clone, Default)]
pub struct IspDueFilter {
    /// Words that all have to be in the name of the ISP, project, location, link or
    /// charge.
    pub search: Option<String>,
    /// Only this ISP.
    pub isp_id: Option<Uuid>,
    /// Only this project.
    pub project_id: Option<Uuid>,
    /// Only this link.
    pub link_id: Option<Uuid>,
    /// Only this type of charge, such as static IP addresses.
    pub type_id: Option<Uuid>,
}

impl IspDueFilter {
    /// Whether something due is in the list.
    pub fn matches(&self, due: &IspDue) -> bool {
        let is_same = |wanted: Option<Uuid>, id: Option<Uuid>| wanted.is_none() || wanted == id;
        is_same(self.isp_id, due.isp_id)
            && is_same(self.project_id, Some(due.project_id))
            && is_same(self.link_id, due.link_id)
            && is_same(self.type_id, Some(due.type_id))
            && self.search.as_ref().is_none_or(|search| {
                let texts = [
                    due.isp_name.as_deref(),
                    Some(due.project_name.as_str()),
                    due.location_name.as_deref(),
                    due.link_code.as_deref(),
                    Some(due.description.as_str()),
                ];
                let known = texts.into_iter().flatten().collect::<Vec<_>>();
                let known = known.join("\n").to_lowercase();
                search
                    .to_lowercase()
                    .split_whitespace()
                    .all(|word| known.contains(word))
            })
    }
}

/// Limits a list of payments.
#[derive(Debug, Clone, Default)]
pub struct IspPaymentFilter {
    /// Part of a reference, bill number, ISP, project, location or link code.
    pub search: Option<String>,
    /// Only with this status.
    pub status: Option<IspPaymentStatus>,
    /// Only to this ISP.
    pub isp_id: Option<Uuid>,
    /// Only for this project.
    pub project_id: Option<Uuid>,
    /// Only for this link.
    pub link_id: Option<Uuid>,
    /// Only for this type of charge.
    pub type_id: Option<Uuid>,
    /// Only from this day on.
    pub from: Option<NaiveDate>,
    /// Only until this day.
    pub to: Option<NaiveDate>,
    /// Only those to which nobody has added the ISP's invoice.
    pub is_bill_missing: bool,
}

/// Limits a list of refunds.
#[derive(Debug, Clone, Default)]
pub struct IspRefundFilter {
    /// Part of a reason, reference, ISP, project, location or link code.
    pub search: Option<String>,
    /// Only with this status.
    pub status: Option<IspRefundStatus>,
    /// Only from this ISP.
    pub isp_id: Option<Uuid>,
    /// Only for this payment.
    pub payment_id: Option<Uuid>,
}
