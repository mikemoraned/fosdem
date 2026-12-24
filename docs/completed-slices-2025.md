# Completed Slices: FOSDEM 2025

## up to date, and repeatable

Moved Rust from 1.75 to 1.82, declared each dependency by minor version only, and upgraded each to
its latest compatible release with `cargo upgrade --compatible`. `DEVELOPMENT.md` and a `Justfile`
now cover importing the schedule, indexing, generating the visualisation, and running the site
locally. Republished to fly.io staging and production, each with its own OpenAI key.

## the 2025 schedule

Imported and indexed the FOSDEM 2025 schedule.

## Bulma 1.0

Moved Bulma from 0.9.4 to 1.0.2, and added subresource integrity attributes to Bulma and Font
Awesome.

## bookmarks without a backend

Bookmarks work offline and need no accounts. Each event card carries its bookmark state as `data-`
attributes, which a [TinyBase](https://tinybase.org) store persists and keeps in step across browser
tabs. A `/bookmarks` page lists the bookmarked events, and the router now has one module per route.
Bookmarks move between devices by copying an export from one and pasting it into another, which
merges the two sets rather than syncing them.

## a page per event

Each event has a detail page listing its related events, and search results and connections link
to it.

## weekend tweaks

Sorted the bookmarks page by start time, and added a bookmarks filter to "Next". A new room page
breaks events down by room, has the same filter, and is linked from each event. Brought the
schedule up to date and re-indexed it.

## design tweaks

Fixed the Sojourner links, which now take an event's `guid` rather than its `id`. Every `details`
element starts closed, and JavaScript opens it on larger screens.
