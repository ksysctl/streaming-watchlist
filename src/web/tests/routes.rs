//! Security headers, health check and unknown routes.

use axum::http::{Method, StatusCode, header};

use super::{fixture_state, send};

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
