//! Which unwatched titles go under which of "Mis Servicios", and in what order.

use std::collections::HashSet;

use super::item::{Item, unwatched_item};
use crate::model::{Kind, Library, Provider};

#[derive(Debug)]
pub struct Report {
    pub groups: Vec<ProviderGroup>,
    /// Unwatched movies that are on none of "Mis Servicios".
    pub other_movies: Vec<Item>,
    /// Unwatched shows that are on none of "Mis Servicios".
    pub other_shows: Vec<Item>,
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
    let mut other_movies = Vec::new();
    let mut other_shows = Vec::new();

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
            match title.kind {
                Kind::Show => other_shows.push(item),
                Kind::Movie => other_movies.push(item),
            }
        }
    }

    for group in &mut groups {
        sort_shows(&mut group.shows);
        group.movies.sort_by_key(sort_key);
    }
    groups.retain(|g| g.count() > 0);
    groups.sort_by_key(|g| g.provider.name.to_lowercase());
    sort_shows(&mut other_shows);
    other_movies.sort_by_key(sort_key);

    Report {
        groups,
        other_movies,
        other_shows,
    }
}

/// Shows in progress first, then not started; alphabetical within each.
fn sort_shows(shows: &mut [Item]) {
    shows.sort_by(|a, b| {
        b.started
            .cmp(&a.started)
            .then_with(|| sort_key(a).cmp(&sort_key(b)))
    });
}

fn sort_key(item: &Item) -> String {
    item.name.to_lowercase()
}
