//! Security headers, health check and unknown routes.

use std::{sync::Arc, time::Duration};

use axum::http::{Method, StatusCode, header};
use base64::prelude::{BASE64_STANDARD, Engine};
use sha2::{Digest, Sha256};

use super::{fixture_state, send};
use crate::{
    model::Library,
    source::{BoxFuture, CachedSource, LibrarySource},
    web::AppState,
};

#[tokio::test]
async fn responses_carry_security_headers() {
    let state = fixture_state("fixtures/demo.json");
    for uri in ["/", "/healthz", "/missing"] {
        let (_, headers, _) = send(&state, Method::GET, uri).await;
        let csp = headers[header::CONTENT_SECURITY_POLICY].to_str().unwrap();
        assert!(csp.contains("default-src 'none'"), "{uri}: {csp}");
        assert!(csp.contains("frame-ancestors 'none'"), "{uri}: {csp}");
        assert!(
            csp.contains("img-src https://images.justwatch.com;"),
            "{uri}: {csp}"
        );
        assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff", "{uri}");
        assert_eq!(headers[header::X_FRAME_OPTIONS], "DENY", "{uri}");
        assert_eq!(headers[header::REFERRER_POLICY], "no-referrer", "{uri}");
        assert_eq!(headers[header::CACHE_CONTROL], "no-store", "{uri}");
    }
}

#[tokio::test]
async fn health_check_and_unknown_routes() {
    let state = fixture_state("does-not-exist.json");
    let (status, _, body) = send(&state, Method::GET, "/healthz").await;
    assert_eq!((status, body.as_str()), (StatusCode::OK, "ok"));
    let (status, _, _) = send(&state, Method::GET, "/missing").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// A source whose load never finishes.
struct StalledSource;

impl LibrarySource for StalledSource {
    fn load(&self) -> BoxFuture<'_, anyhow::Result<Arc<Library>>> {
        Box::pin(std::future::pending())
    }
}

#[tokio::test]
async fn gateway_timeout_carries_security_headers() {
    let state = Arc::new(AppState {
        source: CachedSource::new(Box::new(StalledSource), Duration::from_secs(60)),
        country: "CR".into(),
        request_timeout: Duration::from_millis(50),
    });
    let (status, headers, _) = send(&state, Method::GET, "/").await;
    assert_eq!(status, StatusCode::GATEWAY_TIMEOUT);
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
    assert!(headers.contains_key(header::CONTENT_SECURITY_POLICY));
}

#[tokio::test]
async fn csp_allows_only_the_rendered_filters_script() {
    let state = fixture_state("fixtures/demo.json");
    let (_, headers, html) = send(&state, Method::GET, "/").await;
    let csp = headers[header::CONTENT_SECURITY_POLICY].to_str().unwrap();
    assert_eq!(html.matches("<script").count(), 1);
    let script = html
        .split_once("<script>")
        .and_then(|(_, rest)| rest.split_once("</script>"))
        .unwrap()
        .0;
    let hash = BASE64_STANDARD.encode(Sha256::digest(script));
    assert!(
        csp.contains(&format!("script-src 'sha256-{hash}';")),
        "expected sha256-{hash} in {csp}"
    );
}
