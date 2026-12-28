# Next Slices

# Milestone: 2027

## Target

The site serves FOSDEM 2027. It holds the 2027 schedule, runs on current libraries, and is ready
for the weekend of the conference.

## Slice: make a local-first bookmarks system that works across device and across site

### Target

It would be really nice to have an extension that works in Safari and Chrome (Safari at least) which allows events to be bookmarked on the main fosdem site, and then see them in my site. Additionally, finally having a system that works across devices would be good. This still should be local first, but will need a generic sync backend that supports catch-up of devices, and also authentication/security, that is at least as strong enough to stop people accidentally reading each others bookmarks.

### Straw Man

There are likely quite a few options out there, and so first step of doing this is a survey of the different pieces, and what handles each:
1. A local library that works nicely as current one does, across different tabs, and integrates easily with standard HTML
2. An authentication / authorisation system that follows the local-first ethos and doesn't re-impose centralisation. For my contexts, having to do registration/proof via a short-code (for example) to establish key-sharing or similar is sufficient, and doesn't need a traditional centralised auth system.
3. Supporting propagation of state across devices, ideally supporting local-only transports like bluetooth or similar. The latter is probably still quite hard in a browser context because bluetooth is still likely blocked as a transport. However, some forwards-compatibility would be nice, but not essential. The key thing it needs to do is reliably allow propagation of state updates without needing private access to the actual contents.
4. Supporting catch-up of devices. This is similar to 3, but includes persisting current state of a collection (e.g. each year of FOSDEM bookmarks would be a collection) and re-sharing it new devices. Again, it shouldn't be able to inspect the actual contents. If it can also retain history of changes, that's also a nice-to-have.

I don't have a strong requirement for this to be written in Rust, but I have a bias towards robust languages which are provably correct.

## Slice: Rust 1.101.0

### Target

`rust-toolchain.toml` and the `Dockerfile`'s builder image move from Rust 1.100.1 to 1.101.0,
the stable release of 2026-12-22. On 2026-12-26, Docker Hub had no `rust:1.101.0-trixie` image.
The builder copies `rust-toolchain.toml` into the image, so the two move together.

# Unassigned

## Slice: catch CSS errors ahead of time and automatically

### Target

I'd had `display: span` as an invalid definition for a while, without noticing it. I'd like to avoid things like that.

### Straw Man

Pick one of the options in <docs/research/2026-12-28-css-linting.md>

## Slice: switch to LanceDB for event and embedding storage

### Target

We have a bunch of home-grown ways to store embeddings and events which we'd be better replacing with something more off-the-shelf and designed for this use-case. [LanceDB](https://www.lancedb.com) is one such choice we should try.

We should leverage this to make computing summaries easier and nicer e.g. the data blog post should be able to more easily calculate counts, and also show diffs i.e. which events / rooms / whatever actually changed in each data update.

### Straw Man

This is also an opportunity to get rid of the other cruft, like the bespok OpenAI coupling. So, if there are modern generic interfaces we can switch to, with swappable backends, then this is an opportunity, though we can move that to a different slice if it's too big.

We probably also want to refactor into a hierarchy of traits, so we factor out what needs 1Password access for secrets. It also *maybe* is an opportunity to switch to an embeddable model, if it's small enough, but again that's possibly too big for a single slice. However, we should make it more easier to reach. So, we should factor out the central database trait (which encapsulates event storage) from the Queryable trait which layers on top of this. We may want to ensure they are couple to the same embedding through the type system i.e. the embedding the database uses should be the same the Queryable uses.



## Slice: prove planning's invariants

### Target

A verifier checks the invariants of `planning`, which comments in `planning/src/timetable.rs` and
`planning/src/allocation.rs` state today. The invariants become specifications in the code, and
every run of the tests checks them. The proptest properties in
`planning/tests/allocation_properties.rs` sample their inputs, but a proof covers every input. A
property that a proof covers goes.

The invariants:

- A `Timetable` never spans more than one day.
- A `Timetable`'s slots are in order, each `slot_duration` after the one before.
- In one slot, an event appears in at most one overlap of each stream.
- An event has one `Beginning`. An event that fills more than one slot also has one `End`, in a
  later slot.
- `allocate` returns its timetables sorted by day, and each event appears in exactly one of them.

### Straw Man

Choose one of these verifiers:

