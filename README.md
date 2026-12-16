# streaming-watchlist

One page showing what you haven't watched yet on **your JustWatch services**
("Mis Servicios"), grouped by provider:

- **Movies** from "Mis listas" not marked as seen.
- **Series** from "Mis listas" *and* "Seguimiento de series" that still have
  episodes left. If one season is left, you see how many episodes; if several
  are left, you see which seasons. Series that are "Puesto al día" are hidden.

Only subscription or free offers count. A title you can only rent or buy, or
that isn't on any of your services, is left out (the footer says how many).

Rust, one binary, no database: `axum` + `askama` + `reqwest`. The data is kept
in memory for 30 minutes; use **Refresh** on the page to reload it.

## Run

```sh
cargo run -- --fixture fixtures/demo.json         # demo data, no account needed
cp .env.example .env                              # then fill in JW_TOKEN
cargo run --release                               # http://127.0.0.1:3000
cargo run --release -- --static out.html          # write one HTML file and exit
```

Options: `--country` (default `CR`), `--language` (`es`), `--packages`,
`--port` (`3000`), `--cache-minutes` (`30`). Each one can also be set in `.env`.

## Getting the token

JustWatch has no official API. This app sends the same GraphQL requests
justwatch.com does, using your session token:

1. Log in at <https://www.justwatch.com/cr>, open DevTools → **Network**, and
   filter by `graphql`.
2. Click any request → **Headers** → **Request Headers** → `authorization`.
   Copy the value without the `Bearer ` prefix (the prefix is also accepted).
3. Paste it into `.env` as `JW_TOKEN=...`.

Exporting a HAR doesn't work for this: Chrome's export removes the
`authorization` header. The token expires; at startup the app logs how many
minutes are left. When it expires, the page says so: copy a new one and
press Refresh.

## What it asks JustWatch

| Data | GraphQL |
|---|---|
| Mis Servicios | `settings.selectedPackages` (or `JW_PACKAGES=nfx,dnp,...` to choose them yourself) |
| Mis listas | `titleListV2(titleListType: WATCHLIST)` |
| Seguimiento de series | `tvShowTracking(viewType: CONTINUE_WATCHING / NOT_STARTED)`; `CAUGHT_UP` is skipped |
| Seen state | `Movie.seenlistEntry`, `Season.seenState { seenEpisodeCount releasedEpisodeCount }` |

Episodes that haven't aired yet aren't counted as "left". If JustWatch changes
its API, this checks the queries are still valid without a token:

```sh
cargo test -- --ignored live_queries_are_valid
```

## Layout

| File | Role |
|---|---|
| `src/model.rs` | Normalized data (`Library`), also the `--fixture` JSON format |
| `src/report.rs` | What counts as unwatched, and grouping by provider (unit-tested) |
| `src/jw.rs` | JustWatch GraphQL client |
| `src/main.rs` | CLI, cache, web server, static export |
| `templates/` | The page |
