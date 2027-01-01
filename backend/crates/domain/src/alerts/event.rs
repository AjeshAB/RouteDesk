//! What can happen.

use serde::Serialize;
use utoipa::ToSchema;

use super::AlertCondition;
use crate::shared::stored_enum;

stored_enum! {
    /// Something that people can be told about.
    pub enum AlertEvent {
        /// A link stopped working.
        LinkDown = "link_down",
        /// A link works again.
        LinkUp = "link_up",
        /// No link of a location works.
        SiteDown = "site_down",
        /// A location runs on a link that is not its primary one.
        OnBackup = "on_backup",
        /// A link works, but badly.
        LinkWeak = "link_weak",
        /// A link stops and starts again and again.
        LinkUnstable = "link_unstable",
        /// The ISP's promised date has passed and the link is not live.
        InstallationLate = "installation_late",
        /// A contract, lock-in or warranty is about to end.
        DateEnding = "date_ending",
        /// The ISP has to be paid, or should have been.
        IspPaymentDue = "isp_payment_due",
        /// A customer's invoice has to be paid, or should have been.
        InvoiceDue = "invoice_due",
    }
}

/// What the program knows about an event.
#[derive(Debug, Clone, Copy, Serialize, ToSchema)]
pub struct AlertEventInfo {
    /// The event.
    pub event: AlertEvent,
    /// Name shown to people.
    pub label: &'static str,
    /// When it happens.
    pub description: &'static str,
    /// The part of RouteDesk that will report it. Empty if it is reported today.
    pub waits_for: Option<&'static str>,
    /// Whether it goes on until somebody fixes it. Only then do reminders make
    /// sense.
    pub is_lasting: bool,
    /// What can be set about it.
    pub conditions: &'static [AlertCondition],
    /// Title of the message, unless the rule has its own.
    pub default_subject: &'static str,
    /// Text of the message, unless the rule has its own.
    pub default_message: &'static str,
}

/// Where a link event happened, for the end of a message.
macro_rules! place {
    () => {
        "\n\nProject: {project}\nLocation: {location}\nLink: {link}, {isp}"
    };
}

impl AlertEvent {
    /// Every event, in the order people see them.
    pub const ALL: [Self; 10] = [
        Self::LinkDown,
        Self::LinkUp,
        Self::SiteDown,
        Self::OnBackup,
        Self::LinkWeak,
        Self::LinkUnstable,
        Self::InstallationLate,
        Self::DateEnding,
        Self::IspPaymentDue,
        Self::InvoiceDue,
    ];

    /// Describes the event.
    pub fn info(self) -> AlertEventInfo {
        use AlertCondition as On;
        let (label, description, waits_for, is_lasting, conditions): (_, _, _, _, &[On]) =
            match self {
                Self::LinkDown => (
                    "Link down",
                    "A link stopped answering.",
                    None,
                    true,
                    &[On::Checks],
                ),
                Self::LinkUp => (
                    "Link back up",
                    "A link that was down works again.",
                    None,
                    false,
                    &[],
                ),
                Self::SiteDown => (
                    "Location down",
                    "None of a location's monitored links answers.",
                    None,
                    true,
                    &[On::Minutes],
                ),
                Self::OnBackup => (
                    "Location on backup",
                    "The primary link is down and another one has taken over.",
                    None,
                    true,
                    &[On::Minutes],
                ),
                Self::LinkWeak => (
                    "Weak link",
                    "A link is slow to answer or loses packets.",
                    None,
                    true,
                    &[On::LatencyMs, On::LossPercent, On::Checks],
                ),
                Self::LinkUnstable => (
                    "Link keeps dropping",
                    "A link went down several times in a short while.",
                    None,
                    true,
                    &[On::Drops, On::Minutes],
                ),
                Self::InstallationLate => (
                    "Installation late",
                    "The promised date has passed and the link is not live yet.",
                    None,
                    true,
                    &[On::DaysLate],
                ),
                Self::DateEnding => (
                    "Contract, lock-in or warranty ending",
                    "One of these dates of a project, link or device is near.",
                    None,
                    false,
                    &[On::DaysBefore],
                ),
                Self::IspPaymentDue => (
                    "ISP payment due",
                    "An ISP has to be paid soon, or should have been.",
                    None,
                    false,
                    &[On::DaysBefore, On::DaysAfter],
                ),
                Self::InvoiceDue => (
                    "Customer invoice due or overdue",
                    "An invoice is not fully paid, and its due date is near or has passed.",
                    None,
                    false,
                    &[On::DaysBefore, On::DaysAfter],
                ),
            };
        let (default_subject, default_message) = self.default_wording();
        AlertEventInfo {
            event: self,
            label,
            description,
            waits_for,
            is_lasting,
            conditions,
            default_subject,
            default_message,
        }
    }

    /// Title and text of the message.
    fn default_wording(self) -> (&'static str, &'static str) {
        match self {
            Self::LinkDown => (
                "Link down: {isp} at {location}",
                concat!("The link stopped answering on {date}.", place!()),
            ),
            Self::LinkUp => (
                "Link back up: {isp} at {location}",
                concat!("The link works again. It was down for {what}.", place!()),
            ),
            Self::SiteDown => (
                "Location down: {location}",
                "None of the monitored links has answered since {date}.\n\nProject: {project}\nLocation: {location}",
            ),
            Self::OnBackup => (
                "On backup: {location}",
                concat!(
                    "The primary link has been down since {date}. The location runs on:",
                    place!()
                ),
            ),
            Self::LinkWeak => (
                "Weak link: {isp} at {location}",
                concat!(
                    "The link has been slow or losing packets since {date}: {what}.",
                    place!()
                ),
            ),
            Self::LinkUnstable => (
                "Link keeps dropping: {isp} at {location}",
                concat!("The link went down {what}.", place!()),
            ),
            Self::InstallationLate => (
                "Installation is late: {isp} at {location}",
                concat!(
                    "The link was promised for {date}, {when}, and is not live yet.",
                    place!()
                ),
            ),
            Self::DateEnding => (
                "{what} ends on {date}: {project}",
                concat!("{what} ends on {date}, {when}.", place!()),
            ),
            Self::IspPaymentDue => (
                "Payment to {isp} is due on {date}",
                concat!("{amount} has to be paid by {date}, {when}.", place!()),
            ),
            Self::InvoiceDue => (
                "{what} is due on {date}: {project}",
                "{amount} of {what} is not paid yet. The due date is {date}, {when}.\n\nProject: {project}",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alerts::wording;

    #[test]
    fn default_wording_uses_known_placeholders() {
        for event in AlertEvent::ALL {
            let info = event.info();
            for text in [info.default_subject, info.default_message] {
                assert_eq!(wording::unknown_placeholder(text), None, "{event:?}");
            }
        }
    }
}
