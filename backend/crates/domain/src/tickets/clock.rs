//! How much time a ticket has left.

use chrono::{DateTime, TimeDelta, Utc};

use super::StatusGroup;
use crate::{ticket_targets::TicketTargetInput, work_calendars::WorkCalendar};

/// A moment by which something has to be done.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TicketDeadline {
    /// From when on it counts as near.
    pub warn_at: Option<DateTime<Utc>>,
    /// When it is over.
    pub due_at: Option<DateTime<Utc>>,
}

/// The stopwatch of a ticket. It runs while the ticket is open, stands still while
/// it is paused and ends when it is done. Opened again, it goes on from there.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TicketClock {
    /// Working time that was used up before it last started, in seconds.
    pub worked_seconds: i64,
    /// Since when it runs. Empty while it stands still.
    pub started_at: Option<DateTime<Utc>>,
    /// By when the customer needs a first reply.
    pub first_reply: TicketDeadline,
    /// By when the work has to be done.
    pub resolution: TicketDeadline,
}

/// What the clock needs to know about the ticket.
#[derive(Debug, Clone, Copy)]
pub struct ClockedTicket {
    /// What its status means.
    pub group: StatusGroup,
    /// Whether there is a customer who can read a reply.
    pub is_for_customer: bool,
    /// When staff first replied.
    pub first_replied_at: Option<DateTime<Utc>>,
    /// When it was done.
    pub resolved_at: Option<DateTime<Utc>>,
}

/// The target that counts for a ticket.
#[derive(Debug, Clone, Copy)]
pub struct ClockTarget<'a> {
    /// The times.
    pub target: &'a TicketTargetInput,
    /// The hours that count.
    pub calendar: &'a WorkCalendar,
    /// Share of each time after which it counts as nearly over.
    pub warn_percent: i32,
}

impl ClockTarget<'_> {
    /// Works out a deadline for so many minutes, of which some seconds were
    /// already used up at the moment `from`.
    fn deadline(
        &self,
        minutes: Option<i32>,
        worked_seconds: i64,
        from: DateTime<Utc>,
    ) -> TicketDeadline {
        let Some(minutes) = minutes else {
            return TicketDeadline::default();
        };
        let after = |seconds: i64| {
            let left = TimeDelta::seconds(seconds - worked_seconds);
            if left < TimeDelta::zero() {
                // It was over before the clock stopped. How long before is only
                // needed roughly, so nights are not looked at.
                Some(from + left)
            } else {
                self.calendar.add(from, left)
            }
        };
        let seconds = i64::from(minutes) * 60;
        TicketDeadline {
            warn_at: after(seconds * i64::from(self.warn_percent) / 100),
            due_at: after(seconds),
        }
    }
}

