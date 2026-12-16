//! Normalized data the app works with, independent of JustWatch's API shape.
//!
//! `jw.rs` maps JustWatch responses into a [`Library`]; `report.rs` turns a
//! [`Library`] into what the page shows. A `Library` can also be loaded from a
//! JSON file (`--fixture`), which is how the page is developed and tested
//! without a token.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Library {
    /// "Mis Servicios": the only providers the page shows.
    pub my_providers: Vec<Provider>,
    pub titles: Vec<Title>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Movie,
    Show,
}

/// Where the title came from. A title found in both places is kept once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// "Mis listas" → Watchlist.
    Watchlist,
    /// "Seguimiento de series" (continue watching / not started / up to date).
    Tracking,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Title {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub year: Option<u16>,
    pub kind: Kind,
    #[serde(default)]
    pub url: Option<String>,
    pub origin: Origin,
    /// Movies only: marked as seen.
    #[serde(default)]
    pub seen: bool,
    /// Shows only.
    #[serde(default)]
    pub seasons: Vec<Season>,
    pub offers: Vec<Offer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Season {
    pub number: u32,
    pub total_episodes: u32,
    pub seen_episodes: u32,
}

impl Season {
    pub fn left(&self) -> u32 {
        self.total_episodes.saturating_sub(self.seen_episodes)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Offer {
    pub provider_id: u32,
    pub monetization: Monetization,
    #[serde(default)]
    pub url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Monetization {
    Flatrate,
    Free,
    Ads,
    Rent,
    Buy,
    #[serde(other)]
    Other,
}

impl Monetization {
    /// Included in a subscription (or free): what "Mis Servicios" means.
    pub fn is_included(self) -> bool {
        matches!(self, Self::Flatrate | Self::Free | Self::Ads)
    }
}
