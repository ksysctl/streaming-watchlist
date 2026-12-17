mod jw;
mod model;
mod report;

use std::{path::PathBuf, sync::Arc, time::Duration};

use anyhow::{Context, Result, bail};
use askama::Template;
use axum::{
    Router,
    extract::{Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::get,
};
use clap::Parser;
use moka::future::Cache;
use serde::Deserialize;

use crate::{model::Library, report::Report};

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

    #[arg(long, env = "PORT", default_value_t = 3000)]
    port: u16,

    /// Minutes to keep JustWatch data before fetching it again.
    #[arg(long, default_value_t = 30)]
    cache_minutes: u64,
}

enum Source {
    Fixture(PathBuf),
    JustWatch(jw::Client),
}

impl Source {
    async fn load(&self) -> Result<Library> {
        match self {
            Self::Fixture(path) => {
                let text = tokio::fs::read_to_string(path)
                    .await
                    .with_context(|| format!("reading {}", path.display()))?;
                serde_json::from_str(&text).with_context(|| format!("parsing {}", path.display()))
            }
            Self::JustWatch(client) => client.library().await,
        }
    }

    fn is_demo(&self) -> bool {
        matches!(self, Self::Fixture(_))
    }
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage<'a> {
    report: &'a Report,
    country: &'a str,
    demo: bool,
}

#[derive(Template)]
#[template(path = "error.html")]
struct ErrorPage<'a> {
    message: &'a str,
}

struct App {
    source: Source,
    country: String,
    cache: Cache<(), Arc<Library>>,
}

impl App {
    async fn render(&self, refresh: bool) -> Result<String> {
        if refresh {
            self.cache.invalidate(&()).await;
        }
        let lib = self
            .cache
            .try_get_with((), async { self.source.load().await.map(Arc::new) })
            .await
            .map_err(|e| anyhow::anyhow!("{e:#}"))?;
        let report = report::build(&lib);
        Ok(IndexPage {
            report: &report,
            country: &self.country,
            demo: self.source.is_demo(),
        }
        .render()?)
    }
}

#[derive(Deserialize)]
struct PageQuery {
    refresh: Option<String>,
}

async fn index(State(app): State<Arc<App>>, Query(q): Query<PageQuery>) -> Response {
    match app.render(q.refresh.is_some()).await {
        Ok(html) => Html(html).into_response(),
        Err(err) => {
            tracing::error!("{err:#}");
            let message = format!("{err:#}");
            let html = ErrorPage { message: &message }.render().unwrap_or(message);
            (StatusCode::BAD_GATEWAY, Html(html)).into_response()
        }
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

    let source = match (args.fixture, args.token) {
        (Some(path), _) => Source::Fixture(path),
        (None, Some(token)) => {
            let packages = args
                .packages
                .into_iter()
                .filter(|p| !p.trim().is_empty())
                .collect();
            let client =
                jw::Client::new(token, args.country.clone(), args.language.clone(), packages)?;
            match client.token_expires_in() {
                Some(Some(left)) => {
                    tracing::info!("JW_TOKEN expires in {} min", left.as_secs() / 60)
                }
                Some(None) => tracing::warn!("JW_TOKEN has already expired; copy a fresh one"),
                None => {}
            }
            Source::JustWatch(client)
        }
        (None, None) => bail!("Set JW_TOKEN in .env (see README), or pass --fixture <file>."),
    };

    let app = Arc::new(App {
        source,
        country: args.country,
        cache: Cache::builder()
            .time_to_live(Duration::from_secs(args.cache_minutes * 60))
            .build(),
    });

    if let Some(out) = args.static_out {
        let html = app.render(false).await?;
        tokio::fs::write(&out, html).await?;
        println!("Wrote {}", out.display());
        return Ok(());
    }

    let addr = ("127.0.0.1", args.port);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("Open http://127.0.0.1:{}", args.port);
    axum::serve(
        listener,
        Router::new().route("/", get(index)).with_state(app),
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests;
