use std::time::Duration;

/// What the client needs to know about the account (a parameter object).
pub struct Config {
    pub token: String,
    pub country: String,
    pub language: String,
    /// Short names ("nfx", "dnp", …) that replace "Mis Servicios" if set.
    pub packages_override: Vec<String>,
    /// `app-version` header value.
    pub app_version: String,
    pub connect_timeout: Duration,
    /// Per API call.
    pub timeout: Duration,
}
