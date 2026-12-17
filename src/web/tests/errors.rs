//! Failures while loading the library.

use axum::http::StatusCode;

use super::{fixture_state, get_page};

#[tokio::test]
async fn invalid_fixture_returns_retry_page_without_caching_failure() {
    // A readable file that is deliberately not JSON.
    let state = fixture_state("Cargo.toml");
    let (status, html) = get_page(&state).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(html.contains("Couldn't load your JustWatch data"));
    assert!(html.contains("parsing"));
    assert!(html.contains(
        r#"<form method="post" action="/refresh"><button type="submit">Try again</button></form>"#
    ));
    assert!(state.source.cache.get(&()).await.is_none());
}
