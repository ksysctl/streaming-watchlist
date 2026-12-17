//! One row of the page: a title with something left to watch, and the
//! "S2 · 4 episodes left" text for shows.

use crate::model::{Kind, Season, Title};

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub year: Option<u16>,
    pub url: Option<String>,
    /// e.g. "S2 · 4 episodes left" or "Seasons 2, 3, 4".
    pub detail: String,
    pub started: bool,
}

/// `None` when there is nothing left to watch.
pub(super) fn unwatched_item(title: &Title) -> Option<Item> {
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
