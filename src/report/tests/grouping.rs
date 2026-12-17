//! How titles are placed under providers.

use super::{lib, movie, offer};
use crate::{model::Monetization, report::build};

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
