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
    assert_eq!(r.elsewhere, 2);
}
