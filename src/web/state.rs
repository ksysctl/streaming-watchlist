use std::time::Duration;

use crate::source::CachedSource;

pub struct AppState {
    pub source: CachedSource,
    pub country: String,
    /// Longest a request may take, including a full JustWatch reload.
    pub request_timeout: Duration,
}
