//! Which titles count as unwatched and on my services.

use super::{lib, movie, offer, season, show};
use crate::{model::Monetization, report::build};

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
    let names: Vec<_> = r.other_movies.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["other-service", "rent-only"]);
    assert!(r.other_shows.is_empty());
}

#[test]
fn unwatched_shows_off_my_services_are_listed_separately() {
    let r = build(&lib(vec![
        show(
            "not-started",
            vec![season(1, 8, 0)],
            vec![offer(999, Monetization::Flatrate)],
        ),
        show(
            "in-progress",
            vec![season(1, 8, 3)],
            vec![offer(8, Monetization::Buy)],
        ),
        show("caught-up", vec![season(1, 8, 8)], vec![]),
        movie("seen", true, vec![]),
    ]));
    assert!(r.groups.is_empty());
    assert!(r.other_movies.is_empty());
    let names: Vec<_> = r.other_shows.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(names, ["in-progress", "not-started"]);
    assert_eq!(r.other_shows[0].detail, "S1 · 5 episodes left");
}
