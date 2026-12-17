//! Shared setup for the JustWatch client tests.

mod live;
mod mapping;
mod token;

use std::time::Duration;

use super::{Config, DEFAULT_APP_VERSION};

fn test_config(token: String) -> Config {
    Config {
        token,
        country: "CR".into(),
        language: "es".into(),
        packages_override: vec![],
        app_version: DEFAULT_APP_VERSION.into(),
        connect_timeout: Duration::from_secs(10),
        timeout: Duration::from_secs(30),
    }
}
