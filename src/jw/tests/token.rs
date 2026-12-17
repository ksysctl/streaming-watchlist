//! Reading the JWT `exp` claim.

use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use serde_json::{Value, json};

use super::test_config;
use crate::jw::Client;

#[test]
fn reads_token_expiry() {
    let b64 = |v: Value| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(v.to_string());
    let token = |exp: u64| {
        format!(
            "{}.{}.sig",
            b64(json!({"alg":"none"})),
            b64(json!({"exp": exp}))
        )
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let client = |t: String| Client::new(test_config(t)).unwrap();
    assert!(matches!(
        client(token(now + 600)).token_expires_in(),
        Some(Some(_))
    ));
    assert!(matches!(
        client(token(now - 10)).token_expires_in(),
        Some(None)
    ));
    assert!(client("opaque".into()).token_expires_in().is_none());
}
