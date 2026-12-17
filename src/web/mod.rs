//! The web server: routes, pages, errors and HTTP hardening.
//!
//! - `GET /` renders the report; it only reads (cached) data.
//! - `POST /refresh` drops the cache and redirects back to `/`
//!   (Post/Redirect/Get), so a reload or a link prefetch never refetches.
//! - `GET /healthz` answers without touching JustWatch.

mod error;
mod handlers;
mod pages;
mod routes;
mod state;
#[cfg(test)]
mod tests;

pub use pages::render_index;
pub use routes::router;
pub use state::AppState;
