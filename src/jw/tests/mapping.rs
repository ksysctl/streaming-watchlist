//! JustWatch title responses → the app's [`Title`](crate::model::Title).

use serde_json::json;

use crate::{
    jw::titles::RawTitle,
    model::{Kind, Origin},
};

#[test]
fn maps_a_show_with_unreleased_season() {
    let raw: RawTitle = serde_json::from_value(json!({
        "__typename": "Show",
        "id": "ts1",
        "content": { "title": "X", "fullPath": "/cr/serie/x", "originalReleaseYear": 2020 },
        "offers": [{ "monetizationType": "FLATRATE", "standardWebURL": "https://n/x",
                     "package": { "packageId": 8 } }],
        "seasons": [
            { "totalEpisodeCount": 8, "content": { "seasonNumber": 1 },
              "seenState": { "seenEpisodeCount": 8, "releasedEpisodeCount": 8 } },
            { "totalEpisodeCount": 8, "content": { "seasonNumber": 2 },
              "seenState": { "seenEpisodeCount": 0, "releasedEpisodeCount": 0 } },
            { "totalEpisodeCount": 6, "content": { "seasonNumber": 3 }, "seenState": null }
        ]
    }))
    .unwrap();
    let t = raw.into_title(Origin::Tracking);
    assert_eq!(t.kind, Kind::Show);
    assert_eq!(
        t.url.as_deref(),
        Some("https://www.justwatch.com/cr/serie/x")
    );
    let totals: Vec<_> = t
        .seasons
        .iter()
        .map(|s| (s.number, s.total_episodes))
        .collect();
    assert_eq!(totals, [(1, 8), (2, 0), (3, 6)]);
}

#[test]
fn maps_a_seen_movie() {
    let raw: RawTitle = serde_json::from_value(json!({
        "__typename": "Movie", "id": "tm1",
        "content": { "title": "M", "fullPath": null, "originalReleaseYear": null },
        "offers": [], "seenlistEntry": { "createdAt": "2024-01-01" }
    }))
    .unwrap();
    let t = raw.into_title(Origin::Watchlist);
    assert!(t.seen && t.kind == Kind::Movie);
}
