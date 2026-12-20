//! The router and the headers every response carries.

use std::sync::Arc;

use axum::{
    Router,
    http::{HeaderName, HeaderValue, StatusCode, header},
    routing::{get, post},
};
use tower_http::{set_header::SetResponseHeaderLayer, timeout::TimeoutLayer, trace::TraceLayer};

use super::{
    AppState,
    handlers::{healthz, index, not_found, refresh},
};
use crate::jw;

/// SHA-256 of `static/js/filters.js` as rendered; a test fails with the new
/// value when the script changes.
const FILTERS_SCRIPT_HASH: &str = "sha256-iq76kcWuKnXIzwp4hvyGn2u5tACBbA3zsPj15zNF6YI=";

/// Inline styles, the filters script by hash, and provider logos; nothing else.
fn content_security_policy() -> String {
    format!(
        "default-src 'none'; script-src '{FILTERS_SCRIPT_HASH}'; style-src 'unsafe-inline'; img-src {}; form-action 'self'; \
         base-uri 'none'; frame-ancestors 'none'",
        jw::IMAGES
    )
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
        // Innermost, so its 504 still gets the headers below.
        .layer(TimeoutLayer::with_status_code(
            StatusCode::GATEWAY_TIMEOUT,
            request_timeout,
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CONTENT_SECURITY_POLICY,
            csp,
        ))
        .layer(header(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(header(header::X_FRAME_OPTIONS, "DENY"))
        .layer(header(header::REFERRER_POLICY, "no-referrer"))
        // The page lists personal viewing history: never store it.
        .layer(header(header::CACHE_CONTROL, "no-store"))
        .layer(TraceLayer::new_for_http())
}
