# Completed Slices: FOSDEM 2027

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
