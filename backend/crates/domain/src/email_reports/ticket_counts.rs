//! Counts of tickets, by team and by person.

use std::iter::Sum;

use uuid::Uuid;

/// How many tickets came, went and are left.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TicketCounts {
    /// Raised in the period.
    pub raised: i64,
    /// Done in the period.
    pub closed: i64,
    /// Of those, how many had a time target.
    pub closed_with_target: i64,
    /// Of those, how many met it.
    pub closed_on_time: i64,
    /// Being worked on now.
    pub open: i64,
    /// Waiting for something now.
    pub paused: i64,
    /// Over their time target now.
    pub late: i64,
    /// Not done, and nobody is assigned.
    pub unassigned: i64,
}

impl TicketCounts {
    /// Tickets that are not done.
    pub fn not_done(self) -> i64 {
        self.open + self.paused
    }

    /// Share of the closed tickets that met their target, such as "80%". Empty if
    /// none of them had one.
    pub(super) fn on_time(self) -> String {
        if self.closed_with_target == 0 {
            return String::new();
        }
        format!("{}%", self.closed_on_time * 100 / self.closed_with_target)
    }
}

impl Sum for TicketCounts {
    fn sum<I: Iterator<Item = Self>>(items: I) -> Self {
        items.fold(Self::default(), |sum, item| Self {
            raised: sum.raised + item.raised,
            closed: sum.closed + item.closed,
            closed_with_target: sum.closed_with_target + item.closed_with_target,
            closed_on_time: sum.closed_on_time + item.closed_on_time,
            open: sum.open + item.open,
            paused: sum.paused + item.paused,
            late: sum.late + item.late,
            unassigned: sum.unassigned + item.unassigned,
        })
    }
}

/// The tickets of a team.
#[derive(Debug, Clone)]
pub struct TeamTickets {
    /// Name of the team. Empty for tickets without one.
    pub name: Option<String>,
    /// How many.
    pub counts: TicketCounts,
}

/// The tickets of a person. A ticket for two people counts for both.
#[derive(Debug, Clone)]
pub struct MemberTickets {
    /// Their name.
    pub name: String,
    /// Tickets done in the period that they were assigned to.
    pub closed: i64,
    /// What they wrote in timelines in the period: notes, calls, visits, replies.
    pub entries: i64,
    /// Their tickets that are not done.
    pub not_done: i64,
    /// Those of them that are late.
    pub late: i64,
}

/// A ticket that is not done.
#[derive(Debug, Clone)]
pub struct OpenTicket {
    /// Ticket id.
    pub id: Uuid,
    /// Its code.
    pub code: String,
    /// What it is about.
    pub subject: String,
    /// Customer and location.
    pub place: String,
    /// Name of its status.
    pub status: String,
    /// Name of its priority.
    pub priority: String,
    /// Names of the people who work on it.
    pub assignees: String,
    /// Whether it is over its time target.
    pub is_late: bool,
    /// Whole days since it was raised.
    pub age_days: i64,
}
