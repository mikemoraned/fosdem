# Current Slice: a random pick

Milestone: 2027

### Target

An "I'm feeling lucky" or "spin the wheel" choice that picks an event at random.

### Decisions

Decisions taken before starting, as each changes what gets built. Confirmed 2026-12-27.

- **The pick is a server redirect.** `/{year}/random/` answers `307 Temporary Redirect` to the
  page of an event picked at random, `/{year}/event/{event_in_year_id}/`. The event page exists
  already, the redirect needs no JavaScript, and an integration test can follow it. A page that
  animates a wheel needs a new template and JavaScript for the same outcome.
- **The pick comes from one year, named in the path.** `/{year}/random/` follows the form of
  `/{year}/timetable/`. A year with no events answers `404 Not Found`. A single `/random/` over
  every year mixes past and current conferences, and a `?year=` query adds a second way to name a
  year.
- **The navbar and the homepage link to the current year's pick.** `layout.html` gets a dice icon
  beside Timetable and Search, and `index.html` gets a link in its introduction. Both use
  `current_fosdem.year`.
- **[`rand`](https://github.com/rust-random/rand) makes the pick.** The rust-random project
  governs it, and `Cargo.lock` already holds it as a transitive dependency.
- **Crawlers never follow the pick.** The sitemap leaves `/{year}/random/` out, and `robots.txt`
  disallows `/*/random/`, a wildcard that [RFC 9309](https://www.rfc-editor.org/rfc/rfc9309)
  defines. Each crawl of the route lands on a different event, and the sitemap already lists
  every event page.
- **A test of the year filter repeats the pick.** 20 picks from `/2026/random/` each redirect
  into 2026. 2026 holds 1,079 of the test data's 4,106 events, so 20 picks with no filter all
  land in 2026 with a probability near 10⁻¹². A seeded generator gives one fixed pick, which the
  filter's absence can leave unchanged.
- **Each group writes its tests first, and commits only once they pass.** A test written first
  fails for the reason the group sets out to fix. A commit never holds a failing test, so the
  tests and the code that passes them land together.

#### Rejected / deferred

- A spinning wheel page. It comes back as a slice of its own if the redirect proves too abrupt.
- A pick over all years, or over the visitor's bookmarks. Either comes back as a second route
  beside `/{year}/random/`.

### Tasks

#### The route

- [x] Add `webapp/tests/server/random.rs`: the route answers `307`, its `Location` is an event
  path of that year, and that path answers `200`
- [x] Test there that a year with no events answers `404`
- [x] Add a test to `webapp/tests/end_to_end.rs` that follows `/2026/random/` to a `200`
- [x] Add `rand` 0.10 to `webapp/Cargo.toml`, the newer of the two versions in `Cargo.lock`
- [x] Add `webapp/src/router/random.rs`, with a handler that picks from
  `Queryable::load_all_events` filtered to the year, as `timetable::timetable` filters
- [x] Add `RouteError::NoEventsInYear(u32)` in `webapp/src/router/error.rs`, mapped to `404`
- [x] Register `/{year}/random/` in `webapp/src/router/mod.rs`
- [x] Commit, once the route's tests pass
- [x] Build the redirect's path from the picked event's `EventId`, and test that 20 picks from
  `/2026/random/` all land in 2026

#### Hidden from crawlers

- [x] Test in `webapp/tests/server/sitemap.rs` that `robots.txt` disallows `/*/random/`
- [x] Test there that the sitemap holds no `/random/` URL
- [x] Add `Disallow: /*/random/` in `webapp/src/router/robots.rs`
- [x] Commit, once these tests pass

#### The links

- [x] Test in `webapp/tests/server/pages.rs` that the homepage links to `/2027/random/`. A
  second test checks the navbar's link, on `/blog/`
- [x] Add the dice link to the navbar in `webapp/templates/layout.html`
- [x] Add the link to the introduction in `webapp/templates/index.html`
- [x] Commit, once the test passes

#### Wrap-up

- [x] Run `just test`
- [x] Run `just test_webapp`
