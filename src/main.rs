mod jw;
mod model;
mod report;
mod source;
mod web;

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::Arc,
    time::Duration,
};

use anyhow::{Result, bail};
use clap::Parser;

use crate::{
    source::{CachedSource, FixtureSource, LibrarySource},
    web::AppState,
};

/// What I haven't watched yet on my JustWatch services, grouped by provider.
#[derive(Parser)]
struct Args {
    /// JustWatch session token (copied from the browser while logged in).
    #[arg(long, env = "JW_TOKEN", hide_env_values = true)]
    token: Option<String>,

    #[arg(long, env = "JW_COUNTRY", default_value = "CR")]
    country: String,

    #[arg(long, env = "JW_LANGUAGE", default_value = "es")]
    language: String,

    /// Use these services (JustWatch short names, e.g. nfx,dnp,prv) instead of
    /// the ones selected in "Mis Servicios".
    #[arg(long, env = "JW_PACKAGES", value_delimiter = ',')]
    packages: Vec<String>,

    /// Read the library from a JSON file instead of JustWatch.
    #[arg(long)]
    fixture: Option<PathBuf>,

    /// Write the page to this file and exit, instead of serving it.
    #[arg(long = "static", value_name = "OUT.html")]
    static_out: Option<PathBuf>,

    /// Address to listen on. Anything but localhost exposes your viewing
    /// history to the network.
    #[arg(long, env = "HOST", default_value_t = IpAddr::V4(Ipv4Addr::LOCALHOST))]
    host: IpAddr,

    #[arg(long, env = "PORT", default_value_t = 3000)]
    port: u16,

    /// Minutes to keep JustWatch data before fetching it again.
    #[arg(long, env = "JW_CACHE_MINUTES", default_value_t = 30)]
    cache_minutes: u64,

    /// Longest a page request may take, including a full JustWatch reload.
    #[arg(long, env = "REQUEST_TIMEOUT_SECS", default_value_t = 120)]
    request_timeout_secs: u64,

    /// Seconds to wait for a connection to JustWatch.
    #[arg(long, env = "JW_CONNECT_TIMEOUT_SECS", default_value_t = 10)]
    jw_connect_timeout_secs: u64,

    /// Seconds one JustWatch API call may take.
    #[arg(long, env = "JW_TIMEOUT_SECS", default_value_t = 30)]
    jw_timeout_secs: u64,

    /// `app-version` header sent to JustWatch; change it if JustWatch starts
    /// rejecting this client's version.
    #[arg(long, env = "JW_APP_VERSION", default_value = jw::DEFAULT_APP_VERSION)]
    jw_app_version: String,
}

impl Args {
    /// Factory: picks the library source from the arguments, so nothing
    /// downstream needs to know which one it got.
    fn source(&self) -> Result<Box<dyn LibrarySource>> {
        if let Some(path) = &self.fixture {
            return Ok(Box::new(FixtureSource::new(path.clone())));
        }
        let Some(token) = self.token.clone() else {
            bail!("Set JW_TOKEN in .env (see README), or pass --fixture <file>.");
        };
        let client = jw::Client::new(jw::Config {
            token,
            country: self.country.clone(),
            language: self.language.clone(),
            packages_override: self.packages.clone(),
            app_version: self.jw_app_version.clone(),
            connect_timeout: Duration::from_secs(self.jw_connect_timeout_secs),
            timeout: Duration::from_secs(self.jw_timeout_secs),
        })?;
        match client.token_expires_in() {
            Some(Some(left)) => tracing::info!("JW_TOKEN expires in {} min", left.as_secs() / 60),
            Some(None) => tracing::warn!("JW_TOKEN has already expired; copy a fresh one"),
            None => {}
        }
        Ok(Box::new(client))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "streaming_watchlist=info".into()),
        )
        .init();
    let args = Args::parse();

    let state = Arc::new(AppState {
        source: CachedSource::new(args.source()?, Duration::from_secs(args.cache_minutes * 60)),
        country: args.country,
        request_timeout: Duration::from_secs(args.request_timeout_secs),
    });

    if let Some(out) = args.static_out {
        let html = web::render_index(&state, false).await?;
        tokio::fs::write(&out, html).await?;
        println!("Wrote {}", out.display());
        return Ok(());
    }

    let addr = SocketAddr::new(args.host, args.port);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("Open http://{addr}");
    axum::serve(listener, web::router(state))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

/// Ctrl+C, or SIGTERM from a service manager: finish open requests, then exit.
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.ok();
    };
    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(_) => std::future::pending().await,
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("Shutting down");
}

#[cfg(test)]
mod tests;
