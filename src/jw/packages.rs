//! JustWatch's package (service) responses, and their mapping to [`Provider`].

use serde::Deserialize;

use super::IMAGES;
use crate::model::Provider;

#[derive(Deserialize)]
pub(super) struct SettingsData {
    pub(super) settings: Settings,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Settings {
    pub(super) selected_packages: Vec<RawPackage>,
}

#[derive(Deserialize)]
pub(super) struct PackagesData {
    pub(super) packages: Vec<RawPackage>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct RawPackage {
    pub(super) package_id: u32,
    pub(super) clear_name: String,
    pub(super) short_name: String,
    pub(super) icon: Option<String>,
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
