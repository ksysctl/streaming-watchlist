//! Requests against the real router, backed by fixture files.

mod errors;
mod pages;
mod refresh;
mod routes;

use std::{path::PathBuf, sync::Arc, time::Duration};

use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header},
};
use tower::ServiceExt;

use super::{AppState, router};
use crate::{
    model::Library,
    source::{CachedSource, FixtureSource},
};

fn fixture_state(path: &str) -> Arc<AppState> {
    let fixture = FixtureSource::new(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path));
    Arc::new(AppState {
        source: CachedSource::new(Box::new(fixture), Duration::from_secs(60)),
        country: "CR".into(),
        request_timeout: Duration::from_secs(120),
    })
}

fn empty_library() -> Library {
    Library {
        my_providers: vec![],
        titles: vec![],
    }
}

async fn send(
    state: &Arc<AppState>,
    method: Method,
    uri: &str,
) -> (StatusCode, header::HeaderMap, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let response = router(state.clone()).oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    (status, headers, String::from_utf8(body.to_vec()).unwrap())
}

async fn get_page(state: &Arc<AppState>) -> (StatusCode, String) {
    let (status, headers, body) = send(state, Method::GET, "/").await;
    assert_eq!(headers[header::CONTENT_TYPE], "text/html; charset=utf-8");
    (status, body)
}
