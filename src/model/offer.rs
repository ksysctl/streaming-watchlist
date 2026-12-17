use serde::{Deserialize, Serialize};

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
