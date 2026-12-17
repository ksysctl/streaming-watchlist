//! JustWatch client.
//!
//! JustWatch has no official public API. The website talks to
//! `https://apis.justwatch.com/graphql` with an `Authorization: Bearer <token>`
//! header; everything about your account needs that token.
//!
//! The query and field names below come from a browser capture of
//! justwatch.com (`titleListV2` for "Mis listas") and from the API's own
//! validation messages (`tvShowTracking` for "Seguimiento de series",
//! `settings.selectedPackages` for "Mis Servicios").

mod client;
mod config;
mod graphql;
mod packages;
mod queries;
#[cfg(test)]
mod tests;
mod titles;
mod token;

pub use client::Client;
pub use config::Config;

const ENDPOINT: &str = "https://apis.justwatch.com/graphql";
const SITE: &str = "https://www.justwatch.com";
/// Where provider logos come from (also allowed by the page's CSP).
pub const IMAGES: &str = "https://images.justwatch.com";
/// The justwatch.com web client version the API expects to see.
pub const DEFAULT_APP_VERSION: &str = "4.1.1-web-web";
const PAGE_SIZE: u32 = 40;
const MAX_PAGES: usize = 50;
