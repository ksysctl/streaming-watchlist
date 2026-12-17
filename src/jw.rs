//! JustWatch client.
//!
//! JustWatch has no official public API. The website talks to
//! `https://apis.justwatch.com/graphql` with an `Authorization: Bearer <token>`
//! header; everything about your account needs that token.
//!
//! The query and field names below come from a browser capture of
//! justwatch.com (`titleListV2` for "Mis listas") and from the API's own
//! validation messages (`tvShowTracking` for "Seguimiento de series",
//! `settings.selectedPackages` for "Mis Servicios").

use std::{
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, anyhow, bail};
use base64::Engine;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{
    model::{Kind, Library, Monetization, Offer, Origin, Provider, Season, Title},
    source::{BoxFuture, LibrarySource},
};

const ENDPOINT: &str = "https://apis.justwatch.com/graphql";
const SITE: &str = "https://www.justwatch.com";
/// Where provider logos come from (also allowed by the page's CSP).
pub const IMAGES: &str = "https://images.justwatch.com";
/// The justwatch.com web client version the API expects to see.
pub const DEFAULT_APP_VERSION: &str = "4.1.1-web-web";
const PAGE_SIZE: u32 = 40;
const MAX_PAGES: usize = 50;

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

pub struct Client {
    http: reqwest::Client,
    token: String,
    country: String,
    language: String,
    packages_override: Vec<String>,
    app_version: String,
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

    async fn paginate<D: DeserializeOwned>(
        &self,
        operation: &str,
        query: &str,
        variables: Value,
        connection: impl Fn(D) -> Connection,
    ) -> Result<Vec<RawTitle>> {
        let mut nodes = Vec::new();
        let mut after: Option<String> = None;
        for _ in 0..MAX_PAGES {
            let mut vars = variables.clone();
            vars["first"] = json!(PAGE_SIZE);
            vars["after"] = json!(after);
            let page = connection(self.graphql(operation, query, vars).await?);
            nodes.extend(page.edges.into_iter().filter_map(|e| e.node));
            match page.page_info {
                Some(PageInfo {
                    has_next_page: true,
                    end_cursor: Some(cursor),
                }) => after = Some(cursor),
                _ => return Ok(nodes),
            }
        }
        tracing::warn!("{operation}: stopped after {MAX_PAGES} pages");
        Ok(nodes)
    }

    /// One GraphQL call; returns `data` deserialized, or the server's errors.
    async fn graphql<T: DeserializeOwned>(
        &self,
        operation: &str,
        query: &str,
        mut variables: Value,
    ) -> Result<T> {
        variables["country"] = json!(self.country);
        variables["language"] = json!(self.language);
        let mut req = self
            .http
            .post(ENDPOINT)
            .header("app-version", &self.app_version);
        if !self.token.is_empty() {
            req = req.bearer_auth(&self.token);
        }
        let resp = req
            .json(&json!({
                "operationName": operation,
                "query": query,
                "variables": variables,
            }))
            .send()
            .await
            .with_context(|| format!("{operation}: request failed"))?;

        let status = resp.status();
        if status == reqwest::StatusCode::UNAUTHORIZED {
            bail!("{operation}: {}", expired_message());
        }
        let body: Value = resp
            .json()
            .await
            .with_context(|| format!("{operation}: HTTP {status}, response was not JSON"))?;
        if let Some(errors) = body
            .get("errors")
            .and_then(Value::as_array)
            .filter(|e| !e.is_empty())
        {
            let auth = errors.iter().any(|e| {
                e.pointer("/extensions/code")
                    .and_then(Value::as_str)
                    .is_some_and(|c| c.contains("AUTH") || c.contains("UNAUTHENTICATED"))
            });
            if auth {
                bail!("{operation}: {}", expired_message());
            }
            let messages: Vec<&str> = errors
                .iter()
                .filter_map(|e| e.get("message")?.as_str())
                .collect();
            bail!(
                "{operation}: JustWatch returned errors: {}",
                messages.join("; ")
            );
        }
        let data = body
            .get("data")
            .cloned()
            .filter(|d| !d.is_null())
            .ok_or_else(|| anyhow!("{operation}: HTTP {status}, no data in response"))?;
        serde_json::from_value(data).with_context(|| format!("{operation}: unexpected data shape"))
    }
}

impl LibrarySource for Client {
    fn load(&self) -> BoxFuture<'_, Result<Arc<Library>>> {
        Box::pin(async { self.library().await.map(Arc::new) })
    }
}

