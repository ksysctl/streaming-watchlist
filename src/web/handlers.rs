use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, Redirect},
};

use super::{AppState, error::AppError, pages::render_index};

pub(super) async fn index(State(state): State<Arc<AppState>>) -> Result<Html<String>, AppError> {
    Ok(Html(render_index(&state, true).await?))
}

pub(super) async fn refresh(State(state): State<Arc<AppState>>) -> Redirect {
    state.source.invalidate().await;
    Redirect::to("/")
}

pub(super) async fn healthz() -> &'static str {
    "ok"
}

pub(super) async fn not_found() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "Not found")
}
