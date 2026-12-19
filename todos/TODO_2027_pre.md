# Fosdem 2027 Pre-conference

These are todos related to things to do before the actual conference.

* niggles:
  * on `/2027/timetable/`, and other timetable pages:
    * [x] make the page go as wide as possible when `Toggle Compact` is toggled away from compact
    * [x] always have a horizontal scroll bar at top, as well at bottom, when content is too wide to fit
* improvements:
  * optimise sitemap.xml
    * [ ] make event `<lastmod>` meaningful: it's currently `current_fosdem.updated_at`, which is set to server `started_at` (`webapp/src/router/mod.rs`), so every event (even 2024) claims to change on each deploy/restart, and search engines learn to ignore it
      * options: omit `<lastmod>` for past years and use real data-import time for current year, or derive from a timestamp stored with the data (e.g. when `events.json` was last written)
    * [ ] add `<lastmod>` to blog posts, from the post's `date`
    * [ ] add missing pages; currently only `/{year}/event/{id}/` and `/blog/{date}/` are listed:
      * [ ] `/`
      * [ ] `/blog/`
      * [ ] `/{year}/timetable/` for each selectable year
      * [ ] `/room/{room}/`
      * [ ] `/{year}/video/{id}/`, where a video exists
    * [ ] add a `/robots.txt` route (currently 404s) containing `Sitemap: https://fosdem.houseofmoran.io/sitemap.xml`
    * [ ] (optional) drop `<changefreq>` and `<priority>`: Google ignores both, and removing them shrinks the file ~35% (Bing still makes light use of them)
    * [ ] (related, page-level) add `<link rel="canonical">` to event pages, and canonicalise or permanently redirect the legacy `/event/{id}/` route, which duplicates `/2025/event/{id}/`
* ideas:
  * "I'm feeling lucky" / "Spin the wheel": add a random choice
* ...
