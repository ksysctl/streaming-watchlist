//! Turns a [`Library`] into the page: unwatched titles, grouped by provider.

use std::collections::HashSet;

use crate::model::{Kind, Library, Provider, Season, Title};

#[derive(Debug)]
pub struct Report {
    pub groups: Vec<ProviderGroup>,
    /// Unwatched titles that are on none of "Mis Servicios".
    pub elsewhere: usize,
}

#[derive(Debug)]
pub struct ProviderGroup {
    pub provider: Provider,
    pub shows: Vec<Item>,
    pub movies: Vec<Item>,
}

impl ProviderGroup {
    pub fn count(&self) -> usize {
        self.shows.len() + self.movies.len()
    }
}

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub year: Option<u16>,
    pub url: Option<String>,
    /// e.g. "S2 · 4 episodes left" or "Seasons 2, 3, 4".
    pub detail: String,
    pub started: bool,
}

pub fn build(lib: &Library) -> Report {
    let mut groups: Vec<ProviderGroup> = lib
        .my_providers
        .iter()
        .map(|p| ProviderGroup {
            provider: p.clone(),
            shows: Vec::new(),
            movies: Vec::new(),
        })
        .collect();

    let mut seen_ids = HashSet::new();
    let mut elsewhere = 0;

    for title in &lib.titles {
        // The same title can be in "Mis listas" and in "Seguimiento de series".
        if !seen_ids.insert(title.id.as_str()) {
            continue;
        }
        let Some(item) = unwatched_item(title) else {
            continue;
        };

        let mut placed = false;
        for group in &mut groups {
            let offer = title
                .offers
                .iter()
                .find(|o| o.provider_id == group.provider.id && o.monetization.is_included());
            let Some(offer) = offer else { continue };
            let mut item = item.clone();
            if offer.url.is_some() {
                item.url = offer.url.clone();
            }
            match title.kind {
                Kind::Show => group.shows.push(item),
                Kind::Movie => group.movies.push(item),
            }
            placed = true;
        }
        if !placed {
            elsewhere += 1;
        }
    }

    for group in &mut groups {
        // Shows in progress first, then not started; alphabetical within each.
        group.shows.sort_by(|a, b| {
            b.started
                .cmp(&a.started)
                .then_with(|| sort_key(a).cmp(&sort_key(b)))
        });
        group.movies.sort_by_key(sort_key);
    }
    groups.retain(|g| g.count() > 0);
    groups.sort_by_key(|g| g.provider.name.to_lowercase());

    Report { groups, elsewhere }
}

fn sort_key(item: &Item) -> String {
    item.name.to_lowercase()
}

/// `None` when there is nothing left to watch.
fn unwatched_item(title: &Title) -> Option<Item> {
    let (detail, started) = match title.kind {
        Kind::Movie => {
            if title.seen {
                return None;
            }
            (String::new(), false)
        }
        Kind::Show => show_detail(&title.seasons)?,
    };
    Some(Item {
        name: title.name.clone(),
        year: title.year,
        url: title.url.clone(),
        detail,
        started,
    })
}

fn show_detail(seasons: &[Season]) -> Option<(String, bool)> {
    let mut pending: Vec<&Season> = seasons
        .iter()
        .filter(|s| s.number > 0 && s.left() > 0) // season 0 = specials
        .collect();
    if pending.is_empty() {
        return None; // "Puesto al día"
    }
    pending.sort_by_key(|s| s.number);
    let started = seasons.iter().any(|s| s.seen_episodes > 0);

    let detail = if let [only] = pending.as_slice() {
        format!("S{} · {}", only.number, episodes(only.left()))
    } else {
        let list: Vec<String> = pending
            .iter()
            .map(|s| {
                if s.seen_episodes > 0 {
                    format!("{} ({} left)", s.number, s.left())
                } else {
                    s.number.to_string()
                }
            })
            .collect();
        format!("Seasons {}", list.join(", "))
    };
    Some((detail, started))
}

fn episodes(n: u32) -> String {
    if n == 1 {
        "1 episode left".into()
    } else {
        format!("{n} episodes left")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Monetization, Offer, Origin};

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

    #[test]
    fn seen_movies_and_caught_up_shows_are_hidden() {
        let r = build(&lib(vec![
            movie("seen", true, vec![offer(8, Monetization::Flatrate)]),
            movie("unseen", false, vec![offer(8, Monetization::Flatrate)]),
            show(
                "done",
                vec![season(1, 8, 8)],
                vec![offer(8, Monetization::Flatrate)],
            ),
        ]));
        assert_eq!(r.groups.len(), 1);
        assert_eq!(r.groups[0].movies.len(), 1);
        assert_eq!(r.groups[0].movies[0].name, "unseen");
        assert!(r.groups[0].shows.is_empty());
    }

    #[test]
    fn one_season_left_shows_episode_count() {
        let r = build(&lib(vec![show(
            "s",
            vec![season(1, 8, 8), season(2, 10, 6)],
            vec![offer(8, Monetization::Flatrate)],
        )]));
        assert_eq!(r.groups[0].shows[0].detail, "S2 · 4 episodes left");
        assert!(r.groups[0].shows[0].started);
    }

    #[test]
    fn several_seasons_left_lists_them() {
        let r = build(&lib(vec![show(
            "s",
            vec![
                season(0, 3, 0),
                season(1, 8, 8),
                season(2, 10, 6),
                season(3, 10, 0),
            ],
            vec![offer(8, Monetization::Flatrate)],
        )]));
        assert_eq!(r.groups[0].shows[0].detail, "Seasons 2 (4 left), 3");
    }

    #[test]
    fn only_my_services_and_subscription_offers_count() {
        let r = build(&lib(vec![
            movie("rent-only", false, vec![offer(8, Monetization::Rent)]),
            movie(
                "other-service",
                false,
                vec![offer(999, Monetization::Flatrate)],
            ),
        ]));
        assert!(r.groups.is_empty());
        assert_eq!(r.elsewhere, 2);
    }

    #[test]
    fn title_on_two_services_appears_under_both_once() {
        let m = movie(
            "both",
            false,
            vec![
                offer(8, Monetization::Flatrate),
                offer(337, Monetization::Flatrate),
            ],
        );
        let r = build(&lib(vec![m.clone(), m]));
        assert_eq!(r.groups.len(), 2);
        assert!(r.groups.iter().all(|g| g.movies.len() == 1));
    }
}
