//! Where the [`Library`] comes from.
//!
//! - **Strategy**: [`LibrarySource`] is the one interface the app needs; the
//!   JustWatch client ([`crate::jw::Client`]) and [`FixtureSource`] are
//!   interchangeable implementations of it.
//! - **Proxy**: [`CachedSource`] wraps any source with the same interface and
//!   keeps its result in memory, so callers don't know caching exists.

use std::{future::Future, path::PathBuf, pin::Pin, sync::Arc, time::Duration};

use anyhow::{Context, Result, anyhow};
use moka::future::Cache;

use crate::model::Library;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait LibrarySource: Send + Sync {
    fn load(&self) -> BoxFuture<'_, Result<Arc<Library>>>;

    /// Sample data rather than a real account (the page says so).
    fn is_demo(&self) -> bool {
        false
    }
}

/// A `Library` saved as JSON (`--fixture`).
pub struct FixtureSource {
    path: PathBuf,
}

impl FixtureSource {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

impl LibrarySource for FixtureSource {
    fn load(&self) -> BoxFuture<'_, Result<Arc<Library>>> {
        Box::pin(async {
            let path = self.path.display();
            let text = tokio::fs::read_to_string(&self.path)
                .await
                .with_context(|| format!("reading {path}"))?;
            let lib = serde_json::from_str(&text).with_context(|| format!("parsing {path}"))?;
            Ok(Arc::new(lib))
        })
    }

    fn is_demo(&self) -> bool {
        true
    }
}

/// Caches another source's library for a fixed time. Concurrent requests
/// share one load, and a failed load is not cached.
pub struct CachedSource {
    inner: Box<dyn LibrarySource>,
    pub(crate) cache: Cache<(), Arc<Library>>,
}

impl CachedSource {
    pub fn new(inner: Box<dyn LibrarySource>, ttl: Duration) -> Self {
        Self {
            inner,
            cache: Cache::builder().time_to_live(ttl).max_capacity(1).build(),
        }
    }

    /// Drops the cached library so the next `load` fetches it again.
    pub async fn invalidate(&self) {
        self.cache.invalidate(&()).await;
    }
}

impl LibrarySource for CachedSource {
    fn load(&self) -> BoxFuture<'_, Result<Arc<Library>>> {
        Box::pin(async {
            self.cache
                .try_get_with((), self.inner.load())
                .await
                .map_err(|e| anyhow!("{e:#}"))
        })
    }

    fn is_demo(&self) -> bool {
        self.inner.is_demo()
    }
}
