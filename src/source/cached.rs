use std::{sync::Arc, time::Duration};

use anyhow::{Result, anyhow};
use moka::future::Cache;

use super::{BoxFuture, LibrarySource};
use crate::model::Library;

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