fn expired_message() -> &'static str {
    "JustWatch rejected the token (missing or expired). Copy a fresh one into JW_TOKEN \
     (see README → Getting the token), then press Refresh."
}

// ---------------------------------------------------------------- queries

const MY_SERVICES_QUERY: &str = r#"
query GetMyServices($country: Country!) {
  settings {
    selectedPackages(country: $country, platform: WEB) {
      packageId clearName shortName icon
    }
  }
}"#;

const PACKAGES_QUERY: &str = r#"
query GetPackages($country: Country!) {
  packages(country: $country, platform: WEB) {
    packageId clearName shortName icon
  }
}"#;

/// Fields read from every title, movie or show.
const COMMON_FIELDS: &str = r#"
    id
    content(country: $country, language: $language) { title fullPath originalReleaseYear }
    offers(country: $country, platform: WEB) {
      monetizationType standardWebURL
      package { packageId }
    }"#;

const MOVIE_FIELDS: &str = "seenlistEntry { createdAt }";

const SHOW_FIELDS: &str = r#"
    seasons {
      totalEpisodeCount
      content(country: $country, language: $language) { seasonNumber }
      seenState(country: $country) { seenEpisodeCount releasedEpisodeCount }
    }"#;

/// "Mis listas" → Watchlist (titleListV2, as justwatch.com calls it).
fn watchlist_query() -> String {
    format!(
        r#"
query GetWatchlist($country: Country!, $language: Language!, $first: Int!, $after: String) {{
  titleListV2(
    country: $country
    titleListType: WATCHLIST
    sortBy: LAST_ADDED
    sortRandomSeed: 0
    first: $first
    after: $after
    filter: {{ includeTitlesWithoutUrl: true }}
  ) {{
    pageInfo {{ endCursor hasNextPage }}
    edges {{ node {{
      __typename
      ... on Movie {{ {COMMON_FIELDS} {MOVIE_FIELDS} }}
      ... on Show {{ {COMMON_FIELDS} {SHOW_FIELDS} }}
    }} }}
  }}
}}"#
    )
}

/// "Seguimiento de series": viewType is CONTINUE_WATCHING, NOT_STARTED or CAUGHT_UP.
fn tracking_query() -> String {
    format!(
        r#"
query GetTvShowTracking($country: Country!, $language: Language!, $viewType: TvShowTrackingType!, $first: Int!, $after: String) {{
  tvShowTracking(country: $country, viewType: $viewType, first: $first, after: $after) {{
    pageInfo {{ endCursor hasNextPage }}
    edges {{ node {{
      __typename
      ... on Show {{ {COMMON_FIELDS} {SHOW_FIELDS} }}
    }} }}
  }}
}}"#
    )
}

// ---------------------------------------------------------------- responses

#[derive(Deserialize)]
struct SettingsData {
    settings: Settings,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    selected_packages: Vec<RawPackage>,
}

