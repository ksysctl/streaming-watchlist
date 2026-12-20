# streaming-watchlist

One page showing what you haven't watched yet on **your JustWatch services**
("Mis Servicios"), grouped by provider:

- **Movies** from "Mis listas" not marked as seen.
- **Series** from "Mis listas" *and* "Seguimiento de series" that still have
  episodes left. If one season is left, you see how many episodes; if several
  are left, you see which seasons. Series that are "Puesto al día" are hidden.

![Main view: unwatched titles grouped by provider](docs/screenshot.png)

Only subscription or free offers count. Unwatched titles you can only rent or
buy, or that aren't on any of your services, are listed in two separate boxes
at the end: **Movies not on your services** and **Series not on your services**.

Everything is shown by default. Untick a provider, or either of those two
boxes, at the top of the page to hide it. This also works in the static export.
The choice isn't saved: **Refresh** can reset it.

Rust, one binary, no database: `axum` + `askama` + `reqwest`. The data is kept
in memory for 30 minutes; use **Refresh** on the page to reload it.

| Route | What it does |
|---|---|
| `GET /` | The page, from cached data |
| `POST /refresh` | Drops the cache and redirects to `/` (what **Refresh** sends) |
| `GET /healthz` | Returns `ok` without contacting JustWatch |

Every response is sent with `Cache-Control: no-store` and a strict
Content-Security-Policy (the only script allowed is the filters' **All** button,
by hash). Ctrl+C or SIGTERM lets open requests finish before the server exits. Set `RUST_LOG=streaming_watchlist=info,tower_http=debug`
to log each request.

## Try the demo

Install a current stable Rust toolchain with Cargo and Rust 2024 support.
From the repository root, run the sample library without a JustWatch account.

```sh
cargo run --locked -- --fixture fixtures/demo.json
```

Open <http://127.0.0.1:3000>. Press Ctrl+C to stop the server.

## Use your JustWatch account

Create a local configuration file if you don't already have one.

```sh
cp -n .env.example .env
```

Set `JW_TOKEN` as described below, then run `cargo run --release`.
The server listens on localhost. To save a snapshot instead, run
`cargo run --release -- --static out.html`. This overwrites the output file
and exits. Keep snapshots private if they contain your viewing history.

### Getting the token

This app uses the JustWatch website's GraphQL endpoint and your browser
session. Treat the token like a password. Keep it out of commits and logs.

1. Log in at <https://www.justwatch.com/cr>, open DevTools → **Network**, and
   filter by `graphql`.
2. Click any request → **Headers** → **Request Headers** → `authorization`.
   Copy the value without the `Bearer ` prefix (the prefix is also accepted).
3. Paste it into `.env` as `JW_TOKEN=...`.

When the token includes an expiry time, the app reports it at startup.
If it expires, replace `JW_TOKEN` in `.env` and restart the server.
**Refresh** reloads the library using the current session.

## Configuration

Command-line flags override environment variables. Existing environment
variables take precedence over values in `.env`.

| Flag | Environment | Default or behavior |
|---|---|---|
| `--token` | `JW_TOKEN` | Required for live data. Prefer `.env` to keep the token out of shell history. |
| `--country` | `JW_COUNTRY` | `CR` |
| `--language` | `JW_LANGUAGE` | `es` |
| `--packages` | `JW_PACKAGES` | Uses “Mis Servicios” unless given short names such as `nfx,dnp,prv` |
| `--host` | `JW_HOST` | `127.0.0.1`. Any other address exposes your viewing history to the network. |
| `--port` | `PORT` | `3000` |
| `--cache-minutes` | `JW_CACHE_MINUTES` | `30` |
| `--request-timeout-secs` | `REQUEST_TIMEOUT_SECS` | `120`. Longest a page request may take, including a full reload. |
| `--jw-connect-timeout-secs` | `JW_CONNECT_TIMEOUT_SECS` | `10` |
| `--jw-timeout-secs` | `JW_TIMEOUT_SECS` | `30`, per JustWatch API call |
| `--jw-app-version` | `JW_APP_VERSION` | `4.1.1-web-web`. Change it if JustWatch starts rejecting this client's version. |
| `--fixture` | — | Loads a local JSON library even if a token is set |
| `--static` | — | Writes HTML to the given path and exits |

Logging uses `RUST_LOG` (default `streaming_watchlist=info`).

## What it asks JustWatch

| Data | GraphQL |
|---|---|
| Mis Servicios | `settings.selectedPackages` (or `JW_PACKAGES=nfx,dnp,...` to choose them yourself) |
| Mis listas | `titleListV2(titleListType: WATCHLIST)` |
| Seguimiento de series | `tvShowTracking(viewType: CONTINUE_WATCHING / NOT_STARTED)`; `CAUGHT_UP` is skipped |
| Seen state | `Movie.seenlistEntry`, `Season.seenState { seenEpisodeCount releasedEpisodeCount }` |

Episodes that haven't aired yet aren't counted as "left".

## Development

Run the local checks and render the demo page.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo run --locked -- --fixture fixtures/demo.json --static out-demo.html
```

Open `out-demo.html` to inspect the result. The optional query validation
test contacts JustWatch without a session token.

```sh
cargo test -- --ignored live_queries_are_valid
```

## Layout

Each module is a folder under `src/`, with its unit tests in a `tests/`
subfolder next to the code they cover.

| Path | Role |
|---|---|
| `src/main.rs` | Entry point only: declares the modules and calls `app::run` |
| `src/app/` | `args.rs` (CLI and choosing the source, Factory), `mod.rs` (static export or server), `shutdown.rs` (graceful shutdown) |
| `src/model/` | Normalized data (`Library`, `Title`, `Offer`, `Provider`), also the `--fixture` JSON format |
| `src/report/` | What counts as unwatched (`item.rs`) and grouping by provider (`groups.rs`) |
| `src/source/` | `LibrarySource` (Strategy): `fixture.rs`, and `cached.rs` with `CachedSource` (Proxy), which caches either |
| `src/jw/` | JustWatch GraphQL client: `client.rs` (account calls), `graphql.rs` (requests, paging), `queries.rs`, `token.rs`, and `packages.rs`/`titles.rs`, which adapt responses to `model` |
| `src/web/` | `routes.rs` (router, security headers), `handlers.rs`, `pages.rs` (shared page rendering), `error.rs`, `state.rs` |
| `src/*/tests/` | Unit tests per module; `src/web/tests/` sends HTTP requests through the router |
| `static/` | The page: `templates/` (HTML), and the `css/` and `js/` built into it |
