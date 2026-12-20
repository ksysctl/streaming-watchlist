//! What the rendered page shows.

use askama::Template;
use axum::http::StatusCode;

use super::{empty_library, fixture_state, get_page};
use crate::{
    model::Library,
    report,
    web::{pages::IndexPage, render_index},
};

/// The box with the given element id.
fn section<'a>(html: &'a str, id: &str) -> &'a str {
    html.split("<section")
        .skip(1)
        .find(|s| s.contains(&format!(r#"id="{id}""#)))
        .unwrap()
        .split("</section>")
        .next()
        .unwrap()
}

#[tokio::test]
async fn demo_page_groups_titles_and_shows_progress() {
    let (status, html) = get_page(&fixture_state("fixtures/demo.json")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Demo data from a fixture file"));
    assert!(html.contains("My services · CR"));
    assert!(html.contains(r#"<form method="post" action="/refresh">"#));
    let netflix = section(&html, "provider-8");
    assert!(netflix.contains("<h3>Series</h3>"));
    assert!(!netflix.contains("<h3>Movies</h3>"));
    assert_eq!(netflix.matches("Arcane").count(), 1);
    assert!(netflix.contains(r#"class="detail started">S2 · 4 episodes left"#));
    assert_eq!(html.matches("The Batman").count(), 2);
    assert!(!html.contains("Oppenheimer"));
    let other_movies = section(&html, "other-movies");
    assert!(other_movies.contains("Past Lives"));
    assert!(!other_movies.contains("Severance"));
    let other_shows = section(&html, "other-shows");
    assert!(other_shows.contains(r#"class="detail started">S2 · 7 episodes left"#));
    assert_eq!(html.matches("Severance").count(), 1);
    assert_eq!(html.matches("Past Lives").count(), 1);
}

#[tokio::test]
async fn filters_target_each_box_in_server_and_static_pages() {
    let state = fixture_state("fixtures/demo.json");
    for live in [true, false] {
        let html = render_index(&state, live).await.unwrap();
        for (id, name) in [
            (8, "Netflix"),
            (337, "Disney Plus"),
            (1899, "Max"),
            (119, "Amazon Prime Video"),
        ] {
            assert!(html.contains(&format!(
                r#"<input type="checkbox" id="show-provider-{id}" checked> {name}"#
            )));
            assert!(html.contains(&format!(
                "main:has(#show-provider-{id}:not(:checked)) #provider-{id} {{ display: none; }}"
            )));
            assert!(section(&html, &format!("provider-{id}")).contains(name));
        }
        assert!(html.contains(r#"id="show-other-movies" checked"#));
        assert!(html.contains(r#"id="show-other-shows" checked"#));
        assert!(html.contains(r#"<button type="button" id="toggle-all""#));
    }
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
    assert!(!html.contains("<section"));
    assert!(!html.contains("ot on your services"));
    assert!(!html.contains("<input"));
    assert!(!html.contains(r#"id="toggle-all""#));
    assert!(!html.contains("<script"));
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
    assert!(!html.contains("<script>alert"));
    assert!(!html.contains(r#"" onclick=""#));
}
