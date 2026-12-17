//! JustWatch's title list responses, and their mapping to [`Title`].

use serde::Deserialize;
use serde_json::Value;

use super::SITE;
use crate::model::{Kind, Monetization, Offer, Origin, Season, Title};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WatchlistData {
    pub(super) title_list_v2: Connection,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct TrackingData {
    pub(super) tv_show_tracking: Connection,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Connection {
    pub(super) page_info: Option<PageInfo>,
    #[serde(default)]
    pub(super) edges: Vec<Edge>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PageInfo {
    pub(super) end_cursor: Option<String>,
    pub(super) has_next_page: bool,
}

#[derive(Deserialize)]
pub(super) struct Edge {
    pub(super) node: Option<RawTitle>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawTitle {
    #[serde(rename = "__typename")]
    pub(super) typename: String,
    pub(super) id: String,
    pub(super) content: RawContent,
    #[serde(default)]
    pub(super) offers: Vec<RawOffer>,
    /// Movies: present when marked as seen.
    #[serde(default)]
    pub(super) seenlist_entry: Option<Value>,
    /// Shows.
    #[serde(default)]
    pub(super) seasons: Vec<RawSeason>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawContent {
    pub(super) title: String,
    pub(super) full_path: Option<String>,
    pub(super) original_release_year: Option<u16>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawOffer {
    pub(super) monetization_type: Monetization,
    #[serde(rename = "standardWebURL")]
    pub(super) standard_web_url: Option<String>,
    pub(super) package: RawOfferPackage,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawOfferPackage {
    pub(super) package_id: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawSeason {
    pub(super) total_episode_count: Option<u32>,
    pub(super) content: RawSeasonContent,
    pub(super) seen_state: Option<RawSeenState>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawSeasonContent {
    pub(super) season_number: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawSeenState {
    pub(super) seen_episode_count: u32,
    pub(super) released_episode_count: Option<u32>,
}

impl RawTitle {
    pub(super) fn into_title(self, origin: Origin) -> Title {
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
