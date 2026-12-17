use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use super::{BoxFuture, LibrarySource};
use crate::model::Library;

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
