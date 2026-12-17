use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

use super::pages::ErrorPage;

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
