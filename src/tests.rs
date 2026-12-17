use super::*;
use askama::Template;
use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header},
};
use tower::ServiceExt;

use crate::{model::Library, web::IndexPage};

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
    let response = web::router(state.clone()).oneshot(request).await.unwrap();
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

#[tokio::test]
async fn demo_page_groups_titles_and_shows_progress() {
    let (status, html) = get_page(&fixture_state("fixtures/demo.json")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Demo data from a fixture file"));
    assert!(html.contains("My services · CR"));
    assert!(html.contains(r#"<form method="post" action="/refresh">"#));
    let netflix = html
        .split("</section>")
        .find(|s| s.contains("Netflix"))
        .unwrap();
    assert!(netflix.contains("<h3>Series</h3>"));
    assert!(!netflix.contains("<h3>Movies</h3>"));
    assert_eq!(netflix.matches("Arcane").count(), 1);
    assert!(netflix.contains(r#"class="detail started">S2 · 4 episodes left"#));
    assert_eq!(html.matches("The Batman").count(), 2);
    assert!(!html.contains("Oppenheimer"));
    assert!(!html.contains("Severance"));
    assert!(html.contains("<footer>1 unwatched title"));
}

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

#[tokio::test]
async fn static_export_has_no_refresh_form() {
    let html = web::render_index(&fixture_state("fixtures/demo.json"), false)
        .await
        .unwrap();
    assert!(html.contains("Arcane"));
    assert!(!html.contains("<form"));
}

#[test]
fn empty_account_hides_demo_banner_provider_cards_and_footer() {
    let html = IndexPage {
        report: &report::build(&empty_library()),
        country: "US",
        demo: false,
        live: true,
    }
    .render()
    .unwrap();
    assert!(html.contains("My services · US"));
    assert!(html.contains("Nothing left to watch"));
    assert!(!html.contains("Demo data"));
    assert!(!html.contains("<section>"));
    assert!(!html.contains("<footer>"));
}

#[test]
fn linked_title_escapes_markup_and_quotes_in_attributes() {
    let mut library: Library = serde_json::from_str(include_str!("../fixtures/demo.json")).unwrap();
    let title = library
        .titles
        .iter_mut()
        .find(|t| t.name == "The Bear")
        .unwrap();
    title.name = "<script>alert(1)</script>".into();
    title.url = Some(r#"https://example.com/" onclick="alert(1)"#.into());
    let html = IndexPage {
        report: &report::build(&library),
        country: "CR",
        demo: false,
        live: true,
    }
    .render()
    .unwrap();
    assert!(html.contains(r#"<a href="https://example.com/"#));
    assert!(html.contains(r#"target="_blank" rel="noopener""#));
    assert!(html.contains("script"));
    assert!(!html.contains("<script>"));
    assert!(!html.contains(r#"" onclick=""#));
}
