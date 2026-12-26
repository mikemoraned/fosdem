# Current Slice: ready for the conference

Milestone: 2027

### Target

The site is ready for FOSDEM 2027. The timetable pages fit their content, search engines find
every page and can trust each page's date, and 2027's abstracts render as HTML. The code follows
every rule that [claude-dev](https://github.com/mikemoraned/claude-dev) shares in
`.claude/shared/rules/`.

### Tasks

#### Timetable pages

- [x] On `/2027/timetable/` and the other timetable pages, make the page as wide as possible when
  `Toggle Compact` turns compact off
- [x] Show a horizontal scroll bar at the top, as well as at the bottom, when the content is too
  wide to fit

#### The sitemap

- [x] Add a `/robots.txt` route, which 404s today, holding
  `Sitemap: https://fosdem.houseofmoran.io/sitemap.xml`
- [x] Add `<lastmod>` to blog posts, from each post's `date`
- [x] Add the missing pages. Only `/{year}/event/{id}/` and `/blog/{date}/` were listed
  - [x] `/`
  - [x] `/blog/`
  - [x] `/{year}/timetable/`, for each selectable year
  - [x] `/room/{room}/`, for the current year only, since that is all a room page shows
  - [-] `/{year}/video/{id}/`, where a video exists: nothing links to these pages, and captions
    exist only for 2024
- [x] Make an event's `<lastmod>` meaningful. It was `current_fosdem.updated_at`, the server's start
  time, so every event, 2024's included, claimed to change on each deploy or restart. Events now
  omit `<lastmod>`, since no reliable timestamp exists yet
- [x] Record a timestamp when `import_events` runs, and use it as the `<lastmod>` of the current
  year's events. The timestamp, in `import.json`, moves only when a run changes `events.json`, so
  a run that changes nothing leaves `<lastmod>` alone
- [x] Show `events_updated_at` as the footer's "Last updated" date, in place of the server's start
  time
- [x] Drop `<changefreq>` and `<priority>`. Google ignores both, Bing makes light use of them, and
  dropping them shrinks the file by about 35%
- [x] Add `<link rel="canonical">` to event pages, and canonicalise or permanently redirect the
  legacy `/event/{id}/` route, which duplicates `/2025/event/{id}/`

#### Abstracts

- [x] Treat an abstract as markdown, and convert it to HTML. Only 2027's abstracts are markdown,
  since they come from pretalx. Earlier years' come from Pentabarf as HTML already. Done in
  `pretalx_to_pentabarf`, and sanitised with `ammonia`, since abstracts render with `|safe`

#### Tooling

- [x] Read `OPENAI_API_KEY` from 1Password only in the recipes that need it, by wrapping each
  command in `op run --env-file=...`, as
  [lookout's Justfile](https://github.com/mikemoraned/geo/blob/main/apps/lookout/Justfile) does.
  The global `export` runs `op read` for every recipe, so `just test` needs 1Password and fails
  without it
- [x] Run the web app's integration tests against the app built in the test, so `just test` needs
  no separately started `webapp`. The tests call the `Router` without a port, as
  [lookout](https://github.com/mikemoraned/geo/tree/main/apps/lookout/crates/server/tests/server)'s
  server tests do
  - [x] Build the app in each test with `app_state` and `router`, and send each request through
    `tower`'s `oneshot`. A `support` module holds the `get` helper and the reply it returns, as
    lookout's `support.rs` does. The tests become `#[tokio::test]`s. Under nextest, which runs
    each test in its own process, each test loads the model files, about 40 MB
  - [x] Give each request a `Host` header of `localhost`. The sitemap, `robots.txt` and the event
    routes read it, and a request built in the test carries none
  - [x] Find the model, blog posts and assets from `CARGO_MANIFEST_DIR`, not the working
    directory. Tests run in `webapp/`, where `ServeDir::new("assets")` finds nothing. Pass the
    assets directory to `router`, as lookout's `build_app` takes its site directory. `fly`
    passes `assets`, which it resolves against its working directory, as before
  - [x] Move `/health` from `fly.rs` into `webapp::router`, so the app built in the test answers it
  - [x] Give search a stand-in for OpenAI, which needs a key. The three search tests embed their
    query through OpenAI. A stand-in that answers with a captured OpenAI embedding of the search
    term keeps the results the same as OpenAI's. `AppState` holds a concrete
    `InMemoryOpenAIQueryable`, so the stand-in replaces the step that embeds the query. In
    lookout, `ScriptedAuthStore` stands in for the passkey store in the same way. The stand-in
    answers with `webapp/tests/fixtures/embedding_of_gnome.json`, which
    `just capture_search_embedding` writes
  - [x] Keep a few checks of the deployed sites for `test_staging` and `test_prod`, as tests that
    send real requests to `TEST_BASE_URL`. A search among them checks OpenAI, which the stand-in
    replaces in `just test`. As in lookout, name them `end_to_end`, so `just test` leaves them out
    and a recipe of their own runs them

#### The shared rules

- [x] Survey the code against each rule in `.claude/shared/rules/`, and list the changes it finds
  as subtasks of the next task. `slices.md` finds nothing to change. The survey leaves three
  findings to "tidy the web app", which holds them already: `current_event`, `RoomId` and finding
  related events
- [x] Make the surveyed changes, only after the survey lands
  - [x] Give `webapp`'s routes a `thiserror` error that maps each failure to a status. Axum turns
    a `&str` error into a 200 response, so these answer 200 today:
    - [x] a missing event, in the `event` and `video` routes
    - [x] a failed search
    - [x] an unknown room, which renders an empty page. A room is unknown when no event of any
      year uses it. A room that only earlier years use still renders, since their event pages
      and timetables link to it
  - [x] Replace `Box<dyn std::error::Error>` and string errors with `thiserror` enums outside the
    binaries. This covers `shared`, `content`'s library modules, `webapp/src/router/base_url.rs`,
    `fly/src/tracing.rs` and `planning`'s `AllocationError`, which implements no `Error`. Where
    one library's error is a function's only failure, the function returns that error:
    `TempFile` returns `std::io::Error`, and `get_embedding` returns openai_dive's `APIError`
  - [x] Stop turning a failure into `None` or a default:
    - [x] the `event` route's lookup, where a failure reads as a missing event
    - [x] the `event` route's related events and canonical link, which a failure drops. A host
      that `base_url_from_host` refuses answers 400, as the sitemap, `robots.txt` and the RSS
      feed already do
    - [x] `import_events`'s reads of the previous `events.json` and `import.json`. Any failure to
      read them resets `events_updated_at`, not only a missing file
    - [x] the sitemap's `last_modified`, which drops a date outside `jiff`'s range. A date it
      cannot convert answers 500
    - [x] `pretalx_to_pentabarf`'s `person_id`, which maps a code that is not base-36 to `0`
  - [x] Turn on the clippy lints `unwrap_used`, `expect_used`, `allow_attributes` and
    `allow_attributes_without_reason` for the workspace, and clear what they flag. The integration
    tests and `test_shared` allow the first two at their root. As in lookout, the first two deny,
    the other two warn, and `clippy.toml` allows `unwrap()` and `expect()` in tests:
    - [x] about 80 `unwrap()` and `expect()` calls outside tests, about 30 of them in the two
      `fetch_video_content` binaries. Each becomes a `?`, or an `unwrap()` under an `#[expect]`
      that gives its reason. Others went away through code that cannot fail, such as
      `total_cmp`, `let … else`, a `const` the compiler checks, and paths passed as they are
    - [x] `EventParams` and `EventVideoParams`, which nothing uses. Delete them with their
      `#[allow(dead_code)]`
    - [x] the `#[allow(deprecated)]` in `fly/src/tracing.rs` and the `#[allow(async_fn_in_trait)]`
      in `shared/src/queryable.rs`. Each becomes an `#[expect]`, and the comment above the first
      becomes its reason
  - [x] Replace `Queryable`'s opaque arguments with types that name their meaning. `search` takes
    `find_related: bool`, which the search route passes as a bare `true`. `search` and
    `find_related_events` take `year_filter: Option<u32>`, which the `event` route passes as a
    bare `None`. The year filter is a `YearFilter`. Every caller asked for related events, so
    `search` now always finds them, and takes no argument for it
  - [x] Move the six crates on edition 2021 to edition 2024. The workspace's resolver moves to
    "3", edition 2024's default, which a virtual workspace sets by hand
  - [x] Move `pulldown-cmark`, which `blog` and `content` both declare, into
    `[workspace.dependencies]`
  - [x] Move the methods that build the web app's links from `shared::model` into `webapp`. These
    are `Event`'s `nav_url`, `nav_room` and `sojourner_url`, and `RoomId`'s `nav_url` and
    `nav_room`. Only templates call them, so they become askama filters
  - [x] Make `fetch_openai_embeddings --timeout` take a span such as `30s`, read by `humantime`,
    in place of a count of seconds
  - [x] Split each `--include-*-content <path>` flag, in `fly` and `fetch_openai_embeddings`, into
    an on/off switch and a path. Each switch requires its `--*-content-dir`, since the content has
    no usual directory
  - [x] Derive `Debug` on `TempFile`, `ItemsInYear` and `EventsOnDay`, which lack it. Derive the
    other common traits wherever they apply, such as `Eq` and `Hash` on `Event`, `Person`, `Link`,
    `Import` and `RoomId`. A type that holds an `f64`, such as `SearchItem`, stops at
    `PartialEq`. `TempFile` derives only `Debug`, since `commit` consumes it
  - [x] Split `planning/src/lib.rs`, at 508 lines, into modules under the 300-line limit, each
    with its own tests. `timetable` holds the types, and `allocation` holds `allocate`. Callers
    import from each module, since `lib.rs` re-exports nothing
  - [x] Test `planning`'s invariants with `proptest` properties, beside its bespoke examples.
    The properties found that an event filling one slot has a `Beginning` and no `End`. The
    invariant now requires an `End`, in a later slot, only of an event that fills several
  - [x] Run the Rust tests with `cargo nextest run` in every `Justfile` recipe that runs
    `cargo test`, and install `cargo-nextest` in `just prerequisites`. The `--skip end_to_end`
    in `just test` becomes the `default-filter` of nextest's default profile, as in lookout
  - [x] Delete the template comment "See more keys and their definitions" from the `Cargo.toml`
    of `content`, `shared` and `test_shared`
  - [x] Correct the CLI help that is wrong. `fetch_video_content` and
    `fetch_video_content_chained` call themselves "Fetch Slide Content". Four binaries describe
    `--model-dir` in terms of CSV files, and three flags read "where to to put"
  - [x] Clear or rewrite the comments that `does-it-bring-joy.md` and the Rust rules do not keep.
    Absorb each into a name, a function or a test-local `const` where one fits:
    - [x] the comments in `planning/src/lib.rs`, most of which narrate a step. Its invariant
      blocks are the likeliest to stay, as doc comments
    - [x] the comments in `blog/src/lib.rs`, most of which restate a name, such as "Load all
      posts from a directory" on `load_from_dir`
    - [x] the step comments in `webapp/src/router/timetable.rs`, `webapp/src/router/mod.rs`,
      `webapp/src/filters.rs` and `import_events`
    - [x] the TODO comments that "tidy the web app" records: `current_event` in four routes,
      related events in the `event` route, and `RoomId` in `shared/src/model.rs`
    - [x] the comments in tests that restate the assertion beside them, in `shared/src/summary.rs`
      and `webapp/tests/integration_tests.rs`. The web app's tests in `webapp/tests/server/`,
      which replace that file, carry none
    - [x] the commented-out code in `fetch_video_content`
    - [x] the module comment of `pretalx_to_pentabarf`, which gives the circumstance behind the
      binary, not its contract
    - [x] the doc comments on `pretalx_to_pentabarf`'s `markdown_to_html` and `person_id`, whose
      first line gives a reason, not the contract
  - [-] Move `rust-toolchain.toml` and the `Dockerfile`'s builder image from Rust 1.100.1 to
    1.101.0, the current stable release. Moved to the slice "Rust 1.101.0", since Docker Hub has
    no `rust:1.101.0-trixie` image yet
- [x] Run `just test` and `cargo clippy`

### Observations

- On 2026-12-24, a local server answered `/2027/event/999999/` with status 200 and the body
  "Could not find event".
- On 2026-12-24, the web app's integration tests sent their requests to the server on
  `localhost:8000`, and failed when no server ran there.
- On 2026-12-24, once each test built its own app, the 20 tests in `webapp/tests/server/` that
  need no captured embedding took 2.7 s together under `cargo test`, and peaked at 840 MB. One
  test alone took 0.7 s and 140 MB.
- On 2026-12-24, the six end-to-end checks passed against staging, after a deploy of `5d6ce42`.
