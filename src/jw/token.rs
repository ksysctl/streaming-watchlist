//! Reading the session token's expiry.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use serde_json::Value;

use super::Client;

impl Client {
    /// When the token stops working, if it says so (JWT `exp` claim).
    pub fn token_expires_in(&self) -> Option<Option<Duration>> {
        let payload = self.token.split('.').nth(1)?;
        let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(payload.trim_end_matches('='))
            .ok()?;
        let exp = serde_json::from_slice::<Value>(&bytes)
            .ok()?
            .get("exp")?
            .as_u64()?;
        let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
        Some(exp.checked_sub(now).map(Duration::from_secs))
    }
}
