//! Sending through a mail server.

use std::time::Duration;

use async_trait::async_trait;
use common::config::{MailSecurity, SmtpSettings};
use lettre::{
    Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::{
        Mailbox, MultiPart,
        header::{ContentType, HeaderName, HeaderValue},
    },
    transport::smtp::{
        authentication::Credentials,
        client::{Tls, TlsParameters},
    },
};

use super::{Email, MailError, Mailer};

/// How long the server may take for one step.
const TIMEOUT: Duration = Duration::from_secs(30);

/// Sends through the mail server of the company.
pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from: Mailbox,
    address: String,
}

impl SmtpMailer {
    /// Prepares the connection. It is only opened once there is something to send,
    /// so RouteDesk starts even if the mail server is away.
    pub fn new(settings: SmtpSettings) -> Result<Self, MailError> {
        let from: Mailbox = settings.from.parse().map_err(|_| {
            MailError::for_now("MAIL_FROM is not an address, such as Support <support@example.com>")
        })?;
        let tls = |host: String| TlsParameters::new(host).map_err(MailError::for_now);
        let tls = match settings.security {
            MailSecurity::Tls => Tls::Wrapper(tls(settings.host.clone())?),
            MailSecurity::StartTls => Tls::Required(tls(settings.host.clone())?),
            MailSecurity::None => Tls::None,
        };
        let mut builder = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(settings.host)
            .port(settings.port)
            .tls(tls)
            .timeout(Some(TIMEOUT));
        if let Some((user, password)) = settings.login {
            builder = builder.credentials(Credentials::new(user, password));
        }
        Ok(Self {
            transport: builder.build(),
            address: from.email.to_string().to_lowercase(),
            from,
        })
    }

    /// Writes a message the way mail servers expect it.
    fn write(&self, email: Email) -> Result<Message, MailError> {
        let refused = |reason: &str| MailError {
            reason: reason.to_owned(),
            is_final: true,
        };
        let to: Address = email
            .to
            .parse()
            .map_err(|_| refused("The address is not valid."))?;
        let mut builder = Message::builder()
            .from(self.from.clone())
            .to(Mailbox::new(None, to))
            .subject(email.subject)
            .message_id(Some(format!("<{}@{}>", email.id, self.from.email.domain())));
        if let Some(last) = email.earlier.last() {
            builder = builder
                .in_reply_to(last.clone())
                .references(email.earlier.join(" "));
        }
        let written = match email.html {
            Some(html) => builder.multipart(MultiPart::alternative_plain_html(email.body, html)),
            None => builder.header(ContentType::TEXT_PLAIN).body(email.body),
        };
        let mut message = written.map_err(|_| refused("The message could not be written."))?;
        if email.is_automatic {
            message.headers_mut().insert_raw(HeaderValue::new(
                HeaderName::new_from_ascii_str("Auto-Submitted"),
                "auto-generated".to_owned(),
            ));
        }
        Ok(message)
    }
}

#[async_trait]
impl Mailer for SmtpMailer {
    async fn send(&self, email: Email) -> Result<(), MailError> {
        let to = email.to.clone();
        let message = self.write(email)?;
        match self.transport.send(message).await {
            Ok(_) => Ok(()),
            Err(error) => {
                let mut reason = error.to_string();
                let mut source = std::error::Error::source(&error);
                while let Some(cause) = source {
                    let cause_text = cause.to_string();
                    if !reason.contains(&cause_text) {
                        reason = format!("{reason}: {cause_text}");
                    }
                    source = cause.source();
                }
                Err(MailError {
                    // Codes that start with 5.1 speak of the address itself. Other
                    // refusals, such as a wrong password, can be put right.
                    is_final: error.is_permanent() && reason.contains("5.1."),
                    reason: reason.replace(&to, "the recipient"),
                })
            }
        }
    }

    fn sender(&self) -> Option<&str> {
        Some(&self.address)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mailer() -> SmtpMailer {
        SmtpMailer::new(SmtpSettings {
            host: "localhost".to_owned(),
            port: 2525,
            security: MailSecurity::None,
            login: None,
            from: "Acme Support <Support@acme.example>".to_owned(),
        })
        .unwrap()
    }

    #[tokio::test]
    async fn sends_a_layout_next_to_the_plain_text() {
        let mut email = Email::automatic(
            "ravi@example.com".to_owned(),
            "Report".to_owned(),
            "Just text".to_owned(),
        );
        email.html = Some("<p>With a layout</p>".to_owned());
        let text = String::from_utf8(mailer().write(email).unwrap().formatted()).unwrap();
        for part in [
            "multipart/alternative",
            "text/plain",
            "Just text",
            "text/html",
            "<p>With a layout</p>",
            "Auto-Submitted: auto-generated",
        ] {
            assert!(text.contains(part), "{part} is missing in\n{text}");
        }
    }

    #[tokio::test]
    async fn writes_what_other_mail_programs_need() {
        let mailer = mailer();
        let mut email = Email::automatic(
            "ravi@example.com".to_owned(),
            "[TKT-1001] Café\r\nBcc: someone@example.com".to_owned(),
            "Hello".to_owned(),
        );
        email.earlier = vec!["<a@example.com>".to_owned(), "<b@example.com>".to_owned()];
        let id = email.id;
        let text = String::from_utf8(mailer.write(email).unwrap().formatted()).unwrap();
        for line in [
            &format!("Message-ID: <{id}@acme.example>"),
            "In-Reply-To: <b@example.com>",
            "References: <a@example.com> <b@example.com>",
            "Auto-Submitted: auto-generated",
        ] {
            assert!(text.contains(line), "{line} is missing in\n{text}");
        }
        // A line break in a subject must not start a header of its own.
        assert!(!text.contains("\nBcc:"), "{text}");
        assert_eq!(mailer.sender(), Some("support@acme.example"));
    }
}
