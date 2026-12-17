//! Where the [`Library`] comes from.
//!
//! - **Strategy**: [`LibrarySource`] is the one interface the app needs; the
//!   JustWatch client ([`crate::jw::Client`]) and [`FixtureSource`] are
//!   interchangeable implementations of it.
//! - **Proxy**: [`CachedSource`] wraps any source with the same interface and
//!   keeps its result in memory, so callers don't know caching exists.

mod cached;
mod fixture;

use std::{future::Future, pin::Pin, sync::Arc};

use anyhow::Result;

use crate::model::Library;

pub use cached::CachedSource;
pub use fixture::FixtureSource;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait LibrarySource: Send + Sync {
    fn load(&self) -> BoxFuture<'_, Result<Arc<Library>>>;

    /// Sample data rather than a real account (the page says so).
    fn is_demo(&self) -> bool {
        false
    }
}
