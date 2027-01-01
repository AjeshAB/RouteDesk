//! Starts the RouteDesk API.

use std::{error::Error, net::SocketAddr, sync::Arc};

use api::{AppState, HttpSettings, build_router};
use common::config::AppConfig;
use domain::sessions::SessionPolicy;
use integrations::mail::LogMailer;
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
    tracing::warn!("no mail server is connected: emails are written to this log");

    let state = AppState {
        http: HttpSettings::from(&config),
        ctx: AppContext {
            pool: db::connect(&config.database_url).await?,
            mailer: Arc::new(LogMailer),
            app_origin: config.app_origin.clone(),
            secret_box: config.secret_box.clone(),
            session_policy: SessionPolicy::new(config.session_idle_hours, config.session_max_days),
        },
    };

    tokio::spawn(api::run_billing_timer(state.ctx.clone()));
    tokio::spawn(api::run_alert_timer(state.ctx.clone()));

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
