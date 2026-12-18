//! What the rendered page shows.

use askama::Template;
use axum::http::StatusCode;

use super::{empty_library, fixture_state, get_page};
use crate::{
    model::Library,
    report,
    web::{pages::IndexPage, render_index},
};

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
    let other_movies = html
        .split("</section>")
        .find(|s| s.contains("Movies not on your services"))
        .unwrap();
    assert!(other_movies.contains("Past Lives"));
    assert!(!other_movies.contains("Severance"));
    let other_shows = html
        .split("</section>")
        .find(|s| s.contains("Series not on your services"))
        .unwrap();
    assert!(other_shows.contains(r#"class="detail started">S2 · 7 episodes left"#));
    assert_eq!(html.matches("Severance").count(), 1);
    assert_eq!(html.matches("Past Lives").count(), 1);
}

#[tokio::test]
async fn static_export_has_no_refresh_form() {
    let html = render_index(&fixture_state("fixtures/demo.json"), false)
        .await
        .unwrap();
    assert!(html.contains("Arcane"));
    assert!(!html.contains("<form"));
}

#[test]
fn empty_account_hides_demo_banner_and_all_cards() {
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
    assert!(!html.contains("not on your services"));
}

#[test]
fn linked_title_escapes_markup_and_quotes_in_attributes() {
    let mut library: Library = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fixtures/demo.json"
    )))
    .unwrap();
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