impl TicketClock {
    /// Brings the clock in line with the ticket as it is now. Doing it twice
    /// changes nothing more.
    #[must_use]
    pub fn updated(
        self,
        ticket: ClockedTicket,
        target: Option<ClockTarget<'_>>,
        now: DateTime<Utc>,
    ) -> Self {
        let stops_at = match ticket.group {
            StatusGroup::Open => None,
            StatusGroup::Paused => Some(now),
            StatusGroup::Resolved => Some(ticket.resolved_at.unwrap_or(now)),
        };
        let time_until = |end: DateTime<Utc>| {
            let Some(started_at) = self.started_at else {
                return 0;
            };
            match target {
                Some(target) => target.calendar.between(started_at, end),
                // Without a target there are no working hours to go by.
                None => (end - started_at).max(TimeDelta::zero()),
            }
            .num_seconds()
        };
        let (worked_seconds, started_at) = match stops_at {
            Some(end) => (self.worked_seconds + time_until(end), None),
            None => (self.worked_seconds, Some(self.started_at.unwrap_or(now))),
        };
        // What is over keeps the deadline that people saw while it was not.
        let settled = |before: TicketDeadline, minutes, worked, end| match (before.due_at, target) {
            (Some(_), _) | (_, None) => before,
            (None, Some(target)) => target.deadline(minutes, worked, end),
        };
        let first_reply_minutes = target.and_then(|target| target.target.first_reply_minutes);
        let resolution_minutes = target.and_then(|target| target.target.resolution_minutes);
        let running = |minutes| match (target, started_at) {
            (Some(target), Some(started_at)) => {
                target.deadline(minutes, worked_seconds, started_at)
            }
            _ => TicketDeadline::default(),
        };
        Self {
            worked_seconds,
            started_at,
            first_reply: match ticket.first_replied_at {
                _ if !ticket.is_for_customer => TicketDeadline::default(),
                Some(end) => {
                    let worked = self.worked_seconds + time_until(end);
                    settled(self.first_reply, first_reply_minutes, worked, end)
                }
                None => running(first_reply_minutes),
            },
            resolution: match stops_at {
                Some(end) if ticket.group == StatusGroup::Resolved => {
                    settled(self.resolution, resolution_minutes, worked_seconds, end)
                }
                _ => running(resolution_minutes),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::work_calendars::WorkCalendarInput;

    fn at(minutes: i64) -> DateTime<Utc> {
        "2027-01-01T00:00:00Z".parse::<DateTime<Utc>>().unwrap() + TimeDelta::minutes(minutes)
    }

    fn calendar() -> WorkCalendar {
        WorkCalendar {
            id: Uuid::nil(),
            input: WorkCalendarInput {
                name: "Always".to_owned(),
                time_zone: "UTC".to_owned(),
                is_always: true,
                hours: Vec::new(),
                holidays: Vec::new(),
            },
        }
    }

    const TARGET: TicketTargetInput = TicketTargetInput {
        project_id: None,
        type_id: None,
        priority_id: None,
        calendar_id: Uuid::nil(),
        first_reply_minutes: Some(10),
        resolution_minutes: Some(100),
    };

    /// A clock that started at minute 0, and what happens to it.
    struct Story {
        clock: TicketClock,
        ticket: ClockedTicket,
    }

    impl Story {
        fn new() -> Self {
            let mut story = Self {
                clock: TicketClock::default(),
                ticket: ClockedTicket {
                    group: StatusGroup::Open,
                    is_for_customer: true,
                    first_replied_at: None,
                    resolved_at: None,
                },
            };
            story.look(0);
            story
        }

        fn look(&mut self, minute: i64) {
            let calendar = calendar();
            let target = ClockTarget {
                target: &TARGET,
                calendar: &calendar,
                warn_percent: 80,
            };
            let once = self.clock.updated(self.ticket, Some(target), at(minute));
            self.clock = once.updated(self.ticket, Some(target), at(minute));
            assert_eq!(self.clock, once, "a second look changed something");
        }

        fn move_to(&mut self, group: StatusGroup, minute: i64) {
            self.ticket.group = group;
            self.ticket.resolved_at = (group == StatusGroup::Resolved).then(|| at(minute));
            self.look(minute);
        }
    }

    #[test]
    fn both_times_start_with_the_ticket() {
        let clock = Story::new().clock;
        assert_eq!(clock.first_reply.due_at, Some(at(10)));
        assert_eq!(clock.resolution.warn_at, Some(at(80)));
        assert_eq!(clock.resolution.due_at, Some(at(100)));
    }

    #[test]
    fn a_pause_does_not_count() {
        let mut story = Story::new();
        story.move_to(StatusGroup::Paused, 30);
        assert_eq!(story.clock.resolution.due_at, None);
        assert_eq!(story.clock.worked_seconds, 30 * 60);
        story.move_to(StatusGroup::Open, 500);
        assert_eq!(story.clock.resolution.due_at, Some(at(570)));
    }

    #[test]
    fn a_ticket_that_is_done_keeps_its_deadline() {
        let mut story = Story::new();
        story.move_to(StatusGroup::Resolved, 130);
        assert_eq!(story.clock.resolution.due_at, Some(at(100)));
        assert_eq!(story.clock.started_at, None);
        story.look(900);
        assert_eq!(story.clock.resolution.due_at, Some(at(100)));
        // Opened again it is still late, and goes on counting.
        story.move_to(StatusGroup::Open, 1000);
        assert_eq!(story.clock.resolution.due_at, Some(at(970)));
    }

    #[test]
    fn closing_during_a_pause_tells_whether_it_was_in_time() {
        let mut in_time = Story::new();
        in_time.move_to(StatusGroup::Paused, 50);
        in_time.move_to(StatusGroup::Resolved, 400);
        assert_eq!(in_time.clock.resolution.due_at, Some(at(450)));
        let mut late = Story::new();
        late.move_to(StatusGroup::Paused, 120);
        late.move_to(StatusGroup::Resolved, 400);
        assert_eq!(late.clock.resolution.due_at, Some(at(380)));
    }

    #[test]
    fn the_first_reply_ends_its_own_time_only() {
        let mut story = Story::new();
        story.ticket.first_replied_at = Some(at(15));
        story.look(15);
        story.look(60);
        assert_eq!(story.clock.first_reply.due_at, Some(at(10)));
        assert_eq!(story.clock.resolution.due_at, Some(at(100)));
    }

    #[test]
    fn nobody_waits_for_a_reply_to_an_internal_ticket() {
        let mut story = Story::new();
        story.ticket.is_for_customer = false;
        story.look(5);
        assert_eq!(story.clock.first_reply, TicketDeadline::default());
    }

    #[test]
    fn without_a_target_nothing_is_due() {
        let clock = Story::new().clock;
        let ticket = Story::new().ticket;
        let clock = clock.updated(ticket, None, at(20));
        assert_eq!(clock.resolution, TicketDeadline::default());
        assert_eq!(clock.started_at, Some(at(0)));
    }
}
