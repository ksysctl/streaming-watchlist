//! The web server: routes, pages, errors and HTTP hardening.
//!
//! - `GET /` renders the report; it only reads (cached) data.
//! - `POST /refresh` drops the cache and redirects back to `/`
//!   (Post/Redirect/Get), so a reload or a link prefetch never refetches.
//! - `GET /healthz` answers without touching JustWatch.

use std::{sync::Arc, time::Duration};

use anyhow::Result;
use askama::Template;
use axum::{
    Router,
    extract::State,
    http::{HeaderName, HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use tower_http::{set_header::SetResponseHeaderLayer, timeout::TimeoutLayer, trace::TraceLayer};

use crate::{
    jw,
    report::{self, Report},
    source::{CachedSource, LibrarySource},
};

/// Inline styles only: no scripts, no third-party content but provider logos.
fn content_security_policy() -> String {
    format!(
        "default-src 'none'; style-src 'unsafe-inline'; img-src {}; form-action 'self'; \
         base-uri 'none'; frame-ancestors 'none'",
        jw::IMAGES
    )
}

pub struct AppState {
    pub source: CachedSource,
    pub country: String,
    /// Longest a request may take, including a full JustWatch reload.
    pub request_timeout: Duration,
}

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexPage<'a> {
    pub report: &'a Report,
    pub country: &'a str,
    pub demo: bool,
    /// Served by the app (show Refresh), not a static export.
    pub live: bool,
}

#[derive(Template)]
#[template(path = "error.html")]
struct ErrorPage<'a> {
    message: &'a str,
}

/// The one rendering path shared by the server and the static export.
pub async fn render_index(state: &AppState, live: bool) -> Result<String> {
    let lib = state.source.load().await?;
    let report = report::build(&lib);
    Ok(IndexPage {
        report: &report,
        country: &state.country,
        demo: state.source.is_demo(),
        live,
    }
    .render()?)
}

/// Any failure while building a page; shown as a retry page (502), since
/// the cause is almost always JustWatch or the token.
pub struct AppError(anyhow::Error);

impl<E: Into<anyhow::Error>> From<E> for AppError {
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let message = format!("{:#}", self.0);
        tracing::error!("{message}");
        let html = ErrorPage { message: &message }.render().unwrap_or(message);
        (StatusCode::BAD_GATEWAY, Html(html)).into_response()
    }
}

pub fn router(state: Arc<AppState>) -> Router {
    let header = |name: HeaderName, value: &'static str| {
        SetResponseHeaderLayer::if_not_present(name, HeaderValue::from_static(value))
    };
    let csp =
        HeaderValue::from_str(&content_security_policy()).expect("the CSP is built from constants");
    let request_timeout = state.request_timeout;
    Router::new()
        .route("/", get(index))
        .route("/refresh", post(refresh))
        .route("/healthz", get(healthz))
        .fallback(not_found)
        .with_state(state)
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CONTENT_SECURITY_POLICY,
            csp,
        ))
        .layer(header(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(header(header::X_FRAME_OPTIONS, "DENY"))
        .layer(header(header::REFERRER_POLICY, "no-referrer"))
        // The page lists personal viewing history: never store it.
        .layer(header(header::CACHE_CONTROL, "no-store"))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::GATEWAY_TIMEOUT,
            request_timeout,
        ))
        .layer(TraceLayer::new_for_http())
}

pub(crate) async fn index(State(state): State<Arc<AppState>>) -> Result<Html<String>, AppError> {
    Ok(Html(render_index(&state, true).await?))
}

pub(crate) async fn refresh(State(state): State<Arc<AppState>>) -> Redirect {
    state.source.invalidate().await;
    Redirect::to("/")
}

async fn healthz() -> &'static str {
    "ok"
}

async fn not_found() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "Not found")
}
