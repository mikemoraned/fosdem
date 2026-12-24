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

- [ ] Read `OPENAI_API_KEY` from 1Password only in the recipes that need it, by wrapping each
  command in `op run --env-file=...`, as
  [lookout's Justfile](https://github.com/mikemoraned/geo/blob/main/apps/lookout/Justfile) does.
  The global `export` runs `op read` for every recipe, so `just test` needs 1Password and fails
  without it

#### The shared rules

- [ ] Survey the code against each rule in `.claude/shared/rules/`, and list the changes it finds
  as subtasks of the next task
- [ ] Make the surveyed changes, only after the survey lands
- [ ] Run `just test` and `cargo clippy`
