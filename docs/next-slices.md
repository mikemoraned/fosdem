# Next Slices

# Milestone: 2027

## Target

The site serves FOSDEM 2027. It holds the 2027 schedule, runs on current libraries, and is ready
for the weekend of the conference.

## Slice: a random pick

### Target

An "I'm feeling lucky" or "spin the wheel" choice that picks an event at random.

# Unassigned

## Slice: upgrades that wait on upstream

### Target

Upgrade the two libraries whose latest major versions their dependents cannot yet take:

- `reqwest` 0.13, once `openai_dive` supports it. `fetch_openai_embeddings` passes `openai_dive` a
  `reqwest::Client`, so the two move together. `reqwest` 0.13's `rustls` feature uses the
  operating system's trust store rather than bundled roots. The runner image already installs
  `ca-certificates`, for `opentelemetry-otlp`.
- `validator` 0.21, once `axum-valid` supports it.

## Slice: tidy the web app

### Target

- Switch the bookmarks CSS to [nested CSS](https://developer.mozilla.org/en-US/docs/Web/CSS/CSS_nesting).
- Remove `current_event` from the routes that do not need it.
- Use `RoomId` instead of a `String` for an event's room.
- Find related events through `InMemoryOpenAIQueryable`.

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
