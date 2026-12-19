# Fosdem 2027 Minimal

These are todos related to bringing things up-to-date without making any major changes in architecture or how it functions.

* [x] bring up to date with latest rust / libraries
  * [x] upgrade to latest Rust stable release (`1.92` to `1.100.1`)
  * [x] update dependencies:
    * [x] for each of these, running following to confirm still working:
      ```
      cargo clean
      cargo build
      cargo test
      ``` 
    * [x] do `cargo update` on libraries
    * [x] update all libraries to latest compatible minor version
      * [x] run `cargo upgrade --compatible`
  * code tidy
    * [x] fix any compiler warnings
    * [x] apply `cargo clippy` lints
    * [x] extract a shared `base_url_from_host` used by both `webapp/src/router/blog.rs` and `webapp/src/router/sitemap.rs`, based on the `sitemap.rs` version (with host allowlist)
* [x] update data for 2027
  * this is a little more complicated this year as the data isn't available in the normal pentabarf format (yet); see https://git.fosdem.org/FOSDEM/website/issues/34. so, we're gonna put in place a workaround:
    * [x] add a small self-contained cli which can read `https://pretalx.fosdem.org/fosdem-{year}/p/schedule.json`, where year = 2027, and convert it to pentabarf format
    * [x] run `just bring_up_to_date` to ensure everything works as-is, before we change what is called
      * [x] fix: `import_events` panics when an event has no `<attachments>` element (2024 schedule now omits it for an event whose slides were removed); `persons`, `attachments` and `links` now default to empty when missing
    * [x] call this cli from `fetch_schedules` so that it acts as if it was natively written in pentabarf
    * [x] update `current_year` to `2027` and `years` to include `2027` so that `import_schedules` can be run as-is
      * [x] fix: event slugs/urls were guessed from the title in the 2026 style (mostly wrong); fosdem.org uses pretalx's own `slug` e.g. `https://fosdem.org/2027/schedule/event/fosdem-2027-11714-how-open-source-helped-save-uk-web-history/`, so use that
    * everything else *should* then work as-is
* [x] update to a newer debian release if needed (Bookworm to Trixie)
* [x] upgrade to major versions of core libraries
  - note, `[-]` means deferred as blocked upstream: `reqwest` (on `openai_dive`) and `validator` (on `axum-valid`)
  - note, previously, did not upgrade opentelemetry crates to `0.31` as didn't seem worth it right now given the hassle
  * [x] A: small upgrades
    * [x] `nalgebra` `0.34` to `0.35`
    * [x] `tower-http` `0.6` to `0.7`
    * [x] `quick-xml` `0.41` to `0.42`
    * [x] `tiktoken-rs` `0.9` to `0.12`
  * [-] B: http client
    * [-] `reqwest` `0.12` to `0.13`
      - deferred: `openai_dive` (latest `1.5.1`) is tied to `reqwest` `0.12` and `fetch_openai_embeddings` passes it a `reqwest::Client`, so upgrade once `openai_dive` supports `0.13`. Also note `0.13`'s `rustls` feature uses the OS trust store (no bundled `webpki-roots`); the runner image now installs `ca-certificates` for `opentelemetry-otlp`, which already uses `0.13`
  * [x] C: pentabarf parsing
    * [x] `xmlserde` and `xmlserde_derives` `0.12` to `0.14`
  * [x] D: blog
    * [x] `gray_matter` `0.2` to `0.3`
  * [x] E: search validation
    * [x] `axum-valid` `0.24` to `0.25`
    * [-] `validator` `0.20` to `0.21`
      - deferred: `axum-valid` (latest `0.25`) still requires `validator` `0.20`; upgrade once `axum-valid` supports `0.21`
  * [x] F: templates
    * [x] `askama` `0.14` to `0.16`
  * [x] G: sitemap
    * [x] `sitemap-rs` `0.4` to `0.7`
  * [x] H: tracing (currently on `0.22`, not `0.31`)
    * [x] `opentelemetry` `0.22` to `0.33`
    * [x] `opentelemetry_sdk` `0.22` to `0.33`
    * [x] `opentelemetry-otlp` `0.15` to `0.33`
    * [x] `opentelemetry-http` `0.11` to `0.33`
    * [x] `opentelemetry-semantic-conventions` `0.14` to `0.33`
    * [x] `tracing-opentelemetry` `0.23` to `0.34`
