# Completed Slices: FOSDEM 2026

## up to date

Moved Rust from 1.84 to 1.92, upgraded each library to its latest compatible release, and cleared
the compiler warnings and clippy lints.

## data, platform, and major upgrades

Refreshed the 2025 data, then moved to the 2026 data. Moved the Docker images to Debian Bookworm,
and added the `google-site-verification` tag for Google Search Console. Upgraded the core
libraries to their next major versions, apart from the OpenTelemetry crates.

## 2025 alongside 2026

Imported both years, found similar events across them, and kept connections to the current year.
Every link now carries its year, as in `/2025/event/6197/`, and a link without one serves the 2025
event. Search covers both years, with a filter by year. An imported bookmark whose id has no year
maps to 2025.

## a sitemap

Added `sitemap.xml`.

## fewer features, and a timetable in the nav

Removed the connections feature, along with its build steps, data, and pages. Removed now-and-next,
and `/next` redirects to the current year's timetable. The nav gained a timetable link, shown as an
icon alone on mobile. A blog post described the changes.

## video players

The bookmarks page plays the videos of its bookmarked events in page order, moving to the next
when one ends, and updates as bookmarks change. A search with any video among its results gains an
"Events" tab and a "Videos" tab, which plays them. Both pages use one video player component.
