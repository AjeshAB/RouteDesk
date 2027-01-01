//! Starts the RouteDesk API.

use std::{error::Error, net::SocketAddr, sync::Arc};

use api::{AppState, HttpSettings, build_router};
use common::config::{AppConfig, FileStorage, SmtpSettings};
use domain::sessions::SessionPolicy;
use integrations::{
    files::{BucketStore, FileStore, FileStoreError, FolderStore},
    mail::{ImapInbox, Inbox, LogMailer, MailError, Mailer, SmtpMailer},
    ping::IcmpPinger,
};
use services::AppContext;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let config = AppConfig::from_env()?;
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let state = AppState {
        http: HttpSettings::from(&config),
        ctx: AppContext {
            pool: db::connect(&config.database_url).await?,
            mailer: connect_mailer(config.smtp.clone())?,
            inbox: match config.imap.clone() {
                Some(settings) => Some(Arc::new(ImapInbox::new(settings)?) as Arc<dyn Inbox>),
                None => None,
            },
            files: open_file_store(&config.file_storage)?,
            pinger: Arc::new(IcmpPinger::default()),
            app_origin: config.app_origin.clone(),
            secret_box: config.secret_box.clone(),
            session_policy: SessionPolicy::new(config.session_idle_hours, config.session_max_days),
        },
    };

    tokio::spawn(api::run_billing_timer(state.ctx.clone()));
    tokio::spawn(api::run_alert_timer(state.ctx.clone()));
    tokio::spawn(api::run_email_report_timer(state.ctx.clone()));
    tokio::spawn(api::run_ticket_timer(state.ctx.clone()));
    tokio::spawn(api::run_file_timer(state.ctx.clone()));
    tokio::spawn(api::run_mail_timer(state.ctx.clone()));

    let listener = tokio::net::TcpListener::bind(config.bind_address).await?;
    tracing::info!(address = %config.bind_address, "API is ready");
    axum::serve(
        listener,
        build_router(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_requested())
    .await?;
    Ok(())
}

/// Chooses how emails are sent. Without a mail server they go to the log.
fn connect_mailer(settings: Option<SmtpSettings>) -> Result<Arc<dyn Mailer>, MailError> {
    Ok(match settings {
        Some(settings) => Arc::new(SmtpMailer::new(settings)?),
        None => {
            tracing::warn!("no mail server is set up: emails are written to this log");
            Arc::new(LogMailer)
        }
    })
}

/// Opens the storage for uploaded files. A bucket is tried out in the background:
/// if it cannot be reached, only uploads and downloads fail, and the rest of
/// RouteDesk still works.
fn open_file_store(storage: &FileStorage) -> Result<Arc<dyn FileStore>, FileStoreError> {
    match storage {
        FileStorage::Bucket(settings) => {
            let store = Arc::new(BucketStore::new(settings.clone())?);
            let checked = store.clone();
            tokio::spawn(async move {
                match checked.check().await {
                    Ok(()) => tracing::info!("the bucket for files is ready"),
                    Err(error) => {
                        tracing::error!(%error, "the bucket for files cannot be used");
                    }
                }
            });
            Ok(store)
        }
        FileStorage::Folder(folder) => {
            tracing::warn!("uploaded files are kept in a folder: back it up, or use a bucket");
            Ok(Arc::new(FolderStore::new(folder)?))
        }
    }
}

/// Waits until the program is asked to stop, so running requests can finish.
async fn shutdown_requested() {
    let interrupt = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut stream) => {
                stream.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = interrupt => {}
        () = terminate => {}
    }
}
