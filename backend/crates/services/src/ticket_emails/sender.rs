//! Finding out who wrote an email.

use db::email_senders::KnownSender;
use domain::access::Actor;
use integrations::mail::IncomingEmail;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ServiceResult,
    shared::{Author, load_actor},
};

/// Who wrote an email, as far as we can tell.
pub(super) struct Sender {
    /// Their login. Empty if they have none, or if the email is a forgery.
    pub actor: Option<Actor>,
    /// Projects that their address belongs to.
    pub project_ids: Vec<Uuid>,
    /// Whether their address belongs to a login or a contact.
    pub is_known: bool,
    /// Name and address, for people to read.
    pub label: String,
}

impl Sender {
    /// Looks up the address of an email. Anyone can write any address, so an email
    /// that our mail server found to be false counts as written by a stranger.
    pub async fn find(conn: &mut PgConnection, email: &IncomingEmail) -> ServiceResult<Self> {
        let label = match &email.name {
            Some(name) => format!("{name} <{}>", email.address),
            None => email.address.clone(),
        };
        if email.is_forged {
            return Ok(Self {
                actor: None,
                project_ids: Vec::new(),
                is_known: false,
                label,
            });
        }
        let KnownSender {
            user_id,
            project_ids,
            is_contact,
        } = db::email_senders::find(conn, &email.address).await?;
        let actor = match user_id {
            Some(id) => load_actor(conn, id).await?,
            None => None,
        };
        Ok(Self {
            is_known: actor.is_some() || is_contact,
            actor,
            project_ids,
            label,
        })
    }

    /// The colleague who wrote, if it was one.
    pub fn colleague(&self) -> Option<&Actor> {
        self.actor.as_ref().filter(|actor| !actor.is_customer())
    }

    /// The same as the author of a change.
    pub fn author(&self) -> Author<'_> {
        Author::by_email(self.actor.as_ref(), &self.label)
    }
}
