//! The episode and season text shown next to a show.

use super::{lib, offer, season, show};
use crate::{model::Monetization, report::build};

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
