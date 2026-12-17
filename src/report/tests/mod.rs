//! Builders for small synthetic libraries.

mod details;
mod grouping;
mod visibility;

use crate::model::{Kind, Library, Monetization, Offer, Origin, Provider, Season, Title};

fn provider(id: u32, name: &str) -> Provider {
    Provider {
        id,
        name: name.into(),
        icon_url: None,
    }
}

fn offer(provider_id: u32, monetization: Monetization) -> Offer {
    Offer {
        provider_id,
        monetization,
        url: None,
    }
}

fn season(number: u32, total: u32, seen: u32) -> Season {
    Season {
        number,
        total_episodes: total,
        seen_episodes: seen,
    }
}

fn movie(id: &str, seen: bool, offers: Vec<Offer>) -> Title {
    Title {
        id: id.into(),
        name: id.into(),
        year: None,
        kind: Kind::Movie,
        url: None,
        origin: Origin::Watchlist,
        seen,
        seasons: vec![],
        offers,
    }
}

fn show(id: &str, seasons: Vec<Season>, offers: Vec<Offer>) -> Title {
    Title {
        kind: Kind::Show,
        seasons,
        origin: Origin::Tracking,
        ..movie(id, false, offers)
    }
}

fn lib(titles: Vec<Title>) -> Library {
    Library {
        my_providers: vec![provider(8, "Netflix"), provider(337, "Disney Plus")],
        titles,
    }
}
