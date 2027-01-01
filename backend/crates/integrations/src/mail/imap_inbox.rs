//! Reading a mailbox on a mail server.

use std::{sync::Arc, time::Duration};

use async_imap::{Client, Session, types::Fetch};
use async_trait::async_trait;
use chrono::{Days, Utc};
use common::config::{ImapSettings, MailSecurity};
use futures_util::TryStreamExt;
use rustls::{ClientConfig, RootCertStore, pki_types::ServerName};
use tokio::{net::TcpStream, time::timeout};
use tokio_rustls::TlsConnector;

use super::{FetchedEmail, FetchedEmails, Inbox, IncomingEmail, MailError, MailboxPosition};

/// How long one visit to the mailbox may take.
const TIMEOUT: Duration = Duration::from_secs(120);
/// Most messages for each visit, so that one visit stays short.
const BATCH: usize = 10;
/// Largest message that is read. Mail servers rarely accept more than 25 MB, and
/// files grow by a third on their way.
const MAX_BYTES: u32 = 40 * 1024 * 1024;

/// The connection to the server, encrypted or not.
trait Stream: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + std::fmt::Debug {}
impl<T: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + std::fmt::Debug> Stream
    for T
{
}

/// A folder of a mailbox on a mail server.
pub struct ImapInbox {
    settings: ImapSettings,
    name: String,
    tls: TlsConnector,
}

impl ImapInbox {
    /// Prepares the connection. Each visit opens a new one.
    pub fn new(settings: ImapSettings) -> Result<Self, MailError> {
        let roots = RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        // Named here, because other crates bring a second one along.
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(MailError::for_now)?
            .with_root_certificates(roots)
            .with_no_client_auth();
        Ok(Self {
            name: format!(
                "{} at {}, {}",
                settings.user, settings.host, settings.folder
            ),
            tls: TlsConnector::from(Arc::new(config)),
            settings,
        })
    }

    async fn log_in(&self) -> Result<Session<Box<dyn Stream>>, MailError> {
        let ImapSettings { host, port, .. } = &self.settings;
        let connection = TcpStream::connect((host.as_str(), *port))
            .await
            .map_err(MailError::for_now)?;
        let stream: Box<dyn Stream> = match self.settings.security {
            MailSecurity::None => Box::new(connection),
            _ => {
                let name = ServerName::try_from(host.clone()).map_err(MailError::for_now)?;
                let encrypted = self.tls.connect(name, connection).await;
                Box::new(encrypted.map_err(MailError::for_now)?)
            }
        };
        let mut client = Client::new(stream);
        client.read_response().await.map_err(MailError::for_now)?;
        client
            .login(&self.settings.user, &self.settings.password)
            .await
            .map_err(|(error, _)| MailError::for_now(error))
    }

    async fn visit(&self, position: Option<MailboxPosition>) -> Result<FetchedEmails, MailError> {
        let mut session = self.log_in().await?;
        let fetched = read_folder(&mut session, &self.settings.folder, position).await;
        // The server closes the connection anyway if this fails.
        let _ = session.logout().await;
        fetched.map_err(MailError::for_now)
    }
}

#[async_trait]
impl Inbox for ImapInbox {
    fn name(&self) -> &str {
        &self.name
    }

    async fn fetch(&self, position: Option<MailboxPosition>) -> Result<FetchedEmails, MailError> {
        timeout(TIMEOUT, self.visit(position))
            .await
            .map_err(|_| MailError::for_now("the mail server took too long"))?
    }
}

/// Reads the next messages. `EXAMINE` and `PEEK` leave the folder as it is, so
/// people can use the mailbox as well.
async fn read_folder(
    session: &mut Session<Box<dyn Stream>>,
    folder: &str,
    position: Option<MailboxPosition>,
) -> async_imap::error::Result<FetchedEmails> {
    let state = session.examine(folder).await?;
    let validity = state.uid_validity.unwrap_or_default();
    let (Some(position), true) = (position, state.exists > 0) else {
        // Some servers do not say which number comes next. The last message does.
        let last = match state.uid_next {
            Some(next) => next.saturating_sub(1),
            None if state.exists == 0 => 0,
            None => list_sizes(session, "*").await?.last().map_or(0, |it| it.0),
        };
        let position = MailboxPosition { validity, last };
        return Ok(FetchedEmails {
            emails: Vec::new(),
            position,
        });
    };
    let mut waiting = if position.validity == validity {
        let range = format!("{}:*", position.last.saturating_add(1));
        list_sizes(session, &range).await?
    } else {
        // The old numbers say nothing any more. Messages of the last days are read
        // again, and whoever asked leaves out those that they know.
        let since = Utc::now() - Days::new(2);
        let query = format!("SINCE {}", since.format("%d-%b-%Y"));
        let uids = session.uid_search(query).await?;
        let uids: Vec<_> = uids.iter().map(u32::to_string).collect();
        match uids.is_empty() {
            true => Vec::new(),
            false => list_sizes(session, &uids.join(",")).await?,
        }
    };
    // `5:*` names the last message even if its number is below 5.
    if position.validity == validity {
        waiting.retain(|(uid, _)| *uid > position.last);
    }
    waiting.truncate(BATCH);

    let mut emails = Vec::new();
    for (uid, size) in waiting {
        let email = if size > MAX_BYTES {
            None
        } else {
            let found = fetch(session, &uid.to_string(), "(UID BODY.PEEK[])").await?;
            let body = found.iter().find_map(Fetch::body);
            body.and_then(IncomingEmail::read)
        };
        let last = uid;
        emails.push(FetchedEmail {
            position: MailboxPosition { validity, last },
            email,
        });
    }
    let last = emails.last().map(|it| it.position);
    Ok(FetchedEmails {
        position: last.unwrap_or(MailboxPosition {
            validity,
            last: if position.validity == validity {
                position.last
            } else {
                state.uid_next.map_or(0, |next| next.saturating_sub(1))
            },
        }),
        emails,
    })
}

/// Lists the numbers and sizes of messages, by number.
async fn list_sizes(
    session: &mut Session<Box<dyn Stream>>,
    uids: &str,
) -> async_imap::error::Result<Vec<(u32, u32)>> {
    let found = fetch(session, uids, "(UID RFC822.SIZE)").await?;
    let mut sizes: Vec<_> = found
        .iter()
        .filter_map(|message| Some((message.uid?, message.size.unwrap_or_default())))
        .collect();
    sizes.sort_unstable();
    Ok(sizes)
}

async fn fetch(
    session: &mut Session<Box<dyn Stream>>,
    uids: &str,
    what: &str,
) -> async_imap::error::Result<Vec<Fetch>> {
    session.uid_fetch(uids, what).await?.try_collect().await
}