#[derive(Deserialize)]
struct PackagesData {
    packages: Vec<RawPackage>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPackage {
    package_id: u32,
    clear_name: String,
    short_name: String,
    icon: Option<String>,
}

/// Adapts JustWatch's package shape to the app's [`Provider`].
impl From<RawPackage> for Provider {
    fn from(p: RawPackage) -> Self {
        Self {
            id: p.package_id,
            name: p.clear_name,
            icon_url: p.icon.map(|i| {
                format!(
                    "{IMAGES}{}",
                    i.replace("{profile}", "s100").replace("{format}", "png")
                )
            }),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WatchlistData {
    title_list_v2: Connection,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrackingData {
    tv_show_tracking: Connection,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Connection {
    page_info: Option<PageInfo>,
    #[serde(default)]
    edges: Vec<Edge>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    end_cursor: Option<String>,
    has_next_page: bool,
}

#[derive(Deserialize)]
struct Edge {
    node: Option<RawTitle>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTitle {
    #[serde(rename = "__typename")]
    typename: String,
    id: String,
    content: RawContent,
    #[serde(default)]
    offers: Vec<RawOffer>,
    /// Movies: present when marked as seen.
    #[serde(default)]
    seenlist_entry: Option<Value>,
    /// Shows.
    #[serde(default)]
    seasons: Vec<RawSeason>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawContent {
    title: String,
    full_path: Option<String>,
    original_release_year: Option<u16>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawOffer {
    monetization_type: Monetization,
    #[serde(rename = "standardWebURL")]
    standard_web_url: Option<String>,
    package: RawOfferPackage,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawOfferPackage {
    package_id: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSeason {
    total_episode_count: Option<u32>,
    content: RawSeasonContent,
    seen_state: Option<RawSeenState>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSeasonContent {
    season_number: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawSeenState {
    seen_episode_count: u32,
    released_episode_count: Option<u32>,
}

impl RawTitle {
    fn into_title(self, origin: Origin) -> Title {
        let kind = if self.typename == "Movie" {
            Kind::Movie
        } else {
            Kind::Show
        };
        let seasons = self
            .seasons
            .into_iter()
            .map(|s| {
                let seen = s.seen_state.as_ref().map_or(0, |st| st.seen_episode_count);
                // Count only released episodes when JustWatch says how many there are,
                // so a season that hasn't aired yet isn't listed as "not watched".
                let total = s
                    .seen_state
                    .and_then(|st| st.released_episode_count)
                    .or(s.total_episode_count)
                    .unwrap_or(0);
                Season {
                    number: s.content.season_number,
                    total_episodes: total,
                    seen_episodes: seen,
                }
            })
            .collect();
        Title {
            id: self.id,
            name: self.content.title,
            year: self.content.original_release_year,
            kind,
            url: self.content.full_path.map(|p| format!("{SITE}{p}")),
            origin,
            seen: self.seenlist_entry.is_some_and(|v| !v.is_null()),
            seasons,
            offers: self
                .offers
                .into_iter()
                .map(|o| Offer {
                    provider_id: o.package.package_id,
                    monetization: o.monetization_type,
                    url: o.standard_web_url,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn test_config(token: String) -> Config {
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

    #[test]
    fn maps_a_show_with_unreleased_season() {
        let raw: RawTitle = serde_json::from_value(json!({
            "__typename": "Show",
            "id": "ts1",
            "content": { "title": "X", "fullPath": "/cr/serie/x", "originalReleaseYear": 2020 },
            "offers": [{ "monetizationType": "FLATRATE", "standardWebURL": "https://n/x",
                         "package": { "packageId": 8 } }],
            "seasons": [
                { "totalEpisodeCount": 8, "content": { "seasonNumber": 1 },
                  "seenState": { "seenEpisodeCount": 8, "releasedEpisodeCount": 8 } },
                { "totalEpisodeCount": 8, "content": { "seasonNumber": 2 },
                  "seenState": { "seenEpisodeCount": 0, "releasedEpisodeCount": 0 } },
                { "totalEpisodeCount": 6, "content": { "seasonNumber": 3 }, "seenState": null }
            ]
        }))
        .unwrap();
        let t = raw.into_title(Origin::Tracking);
        assert_eq!(t.kind, Kind::Show);
        assert_eq!(
            t.url.as_deref(),
            Some("https://www.justwatch.com/cr/serie/x")
        );
        let totals: Vec<_> = t
            .seasons
            .iter()
            .map(|s| (s.number, s.total_episodes))
            .collect();
        assert_eq!(totals, [(1, 8), (2, 0), (3, 6)]);
    }

    #[test]
    fn maps_a_seen_movie() {
        let raw: RawTitle = serde_json::from_value(json!({
            "__typename": "Movie", "id": "tm1",
            "content": { "title": "M", "fullPath": null, "originalReleaseYear": null },
            "offers": [], "seenlistEntry": { "createdAt": "2024-01-01" }
        }))
        .unwrap();
        let t = raw.into_title(Origin::Watchlist);
        assert!(t.seen && t.kind == Kind::Movie);
    }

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
}

/// Sends the real queries to JustWatch without a token. JustWatch validates a
/// query before checking auth, so "no auth" errors mean the query is still
/// valid, and anything else means their API changed.
/// Run with: cargo test -- --ignored live_queries_are_valid
#[cfg(test)]
mod live {
    use super::*;

    #[tokio::test]
    #[ignore = "calls apis.justwatch.com"]
    async fn live_queries_are_valid() {
        let client = Client::new(tests::test_config(String::new())).unwrap();
        let vars = json!({ "first": 1, "after": null, "viewType": "CONTINUE_WATCHING" });
        for (op, q) in [
            ("GetWatchlist", watchlist_query()),
            ("GetTvShowTracking", tracking_query()),
            ("GetMyServices", MY_SERVICES_QUERY.to_owned()),
        ] {
            let err = client
                .graphql::<Value>(op, &q, vars.clone())
                .await
                .unwrap_err();
            assert!(
                err.to_string().contains("rejected the token"),
                "{op}: {err:#}"
            );
        }
        let data: PackagesData = client
            .graphql("GetPackages", PACKAGES_QUERY, json!({}))
            .await
            .unwrap();
        assert!(data.packages.iter().any(|p| p.short_name == "nfx"));
    }
}