- [Verus](https://github.com/verus-lang/verus), which takes specifications and proofs written in
  Rust syntax, and checks them with an SMT solver.
- [Aeneas](https://aeneasverif.github.io), which translates Rust into a proof assistant, such as
  [Lean](https://lean-lang.org), where the proofs are written.
- [Kani](https://github.com/model-checking/kani), a model checker. It checks every input up to a
  bound, which puts it between proptest and a proof.

Each verifier accepts a subset of Rust. `planning` uses `chrono`'s types, `HashMap` and
`shared::model::Event`. Either the verifier gets models of these, or the proved code works on
simpler types, which `planning` converts to and from.

A verifier that takes long to install or run can have a recipe of its own, in place of a place in
`just test`.

## Slice: upgrades that wait on upstream

### Target

Upgrade the two libraries whose latest major versions their dependents cannot yet take:

- `reqwest` 0.13, once `openai_dive` supports it. `fetch_openai_embeddings` passes `openai_dive` a
  `reqwest::Client`, so the two move together. `reqwest` 0.13's `rustls` feature uses the
  operating system's trust store rather than bundled roots. The runner image already installs
  `ca-certificates`, for `opentelemetry-otlp`.
- `validator` 0.21, once `axum-valid` supports it.

## Slice: upgrade / tidy opentelemetry

### Target

Misc tidyups / rationalisations

### Straw Man

Look at what https://github.com/mikemoraned/bobby does for inspiration and consider pulling out a generic library from `bobby` and here that I can then depend on across projects.

### Examples

- Replace the deprecated `deployment.environment` attribute with `deployment.environment.name`,
  which the [OpenTelemetry semantic conventions](https://opentelemetry.io/docs/specs/semconv/)
  now use. `fly/src/tracing.rs` keeps the old name under an `#[expect(deprecated)]`, so that
  existing [Honeycomb](https://www.honeycomb.io/) queries still work. Those queries move to the
  new name with it.
- Rename the service from `fosdem2024`, a name left from the first year. Honeycomb keys a dataset
  by its service name, so the rename starts a new dataset.
- Configure the exporter through the standard OpenTelemetry variables, in place of code that
  reads custom ones:
  - `OTEL_SERVICE_NAME` for the service name
  - `OTEL_RESOURCE_ATTRIBUTES` for `deployment.environment.name`, in place of
    `OTEL_DEPLOYMENT_ENVIRONMENT`
  - `OTEL_EXPORTER_OTLP_HEADERS` for the Honeycomb key, in place of `HONEYCOMB_API_KEY` and the
    header that `fly` builds from it
  - `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT`, which the exporter reads itself, in place of the code
    that reads it and passes it on
- Remove what `fly` declares but does not use: the `opentelemetry-http` dependency and the
  `metrics` feature of `opentelemetry`. On 2026-12-25, `fly` built without either.
- Flush the buffered spans as the server stops: serve with axum's graceful shutdown, then shut the
  tracer provider down. Nothing shuts it down, so a machine that [Fly.io](https://fly.io/) stops
  loses the spans its batch exporter still holds.
- Record a span for each HTTP request, with its method, route and status, through a `tower`
  layer. The handlers' `#[tracing::instrument]` spans record no status, so Honeycomb cannot count
  the routes' 404 and 500 answers.
- Give the exported spans a filter of their own. One `EnvFilter`, from `RUST_LOG`, governs both
  the log output and the exporter, so staging's `RUST_LOG="debug"` exports every debug span.
- Build one subscriber, with the OpenTelemetry layer optional. The fallback,
  `init_safe_default_from_environment`, sets up logging with its own format, and `fly` reports
  the failure that triggers it with `println!`.
- Record the build's version as `service.version`, such as its git hash, so that each trace names
  the commit that served it.

## Slice: a heatmap of bookmarks

### Target

A heatmap of the bookmarked events by room and time, showing where and when the interesting talks
gather.

## Slice: the 1Password CLI offline

### Target

The site runs offline, but `op`, the 1Password CLI, does not. The recipes that read the OpenAI key
through `op run` therefore fail without a connection: `webapp`, `embeddings_next` and
`bring_up_to_date`. Offline, each fails reading the key:

```
[ERROR] 2026/02/03 19:17:20 could not read secret 'op://Dev/fosdem-local-openai-key/password': error initializing client: RequestDelegatedSession: cannot setup session. Please check the logs of the 1Password app.
```
