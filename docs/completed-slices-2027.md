# Completed Slices: 2027

## up to date

Moved Rust from 1.92 to 1.100.1, updated and upgraded each library to its latest compatible
release, and cleared the compiler warnings and clippy lints. The blog and the sitemap now share one
function that derives the base URL from the request's host.

## 2027 data from pretalx

fosdem.org had no Pentabarf schedule for 2027, only pretalx's. A new CLI, `pretalx_to_pentabarf`,
converts pretalx's schedule to Pentabarf, and fetching the schedules runs it, so the rest of the
pipeline is unchanged. The import now accepts an event without persons, attachments, or links.
Event URLs use pretalx's own slugs, and 2027 is the current year.

## Debian Trixie

Moved the Docker images from Debian Bookworm to Trixie.

## major library upgrades

Upgraded nalgebra, tower-http, quick-xml, tiktoken-rs, xmlserde, gray_matter, axum-valid, askama,
sitemap-rs, and the OpenTelemetry crates to their latest major versions. reqwest 0.13 and
validator 0.21 wait on upstream releases.

## ready for the conference

The site is ready for FOSDEM 2027, and the code follows the rules that
[claude-dev](https://github.com/mikemoraned/claude-dev) shares.

- The timetable pages widen to fit their content when compact mode is off, with a scroll bar at
  the top as well as the bottom.
- Search engines find every page. `robots.txt` points to the sitemap, which now lists the home
  page, the blog, the timetables and the current year's rooms. Blog posts and the current year's
  events carry a date, and events take theirs from the last import that changed them, as the
  footer does. Event pages carry a canonical link.
- 2027's abstracts, which pretalx writes in markdown, render as sanitised HTML.
- `just test` needs neither 1Password nor a running server. The web app's tests build the app
  themselves, a captured embedding stands in for OpenAI, and a recipe of its own checks the
  deployed sites. The tests run under nextest.
- Each failure of a route answers with its status, in place of a page with status 200. The
  libraries return typed errors, and the workspace refuses `unwrap` and `expect` outside tests.
- Six crates moved to edition 2024. `planning` split into modules, and property tests of its
  invariants found that an event in one slot has no end. The invariant now allows that, and an
  event that fills no slot is refused, not dropped.
- Comments the rules do not keep became names, functions, or a README of the blog's post format.
- The move to Rust 1.101.0 waits for its Docker image, in a slice of its own.

## a random pick

A visitor can ask for an event picked at random from one year. `/{year}/random/` redirects to a
random event of that year, and a year with no events answers 404. The navbar's dice icon and a
link in the home page's introduction lead to the current year's pick.

- The pick is a temporary redirect to the existing event page, so it needs no JavaScript.
- [`rand`](https://github.com/rust-random/rand) makes the pick, as a new dependency of the web app.
- Crawlers stay away from the pick. `robots.txt` disallows it, and the sitemap leaves it out.

## fix/tidy the web app

The web app can now tell apart events that share a title, such as "The state of Go" in each of four
years. Unused code went, and an event's room has a type of its own.

- An event's page lists related events. It looked its own event up by title, which finds the first
  event with that title. The page of the 2027 "The state of Go" therefore listed itself as related.
  The page now looks its event up by id.
- Each embedding names its event by id. Before, an event with a repeated title loaded the
  embedding of the first event with that title. The embeddings were fetched again from OpenAI,
  with ids.
- `current_event` went, since no route set it. The nav.fosdem.org link from one room to another,
  which only `current_event` used, went with it.
- An event's room is a `RoomId`. `events.json` keeps its format, which a round-trip test checks.
- The bookmarks CSS is nested. A temporary test, built on
  [lightningcss](https://github.com/parcel-bundler/lightningcss), showed that the nested rules
  flatten to the old ones. The test and the crate went once the nesting was committed.
- Two `display: span` rules, which browsers ignore, went. Linting CSS for such errors waits for a
  slice of its own.
