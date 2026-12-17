use super::*;
use axum::body::to_bytes;

fn fixture_app(path: &str) -> Arc<App> {
    Arc::new(App {
        source: Source::Fixture(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)),
        country: "CR".into(),
        cache: Cache::new(1),
    })
}

fn empty_library() -> Library {
    Library {
        my_providers: vec![],
        titles: vec![],
    }
}

async fn request(app: Arc<App>, refresh: Option<String>) -> (StatusCode, String) {
    let response = index(State(app), Query(PageQuery { refresh })).await;
    assert_eq!(
        response.headers()["content-type"],
        "text/html; charset=utf-8"
    );
    let status = response.status();
    let body = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

#[tokio::test]
async fn refresh_replaces_cached_library_for_subsequent_requests() {
    let app = fixture_app("fixtures/demo.json");
    app.cache.insert((), Arc::new(empty_library())).await;

    let (status, cached) = request(app.clone(), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(cached.contains("Nothing left to watch"));

    let (status, refreshed) = request(app.clone(), Some("1".into())).await;
    assert_eq!(status, StatusCode::OK);
    assert!(refreshed.contains("Arcane"));
    assert!(!app.cache.get(&()).await.unwrap().titles.is_empty());
    assert_eq!(request(app, None).await.1, refreshed);
}

#[tokio::test]
async fn invalid_fixture_returns_retry_page_without_caching_failure() {
    // A readable file that is deliberately not JSON.
    let app = fixture_app("Cargo.toml");
    let (status, html) = request(app.clone(), None).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(html.contains("Couldn't load your JustWatch data"));
    assert!(html.contains("parsing"));
    assert!(html.contains(r#"href="/?refresh=1">Try again</a>"#));
    assert!(app.cache.get(&()).await.is_none());
}

#[tokio::test]
async fn demo_page_groups_titles_and_shows_progress() {
    let (status, html) = request(fixture_app("fixtures/demo.json"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Demo data from a fixture file"));
    assert!(html.contains("My services · CR"));
    assert!(html.contains(r#"href="/?refresh=1">Refresh</a>"#));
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

#[test]
fn empty_account_hides_demo_banner_provider_cards_and_footer() {
    let html = IndexPage {
        report: &report::build(&empty_library()),
        country: "US",
        demo: false,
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
    }
    .render()
    .unwrap();
    assert!(html.contains(r#"<a href="https://example.com/"#));
    assert!(html.contains(r#"target="_blank" rel="noopener""#));
    assert!(html.contains("script"));
    assert!(!html.contains("<script>"));
    assert!(!html.contains(r#"" onclick=""#));
}
