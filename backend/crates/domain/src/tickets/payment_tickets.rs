//! Tickets for payments to ISPs that fall due.

use std::collections::HashMap;

use chrono::NaiveDate;
use uuid::Uuid;

use crate::isp_payments::IspDue;

/// A payment that has a ticket.
#[derive(Debug, Clone)]
pub struct PaymentInTicket {
    /// The ticket.
    pub ticket_id: Uuid,
    /// Whether the ticket is not done yet.
    pub is_open: bool,
    /// Project of the ticket.
    pub project_id: Option<Uuid>,
    /// Location of the ticket.
    pub location_id: Option<Uuid>,
    /// Link of the ticket.
    pub link_id: Option<Uuid>,
    /// The cost.
    pub charge_id: Uuid,
    /// First day that is paid for.
    pub period_start: NaiveDate,
    /// Last day that is paid for.
    pub period_end: NaiveDate,
    /// Day by which to pay.
    pub due_on: NaiveDate,
}

impl PaymentInTicket {
    /// Whether it is about the same days of the same cost. Once a part of them is
    /// paid, the rest begins later but is still the same payment.
    fn is_about(&self, due: &IspDue) -> bool {
        self.charge_id == due.charge_id
            && self.period_start <= due.period_end
            && due.period_start <= self.period_end
    }

    /// Whether its ticket is about the place that has to be paid for.
    fn is_at_place_of(&self, due: &IspDue) -> bool {
        place_of(due) == (self.project_id, self.location_id, self.link_id)
    }
}

