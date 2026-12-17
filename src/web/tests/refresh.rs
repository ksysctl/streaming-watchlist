//! `POST /refresh` drops the cache; nothing else does.

use std::sync::Arc;

use axum::http::{Method, StatusCode, header};

use super::{empty_library, fixture_state, get_page, send};

#[tokio::test]
async fn refresh_replaces_cached_library_for_subsequent_requests() {
    let state = fixture_state("fixtures/demo.json");
    state
        .source
        .cache
        .insert((), Arc::new(empty_library()))
        .await;

    let (status, cached) = get_page(&state).await;
    assert_eq!(status, StatusCode::OK);
    assert!(cached.contains("Nothing left to watch"));

    let (status, headers, _) = send(&state, Method::POST, "/refresh").await;
    assert_eq!(status, StatusCode::SEE_OTHER);
    assert_eq!(headers[header::LOCATION], "/");

    let (status, refreshed) = get_page(&state).await;
    assert_eq!(status, StatusCode::OK);
    assert!(refreshed.contains("Arcane"));
    assert!(!state.source.cache.get(&()).await.unwrap().titles.is_empty());
    assert_eq!(get_page(&state).await.1, refreshed);
}

#[tokio::test]
async fn refresh_is_not_triggered_by_get() {
    let state = fixture_state("fixtures/demo.json");
    state
        .source
        .cache
        .insert((), Arc::new(empty_library()))
        .await;
    let (status, _, _) = send(&state, Method::GET, "/refresh").await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    let (_, _, html) = send(&state, Method::GET, "/?refresh=1").await;
    assert!(html.contains("Nothing left to watch"));
}
