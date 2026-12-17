//! Command-line flags and environment settings.

use std::{
    net::{IpAddr, Ipv4Addr},
    path::PathBuf,
    time::Duration,
};

use anyhow::{Result, bail};
use clap::Parser;

use crate::{
    jw,
    source::{FixtureSource, LibrarySource},
};

/// What I haven't watched yet on my JustWatch services, grouped by provider.
#[derive(Parser)]
pub(super) struct Args {
    /// JustWatch session token (copied from the browser while logged in).
    #[arg(long, env = "JW_TOKEN", hide_env_values = true)]
    token: Option<String>,

    #[arg(long, env = "JW_COUNTRY", default_value = "CR")]
    pub(super) country: String,

    #[arg(long, env = "JW_LANGUAGE", default_value = "es")]
    language: String,

    /// Use these services (JustWatch short names, e.g. nfx,dnp,prv) instead of
    /// the ones selected in "Mis Servicios".
    #[arg(long, env = "JW_PACKAGES", value_delimiter = ',')]
    packages: Vec<String>,

    /// Read the library from a JSON file instead of JustWatch.
    #[arg(long)]
    fixture: Option<PathBuf>,

    /// Write the page to this file and exit, instead of serving it.
    #[arg(long = "static", value_name = "OUT.html")]
    pub(super) static_out: Option<PathBuf>,

    /// Address to listen on. Anything but localhost exposes your viewing
    /// history to the network. Read from `JW_HOST`, not the generic `HOST`
    /// many shells export, so only an explicit setting widens it.
    #[arg(long, env = "JW_HOST", default_value_t = IpAddr::V4(Ipv4Addr::LOCALHOST))]
    pub(super) host: IpAddr,

    #[arg(long, env = "PORT", default_value_t = 3000)]
    pub(super) port: u16,

    /// Minutes to keep JustWatch data before fetching it again.
    #[arg(long, env = "JW_CACHE_MINUTES", default_value_t = 30)]
    pub(super) cache_minutes: u64,

    /// Longest a page request may take, including a full JustWatch reload.
    #[arg(long, env = "REQUEST_TIMEOUT_SECS", default_value_t = 120)]
    pub(super) request_timeout_secs: u64,

    /// Seconds to wait for a connection to JustWatch.
    #[arg(long, env = "JW_CONNECT_TIMEOUT_SECS", default_value_t = 10)]
    jw_connect_timeout_secs: u64,

    /// Seconds one JustWatch API call may take.
    #[arg(long, env = "JW_TIMEOUT_SECS", default_value_t = 30)]
    jw_timeout_secs: u64,

    /// `app-version` header sent to JustWatch; change it if JustWatch starts
    /// rejecting this client's version.
    #[arg(long, env = "JW_APP_VERSION", default_value = jw::DEFAULT_APP_VERSION)]
    jw_app_version: String,
}

impl Args {
    /// Factory: picks the library source from the arguments, so nothing
    /// downstream needs to know which one it got.
    pub(super) fn source(&self) -> Result<Box<dyn LibrarySource>> {
        if let Some(path) = &self.fixture {
            return Ok(Box::new(FixtureSource::new(path.clone())));
        }
        let Some(token) = self.token.clone() else {
            bail!("Set JW_TOKEN in .env (see README), or pass --fixture <file>.");
        };
        let client = jw::Client::new(jw::Config {
            token,
            country: self.country.clone(),
            language: self.language.clone(),
            packages_override: self.packages.clone(),
            app_version: self.jw_app_version.clone(),
            connect_timeout: Duration::from_secs(self.jw_connect_timeout_secs),
            timeout: Duration::from_secs(self.jw_timeout_secs),
        })?;
        match client.token_expires_in() {
            Some(Some(left)) => tracing::info!("JW_TOKEN expires in {} min", left.as_secs() / 60),
            Some(None) => tracing::warn!("JW_TOKEN has already expired; copy a fresh one"),
            None => {}
        }
        Ok(Box::new(client))
    }
}
