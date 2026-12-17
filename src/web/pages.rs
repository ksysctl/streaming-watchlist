//! The Askama pages and the one path that renders the report.

use anyhow::Result;
use askama::Template;

use super::AppState;
use crate::{
    report::{self, Report},
    source::LibrarySource,
};

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexPage<'a> {
    pub report: &'a Report,
    pub country: &'a str,
    pub demo: bool,
    /// Served by the app (show Refresh), not a static export.
    pub live: bool,
}

#[derive(Template)]
#[template(path = "error.html")]
pub(super) struct ErrorPage<'a> {
    pub(super) message: &'a str,
}

/// The one rendering path shared by the server and the static export.
pub async fn render_index(state: &AppState, live: bool) -> Result<String> {
    let lib = state.source.load().await?;
    let report = report::build(&lib);
    Ok(IndexPage {
        report: &report,
        country: &state.country,
        demo: state.source.is_demo(),
        live,
    }
    .render()?)
}
