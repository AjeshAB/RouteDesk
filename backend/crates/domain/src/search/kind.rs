//! What the search can find.

use super::SearchPage;
use crate::{
    access::{Actor, catalogue::charges},
    fields::RecordKind,
    shared::stored_enum,
};

stored_enum! {
    /// A kind of record that the search finds.
    pub enum SearchKind {
        /// A customer.
        Project = "project",
        /// A site.
        Location = "location",
        /// An internet link.
        Link = "link",
        /// An internet provider.
        Isp = "isp",
        /// A ticket.
        Ticket = "ticket",
        /// An invoice or a credit note.
        Invoice = "invoice",
        /// A payment to an ISP.
        IspPayment = "isp_payment",
        /// An expense of the office or for a location.
        Expense = "expense",
        /// A person to call.
        Contact = "contact",
        /// A note, call or reply on a ticket.
        TicketEntry = "ticket_entry",
        /// A file, by its name and note.
        File = "file",
        /// A device on a link.
        Equipment = "equipment",
        /// A Wi-Fi, router or portal login, never its password.
        Login = "login",
        /// Who invoices are addressed to.
        BillingProfile = "billing_profile",
        /// A price or an ISP cost.
        Charge = "charge",
        /// Someone who can log in.
        User = "user",
        /// A team.
        Team = "team",
        /// A role.
        Role = "role",
    }
}

impl SearchKind {
    /// Every kind, in the order people see them.
    pub const ALL: [Self; 18] = [
        Self::Project,
        Self::Location,
        Self::Link,
        Self::Ticket,
        Self::Invoice,
        Self::Contact,
        Self::Isp,
        Self::Equipment,
        Self::Login,
        Self::File,
        Self::TicketEntry,
        Self::BillingProfile,
        Self::Charge,
        Self::IspPayment,
        Self::Expense,
        Self::User,
        Self::Team,
        Self::Role,
    ];

    /// The pages that matches of this kind can open.
    fn pages(self) -> &'static [SearchPage] {
        match self {
            Self::Project | Self::BillingProfile => &[SearchPage::Project],
            Self::Location => &[SearchPage::Location],
            Self::Link | Self::Equipment | Self::Login => &[SearchPage::Link],
            Self::Isp => &[SearchPage::Isp],
            Self::Ticket | Self::TicketEntry => &[SearchPage::Ticket],
            Self::Invoice => &[SearchPage::Invoice],
            Self::IspPayment => &[SearchPage::IspPayment],
            Self::Expense => &[SearchPage::Expense],
            Self::Contact => &[
                SearchPage::Project,
                SearchPage::Location,
                SearchPage::Link,
                SearchPage::Isp,
            ],
            Self::File => &[
                SearchPage::Project,
                SearchPage::Location,
                SearchPage::Link,
                SearchPage::Isp,
                SearchPage::Ticket,
                SearchPage::IspPayment,
                SearchPage::Expense,
            ],
            Self::Charge => &[SearchPage::Project, SearchPage::Location, SearchPage::Link],
            Self::User => &[SearchPage::User],
            Self::Team => &[SearchPage::Team],
            Self::Role => &[SearchPage::Role],
        }
    }

    /// Whether a person may find this kind of record at all: they can open a
    /// page that shows it, and it is not kept from them on that page.
    pub fn is_open_to(self, actor: &Actor) -> bool {
        let is_shown = match self {
            Self::Login => !actor.is_customer(),
            Self::Charge => {
                !actor.is_customer()
                    && actor
                        .require_any(&[charges::VIEW, charges::VIEW_COSTS])
                        .is_ok()
            }
            _ => true,
        };
        is_shown && self.pages().iter().any(|page| page.is_open_to(actor))
    }

    /// Whose optional details the record has, if any.
    pub fn record_kind(self) -> Option<RecordKind> {
        match self {
            Self::Project => Some(RecordKind::Project),
            Self::Location => Some(RecordKind::Location),
            Self::Link => Some(RecordKind::Link),
            Self::Isp => Some(RecordKind::Isp),
            Self::Ticket => Some(RecordKind::Ticket),
            Self::Equipment => Some(RecordKind::Equipment),
            Self::BillingProfile => Some(RecordKind::BillingProfile),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::access::{
        Permission, PermissionSet, Portal,
        catalogue::{links, projects, tickets},
    };

    fn kinds_of(portal: Portal, permissions: PermissionSet) -> Vec<SearchKind> {
        let actor = Actor {
            user_id: Uuid::nil(),
            portal,
            is_admin: false,
            permissions,
        };
        let mut kinds = SearchKind::ALL.to_vec();
        kinds.retain(|kind| kind.is_open_to(&actor));
        kinds
    }

    fn holding(permissions: &[Permission]) -> PermissionSet {
        permissions.iter().copied().collect()
    }

    #[test]
    fn people_find_what_their_pages_show() {
        let all = kinds_of(Portal::Operations, PermissionSet::all());
        assert_eq!(all, SearchKind::ALL);
        assert!(kinds_of(Portal::Operations, holding(&[])).is_empty());
        assert_eq!(
            kinds_of(Portal::Operations, holding(&[tickets::VIEW])),
            [
                SearchKind::Ticket,
                SearchKind::File,
                SearchKind::TicketEntry
            ]
        );
        let costs = holding(&[links::VIEW, charges::VIEW_COSTS]);
        assert!(kinds_of(Portal::Operations, costs).contains(&SearchKind::Charge));
        let no_page = holding(&[charges::VIEW]);
        assert!(kinds_of(Portal::Operations, no_page).is_empty());
    }

    #[test]
    fn customers_only_find_what_their_portal_has() {
        use SearchKind::{Contact, Equipment, File, Invoice, Link, Location, Ticket, TicketEntry};
        assert_eq!(
            kinds_of(Portal::Customer, PermissionSet::all()),
            [
                Location,
                Link,
                Ticket,
                Invoice,
                Contact,
                Equipment,
                File,
                TicketEntry
            ]
        );
        assert!(kinds_of(Portal::Customer, holding(&[projects::VIEW])).is_empty());
    }
}
