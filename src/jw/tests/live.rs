//! Sends the real queries to JustWatch without a token. JustWatch validates a
//! query before checking auth, so "no auth" errors mean the query is still
//! valid, and anything else means their API changed.
//! Run with: cargo test -- --ignored live_queries_are_valid

use serde_json::{Value, json};

use super::test_config;
use crate::jw::{
    Client,
    packages::PackagesData,
    queries::{MY_SERVICES_QUERY, PACKAGES_QUERY, tracking_query, watchlist_query},
};

#[tokio::test]
#[ignore = "calls apis.justwatch.com"]
async fn live_queries_are_valid() {
    let client = Client::new(test_config(String::new())).unwrap();
    let vars = json!({ "first": 1, "after": null, "viewType": "CONTINUE_WATCHING" });
    for (op, q) in [
        ("GetWatchlist", watchlist_query()),
        ("GetTvShowTracking", tracking_query()),
        ("GetMyServices", MY_SERVICES_QUERY.to_owned()),
    ] {
        let err = client
            .graphql::<Value>(op, &q, vars.clone())
            .await
            .unwrap_err();
        assert!(
            err.to_string().contains("rejected the token"),
            "{op}: {err:#}"
        );
    }
    let data: PackagesData = client
        .graphql("GetPackages", PACKAGES_QUERY, json!({}))
        .await
        .unwrap();
    assert!(data.packages.iter().any(|p| p.short_name == "nfx"));
}
