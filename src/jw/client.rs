//! The account-level calls: "Mis Servicios", "Mis listas" and "Seguimiento de series".

use std::sync::Arc;

use anyhow::{Result, bail};
use serde_json::json;

use super::{
    Config,
    graphql::expired_message,
    packages::{PackagesData, RawPackage, SettingsData},
    queries::{MY_SERVICES_QUERY, PACKAGES_QUERY, tracking_query, watchlist_query},
    titles::{TrackingData, WatchlistData},
};
use crate::{
    model::{Library, Origin, Provider, Title},
    source::{BoxFuture, LibrarySource},
};

pub struct Client {
    pub(super) http: reqwest::Client,
    pub(super) token: String,
    pub(super) country: String,
    pub(super) language: String,
    pub(super) packages_override: Vec<String>,
    pub(super) app_version: String,
}

impl Client {
    pub fn new(config: Config) -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent(concat!("streaming-watchlist/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(config.connect_timeout)
            .timeout(config.timeout)
            .build()?;
        let token = config
            .token
            .trim()
            .trim_start_matches("Bearer ")
            .trim()
            .to_owned();
        let packages_override = config
            .packages_override
            .into_iter()
            .map(|p| p.trim().to_owned())
            .filter(|p| !p.is_empty())
            .collect();
        Ok(Self {
            http,
            token,
            country: config.country,
            language: config.language,
            packages_override,
            app_version: config.app_version,
        })
    }

    /// Everything the page needs, in one go.
    pub async fn library(&self) -> Result<Library> {
        if let Some(None) = self.token_expires_in() {
            bail!("{}", expired_message());
        }
        let (my_providers, watchlist, started, not_started) = tokio::try_join!(
            self.my_providers(),
            self.watchlist(),
            self.tracked_shows("CONTINUE_WATCHING"),
            self.tracked_shows("NOT_STARTED"),
        )?;
        // "Puesto al día" (CAUGHT_UP) has nothing to watch, so it isn't fetched.
        let mut titles = watchlist;
        titles.extend(started);
        titles.extend(not_started); // duplicates are dropped in report::build
        Ok(Library {
            my_providers,
            titles,
        })
    }

    /// "Mis Servicios", or the packages from `JW_PACKAGES` if set.
    async fn my_providers(&self) -> Result<Vec<Provider>> {
        let packages = if self.packages_override.is_empty() {
            let data: SettingsData = self
                .graphql("GetMyServices", MY_SERVICES_QUERY, json!({}))
                .await?;
            data.settings.selected_packages
        } else {
            let data: PackagesData = self
                .graphql("GetPackages", PACKAGES_QUERY, json!({}))
                .await?;
            let wanted = &self.packages_override;
            let found: Vec<RawPackage> = data
                .packages
                .into_iter()
                .filter(|p| wanted.iter().any(|w| w.eq_ignore_ascii_case(&p.short_name)))
                .collect();
            if found.len() < wanted.len() {
                tracing::warn!(
                    "JW_PACKAGES: only {} of {} short names exist in {}",
                    found.len(),
                    wanted.len(),
                    self.country
                );
            }
            found
        };
        if packages.is_empty() {
            bail!(
                "JustWatch returned no services for {}. Select them under \"Mis Servicios\" \
                 on justwatch.com, or set JW_PACKAGES (e.g. nfx,dnp,prv).",
                self.country
            );
        }
        Ok(packages.into_iter().map(Provider::from).collect())
    }

    /// "Mis listas" → Watchlist: movies and shows.
    async fn watchlist(&self) -> Result<Vec<Title>> {
        let nodes = self
            .paginate(
                "GetWatchlist",
                &watchlist_query(),
                json!({}),
                |d: WatchlistData| d.title_list_v2,
            )
            .await?;
        Ok(nodes
            .into_iter()
            .map(|n| n.into_title(Origin::Watchlist))
            .collect())
    }

    /// One filter of "Seguimiento de series"; includes shows not in the watchlist.
    async fn tracked_shows(&self, view_type: &str) -> Result<Vec<Title>> {
        let nodes = self
            .paginate(
                "GetTvShowTracking",
                &tracking_query(),
                json!({ "viewType": view_type }),
                |d: TrackingData| d.tv_show_tracking,
            )
            .await?;
        Ok(nodes
            .into_iter()
            .map(|n| n.into_title(Origin::Tracking))
            .collect())
    }
}

impl LibrarySource for Client {
    fn load(&self) -> BoxFuture<'_, Result<Arc<Library>>> {
        Box::pin(async { self.library().await.map(Arc::new) })
    }
}
