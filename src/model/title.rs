use serde::{Deserialize, Serialize};

use super::Offer;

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
