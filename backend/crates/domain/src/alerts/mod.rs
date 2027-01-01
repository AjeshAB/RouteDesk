//! Alerts: what is worth telling people about, whom to tell, and when.
//!
//! A rule belongs to the company, a project, a location or a link. For each
//! [`AlertEvent`] the closest rule counts, as a whole. A timer turns
//! [`AlertFact`]s, such as the due date of an invoice, and [`LiveLink`]s that do
//! not work into alerts, and [`next_step`] decides when people hear about them.

mod alert;
mod conditions;
mod event;
mod fact;
mod isp_payment_facts;
mod live_alerts;
mod live_link;
mod next_step;
mod owner;
mod pause;
mod recipients;
mod rule;
mod ticket_alerts;
mod window;

pub use alert::{Alert, OpenAlert};
pub use conditions::{AlertCondition, AlertConditions};
pub use event::{AlertEvent, AlertEventInfo};
pub use fact::{AlertFact, AlertWords, NewAlert};
pub use isp_payment_facts::isp_payment_facts;
pub use live_alerts::live_alerts;
pub use live_link::LiveLink;
pub use next_step::{NextStep, next_step};
pub use owner::{AlertOwner, AlertOwnerKind, AlertTarget};
pub use pause::{AlertPause, AlertPauseInput};
pub use recipients::{AlertRecipients, RecipientOption, RecipientOptions};
pub use rule::{AlertEscalation, AlertRule, AlertRuleInput, EffectiveAlertRule, closest_rule};
pub use ticket_alerts::{TicketAlert, TicketFact, ticket_fact_alerts};
pub use window::{AlertWindow, OutsideWindow};