/// Something to do so that tickets and payments agree.
#[derive(Debug)]
pub enum PaymentStep<'a> {
    /// A new ticket for these payments, which are all for one place.
    Raise(Vec<&'a IspDue>),
    /// More payments for the place of a ticket that is not done yet.
    Add(Uuid, Vec<&'a IspDue>),
    /// Nothing in this ticket is due any more.
    Settled {
        /// The ticket.
        ticket_id: Uuid,
        /// Whether it still has to be closed.
        is_open: bool,
    },
}

type Place = (Option<Uuid>, Option<Uuid>, Option<Uuid>);

fn place_of(due: &IspDue) -> Place {
    (Some(due.project_id), due.location_id, due.link_id)
}

/// Compares what is due with the tickets there are. A place has one open ticket for
/// all its payments, and a payment never gets a second one, even if somebody closed
/// the first without paying.
///
/// `dues` must reach at least as far ahead as the payments in `known`. New tickets
/// are for what falls due from `since` until `until`.
pub fn payment_steps<'a>(
    dues: &'a [IspDue],
    known: &[PaymentInTicket],
    since: NaiveDate,
    until: NaiveDate,
) -> Vec<PaymentStep<'a>> {
    let mut by_charge: HashMap<Uuid, Vec<&IspDue>> = HashMap::new();
    for due in dues {
        by_charge.entry(due.charge_id).or_default().push(due);
    }
    let is_still_due = |payment: &PaymentInTicket| {
        by_charge
            .get(&payment.charge_id)
            .is_some_and(|dues| dues.iter().any(|due| payment.is_about(due)))
    };
    let mut tickets: Vec<(&PaymentInTicket, bool)> = Vec::new();
    for payment in known {
        let is_due = is_still_due(payment);
        match tickets
            .iter_mut()
            .find(|(first, _)| first.ticket_id == payment.ticket_id)
        {
            Some((_, any_due)) => *any_due |= is_due,
            None => tickets.push((payment, is_due)),
        }
    }

    let mut groups: Vec<(Place, Vec<&IspDue>)> = Vec::new();
    for due in dues {
        let is_wanted = (since..=until).contains(&due.due_on);
        if !is_wanted || known.iter().any(|payment| payment.is_about(due)) {
            continue;
        }
        let place = place_of(due);
        match groups.iter_mut().find(|(known, _)| *known == place) {
            Some((_, group)) => group.push(due),
            None => groups.push((place, vec![due])),
        }
    }

    let settled = tickets
        .iter()
        .filter(|(_, any_due)| !any_due)
        .map(|(ticket, _)| PaymentStep::Settled {
            ticket_id: ticket.ticket_id,
            is_open: ticket.is_open,
        });
    let mut steps: Vec<_> = settled.collect();
    steps.extend(groups.into_iter().map(|(_, group)| {
        let open = tickets.iter().find(|(ticket, any_due)| {
            *any_due && ticket.is_open && ticket.is_at_place_of(group[0])
        });
        match open {
            Some((ticket, _)) => PaymentStep::Add(ticket.ticket_id, group),
            None => PaymentStep::Raise(group),
        }
    }));
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> NaiveDate {
        text.parse().unwrap()
    }

    /// What a link costs for January 2027 from a day on.
    fn due(charge: u128, link: u128, from: &str) -> IspDue {
        IspDue {
            charge_id: Uuid::from_u128(charge),
            isp_id: None,
            isp_name: None,
            project_id: Uuid::from_u128(1),
            project_name: "Acme".to_owned(),
            location_id: Some(Uuid::from_u128(2)),
            location_name: None,
            link_id: Some(Uuid::from_u128(link)),
            link_code: None,
            live_on: None,
            starts_on: day("2027-01-01"),
            type_id: Uuid::nil(),
            description: "Internet plan".to_owned(),
            period_start: day(from),
            period_end: day("2027-01-31"),
            due_on: day(from),
            is_overdue: false,
            is_first: false,
            currency: "INR".to_owned(),
            net: 100,
            tax: 18,
        }
    }

    fn known(ticket: u128, is_open: bool, due: &IspDue) -> PaymentInTicket {
        PaymentInTicket {
            ticket_id: Uuid::from_u128(ticket),
            is_open,
            project_id: Some(due.project_id),
            location_id: due.location_id,
            link_id: due.link_id,
            charge_id: due.charge_id,
            period_start: day("2027-01-01"),
            period_end: due.period_end,
            due_on: day("2027-01-01"),
        }
    }

    fn steps<'a>(dues: &'a [IspDue], known: &[PaymentInTicket]) -> Vec<PaymentStep<'a>> {
        payment_steps(dues, known, day("2027-01-01"), day("2027-01-08"))
    }

    #[test]
    fn a_link_gets_one_ticket_for_all_that_is_due() {
        let dues = [
            due(10, 5, "2027-01-01"),
            due(11, 5, "2027-01-02"),
            due(12, 6, "2027-01-02"),
            due(13, 6, "2027-01-20"),
            due(14, 7, "2026-12-31"),
        ];
        let found = steps(&dues, &[]);
        let sizes: Vec<_> = found
            .iter()
            .map(|step| match step {
                PaymentStep::Raise(dues) => dues.len(),
                other => panic!("{other:?}"),
            })
            .collect();
        // Too early, and from before the tickets were switched on.
        assert_eq!(sizes, [2, 1]);
    }

    #[test]
    fn what_has_a_ticket_gets_no_other_one() {
        let first = due(10, 5, "2027-01-01");
        // Half of January was paid, and another cost of the link falls due.
        let dues = [due(10, 5, "2027-01-08"), due(11, 5, "2027-01-08")];
        let ticket = Uuid::from_u128(50);
        let found = steps(&dues, &[known(50, true, &first)]);
        assert!(
            matches!(&found[..], [PaymentStep::Add(id, dues)] if *id == ticket && dues.len() == 1)
        );
        // Somebody closed it without paying.
        let found = steps(&dues[..1], &[known(50, false, &first)]);
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_ticket_ends_with_its_last_payment() {
        let (one, two) = (due(10, 5, "2027-01-01"), due(11, 5, "2027-01-01"));
        let both = [known(50, true, &one), known(50, true, &two)];
        assert!(steps(std::slice::from_ref(&two), &both).is_empty());
        let found = steps(&[], &both);
        assert!(matches!(
            found[..],
            [PaymentStep::Settled { is_open: true, .. }]
        ));
    }
}
