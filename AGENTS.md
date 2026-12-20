# Working on streaming-watchlist

These instructions apply throughout the repository. Read the [README](README.md)
for setup and expected watchlist behavior.

## Understand the change

Trace the relevant path before editing. Both the JustWatch client and JSON
fixtures produce a `Library`. The server and static export share the same
report and templates.

State assumptions that affect visible behavior. If a request could mean
either changing which titles qualify or changing how they appear, resolve
that distinction before editing. Use existing tests and examples first.

## Keep the solution simple

- Map JustWatch responses in `src/jw/` (`titles.rs`, `packages.rs`). Keep the
  shared data format in `src/model/` compatible with `fixtures/demo.json`.
- Put filtering, episode counts and provider grouping in `src/report/`.
  Use the Askama templates in `static/templates/` for presentation.
- Add new data sources as `LibrarySource` implementations in `src/source/`;
  caching lives in `CachedSource` (`cached.rs`), not in callers.
- Keep routes, HTTP headers and error pages in `src/web/`. Both output
  modes render through `web::render_index`; reuse it.
- Keep CLI parsing, source selection and output modes in `src/app/`;
  `src/main.rs` only declares modules and calls `app::run`.
- State-changing requests use POST and redirect (`/refresh`); `GET` routes
  only read.
- Each module is a folder with a `mod.rs` that declares its files and
  re-exports what other modules use. Unit tests go in that module's `tests/`
  subfolder.
- Add dependencies or abstractions only when the task needs them.

## Keep the diff focused

Follow the surrounding Rust and template conventions. Preserve unrelated
edits and remove unused code introduced by your change. When changing CLI
options, check the README and update `.env.example` for new environment settings.

Use synthetic data for tests. Keep session tokens, HAR files, private
fixtures and personal exports out of logs, patches and commits.

## Verify the result

For multi-step work, identify the observable outcome and how to check it.
For a bug, reproduce it with a focused test before fixing it.

- Run `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo test --locked` for Rust changes (CI runs the same).
- For rendering changes, run
  `cargo run --locked -- --fixture fixtures/demo.json --static out-demo.html`
  and inspect the affected content. For server behavior, omit `--static out-demo.html`
  and check the relevant route locally.
- For GraphQL changes, test response mapping locally. The optional
  `cargo test -- --ignored live_queries_are_valid` contacts JustWatch
  without account credentials.

Review the diff against the request. Report which checks passed and any
behavior that remains unverified.
