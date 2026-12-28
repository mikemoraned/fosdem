# Current Slice: tidy the web app

Milestone: 2027

### Target

- Switch the bookmarks CSS to [nested CSS](https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_nesting).
- Remove `current_event` from the routes that do not need it.
- Use `RoomId` instead of a `String` for an event's room.
- Find related events through `InMemoryOpenAIQueryable`.
- Give each event its own embedding.

### Decisions

Decisions taken before starting, as each changes what gets built. Confirmed 2026-12-27.

- **`current_event` goes entirely.** The event, room, bookmark and search routes all pass
  `None`, and have since the `next` feature went. The `nav_url` filter loses its
  `r/<from>/<to>` branch, which needs a current event, and keeps `l/<room>`. Git history holds the
  branch for a route that has a current event.
- **Related events find their source event by `EventId`.** `Queryable::find_related_events`
  takes an `EventId` in place of a title, and `search` passes each entry's id. 109 of the test
  data's 4,106 events share a title with another, such as "The state of Go" in each of four
  years. A lookup by title takes the first of them, so an event can list itself as related.
  Matching on title and year still fails where a title repeats within a year.
- **An embedding names its event by `EventId`.** `embeddings.json.gz` holds a title and a vector
  per event, and the loader takes the first vector whose title matches. The four "The state of
  Go" events have four different vectors in the file, and all four load the 2024 one. 49 titles
  repeat in the file. `OpenAIEmbedding` swaps `title` for `id`, `fetch_openai_embeddings` writes
  the id, and the loader matches on it.
- **The embeddings are fetched again from OpenAI, not migrated.** `just embeddings_next` writes
  `embeddings.json.gz` from scratch, with each event's id.
- **`Event::room` is a `RoomId`.** Serde writes a newtype struct as its inner string, so
  `events.json` keeps its format. `RoomId` gains `Ord` for the sort in `filters.rs`, and the room
  route takes a `RoomId` from its path in place of `RoomIdParam`.
- **A test proves the nested CSS equals the flat CSS.**
  [lightningcss](https://github.com/parcel-bundler/lightningcss), from the Parcel project,
  flattens `assets/bookmarks.css` for a browser without nesting, and the test compares the result
  with today's rules, written into the test as a literal. Its latest release is
  1.0.0-alpha.72, and it is a dev-dependency only. A check by eye proves nothing about
  equivalence. The test is temporary. Once the nesting is committed, the literal is a second copy
  of the stylesheet, which every later change to it would have to repeat. The test and
  `lightningcss` then go, in a commit of their own.
- **The two `display: span` declarations go, before the nesting.** `span` is no value of
  `display`, so browsers ignore both, and the page looks the same without them. Their removal is a
  commit of its own, so the nesting changes no rule.
- **Each group writes its tests first, and commits only once they pass.** A test written first
  fails for the reason the group sets out to fix. A commit never holds a failing test.

### Tasks

#### Related events by id

- [x] Test in `webapp/tests/server/events.rs` that `/2027/event/13462/`, "The state of Go", has
  no related link to itself
- [x] Change `Queryable::find_related_events` in `shared/src/queryable.rs` to take an `EventId`
- [x] Look the source event up by id in `InMemoryOpenAIQueryable`, in
  `shared/src/inmemory_openai.rs`, for both `find_related_events` and `search`
- [x] Replace `QueryError::NoEventTitled` with a variant that names the `EventId`
- [x] Pass the event's id from `webapp/src/router/event.rs`
- [x] Commit, once the tests pass

#### Embeddings by id

- [x] Test in `shared/tests/integration_tests.rs` that the 2024 and 2027 "The state of Go" events,
  1681 and 13462, are related at a distance above zero
- [x] Replace `OpenAIEmbedding::title` in `shared/src/model.rs` with an `id: EventId`
- [x] Write the event's id from `content/src/bin/fetch_openai_embeddings.rs`
- [x] Match each event to its embedding by id in `shared/src/inmemory_openai.rs`, and have
  `LoadError::NoEmbedding` name the `EventId`
- [x] Fetch `shared/data/model/embeddings.json.gz` again with `just embeddings_next`
- [x] Commit, once the tests pass

#### No current_event

- [x] Remove `current_event` from the templates' structs in `event.rs`, `room.rs`, `bookmark.rs`
  and `search.rs`, under `webapp/src/router/`
- [x] Remove the `r/<from>/<to>` branch and the `current_event` argument from `nav_url` in
  `webapp/src/filters.rs`, and its use in `webapp/templates/components/event.html`
- [x] Commit, once the existing nav link test in `webapp/tests/server/events.rs` passes

#### Rooms as RoomId

- [x] Test that `shared/data/model/events.json` round-trips unchanged through `Event`
- [x] Change `Event::room` in `shared/src/model.rs` to a `RoomId`, and derive `Ord` on `RoomId`
- [x] Follow the change through `planning`'s `Stream::Room`, `shared/src/summary.rs`,
  `content/src/bin/import_events.rs`, `test_shared` and `webapp`
- [x] Take a `RoomId` from the path in `webapp/src/router/room.rs`, and delete `RoomIdParam`
- [x] Commit, once the tests pass

#### Nested bookmarks CSS

- [x] Add `lightningcss` as a dev-dependency of `webapp`
- [x] Delete the two `display: span` declarations from `assets/bookmarks.css`, and commit
- [x] Test in `webapp/tests/` that `assets/bookmarks.css`, flattened, equals today's rules
- [x] Nest the rules in `assets/bookmarks.css`. The two `button.bookmark` rules stay flat. They share
  no leading selector, and lightningcss flattens a `&` that follows another selector into
  `:is(button.bookmark)`, which differs in text from today's rule
- [x] Commit, once the test passes
- [x] Delete `webapp/tests/bookmarks_css.rs` and the `lightningcss` dev-dependency, and commit

#### Wrap-up

- [x] Run `just test`
- [x] Run `just test_webapp`
