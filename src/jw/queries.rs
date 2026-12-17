//! The GraphQL documents sent to JustWatch.

pub(super) const MY_SERVICES_QUERY: &str = r#"
query GetMyServices($country: Country!) {
  settings {
    selectedPackages(country: $country, platform: WEB) {
      packageId clearName shortName icon
    }
  }
}"#;

pub(super) const PACKAGES_QUERY: &str = r#"
query GetPackages($country: Country!) {
  packages(country: $country, platform: WEB) {
    packageId clearName shortName icon
  }
}"#;

/// Fields read from every title, movie or show.
const COMMON_FIELDS: &str = r#"
    id
    content(country: $country, language: $language) { title fullPath originalReleaseYear }
    offers(country: $country, platform: WEB) {
      monetizationType standardWebURL
      package { packageId }
    }"#;

const MOVIE_FIELDS: &str = "seenlistEntry { createdAt }";

const SHOW_FIELDS: &str = r#"
    seasons {
      totalEpisodeCount
      content(country: $country, language: $language) { seasonNumber }
      seenState(country: $country) { seenEpisodeCount releasedEpisodeCount }
    }"#;

/// "Mis listas" → Watchlist (titleListV2, as justwatch.com calls it).
pub(super) fn watchlist_query() -> String {
    format!(
        r#"
query GetWatchlist($country: Country!, $language: Language!, $first: Int!, $after: String) {{
  titleListV2(
    country: $country
    titleListType: WATCHLIST
    sortBy: LAST_ADDED
    sortRandomSeed: 0
    first: $first
    after: $after
    filter: {{ includeTitlesWithoutUrl: true }}
  ) {{
    pageInfo {{ endCursor hasNextPage }}
    edges {{ node {{
      __typename
      ... on Movie {{ {COMMON_FIELDS} {MOVIE_FIELDS} }}
      ... on Show {{ {COMMON_FIELDS} {SHOW_FIELDS} }}
    }} }}
  }}
}}"#
    )
}

/// "Seguimiento de series": viewType is CONTINUE_WATCHING, NOT_STARTED or CAUGHT_UP.
pub(super) fn tracking_query() -> String {
    format!(
        r#"
query GetTvShowTracking($country: Country!, $language: Language!, $viewType: TvShowTrackingType!, $first: Int!, $after: String) {{
  tvShowTracking(country: $country, viewType: $viewType, first: $first, after: $after) {{
    pageInfo {{ endCursor hasNextPage }}
    edges {{ node {{
      __typename
      ... on Show {{ {COMMON_FIELDS} {SHOW_FIELDS} }}
    }} }}
  }}
}}"#
    )
}
