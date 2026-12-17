//! Startup: reads the settings, picks the library source, then serves the
//! page or writes it once (`--static`).

mod args;
mod shutdown;

use std::{net::SocketAddr, sync::Arc, time::Duration};

use anyhow::Result;
use clap::Parser;

use crate::{
    source::CachedSource,
    web::{self, AppState},
};
use args::Args;

pub async fn run() -> Result<()> {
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
        .with_graceful_shutdown(shutdown::signal())
        .await?;
    Ok(())
}
