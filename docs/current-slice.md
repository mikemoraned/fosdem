# Current Slice: make a local-first bookmarks system that works across device and across site

Milestone: 2027

### Target

It would be really nice to have an extension that works in Safari and Chrome (Safari at least) which allows events to be bookmarked on the main fosdem site, and then see them in my site. Additionally, finally having a system that works across devices would be good. This still should be local first, but will need a generic sync backend that supports catch-up of devices, and also authentication/security, that is at least as strong enough to stop people accidentally reading each others bookmarks.

### Straw Man

There are likely quite a few options out there, and so first step of doing this is a survey of the different pieces, and what handles each:
1. A local library that works nicely as current one does, across different tabs, and integrates easily with standard HTML
2. An authentication / authorisation system that follows the local-first ethos and doesn't re-impose centralisation. For my contexts, having to do registration/proof via a short-code (for example) to establish key-sharing or similar is sufficient, and doesn't need a traditional centralised auth system.
3. Supporting propagation of state across devices, ideally supporting local-only transports like bluetooth or similar. The latter is probably still quite hard in a browser context because bluetooth is still likely blocked as a transport. However, some forwards-compatibility would be nice, but not essential. The key thing it needs to do is reliably allow propagation of state updates without needing private access to the actual contents.
4. Supporting catch-up of devices. This is similar to 3, but includes persisting current state of a collection (e.g. each year of FOSDEM bookmarks would be a collection) and re-sharing it new devices. Again, it shouldn't be able to inspect the actual contents. If it can also retain history of changes, that's also a nice-to-have.

I don't have a strong requirement for this to be written in Rust, but I have a bias towards robust languages which are provably correct.

I am ok using alpha/beta software here as, for this initial usage, it's only likely to be me using it. This is particularly ok if 
it is an early version of something heading towards wider community support)

### Decisions

Decisions taken before starting, as each changes what gets built. Confirmed 2026-12-28.

- **This slice covers sync between devices, and the browser extension moves to a slice of its
  own.** The extension's storage is separate from the site's, so the extension joins as one more
  synced device, and sync has to exist first. The new slice, "a browser extension that bookmarks
  events on fosdem.org", sits in the 2027 milestone. It supports Safari, and Chrome if the same
  code runs there unchanged. The alternative was one slice that built sync and then the
  extension.
- **The survey settles where the relay runs.** Some libraries come with a hosted relay, and others
  need one run, such as a new Fly.io app beside `fosdem` and `tika`. Choosing a host now would
  rule libraries out before the survey compares them.
- **Existing bookmarks migrate on first load.** The values under the TinyBase `fosdem2027` local
  storage key copy into the new store once. Export and import stay on `/bookmarks`, for a device
  that never pairs. The alternative was no migration, which makes each visitor bookmark again or
  carry the bookmarks over with export and import.
- **The relay runs inside the `fosdem` web app.** It deploys with the site, and the web app's tests
  boot it along with the app. The library's relay therefore has to run in the web app's Rust
  process, as Subduction's does through `subduction_hyper`. The alternative was a new Fly.io app
  running the library's published image, which keeps the web app stateless.
- **[Playwright](https://playwright.dev) drives the browsers in the integration tests.** One test
  holds several isolated browser contexts, WebKit included, so one test can act as several
  devices. Its WebKit is built from WebKit's main branch, not the branded Safari. The alternative
  was [fantoccini](https://github.com/jonhoo/fantoccini), a Rust WebDriver client that drives the
  real Safari, but hosts one Safari session at a time.

#### Consequences elsewhere

- The `fosdem2024` and `fosdem2024-staging` Fly apps each take on a volume for the relay's
  storage. A volume attaches to one Machine and Fly does not replicate it, so each app runs on one
  Machine.
- `just prerequisites` installs Node and Playwright's browsers, and `just test` runs Playwright
  beside `cargo nextest`.

#### Open questions

- Which library the survey chooses. The tasks under "Sync between devices" name `assets/model.js`
  and the pairing step, but their detail waits on this choice. With the relay inside the web app,
  Automerge with Subduction is the one candidate documented to mount in axum.

### Tasks

#### Survey

- [x] Write `docs/research/2026-12-28-local-first-sync.md`, comparing candidates against the four
  pieces of the Straw Man. Examples of the kind to consider, and not a closed list:
  [TinyBase](https://tinybase.org) and its WebSocket synchronizer,
  [Automerge](https://automerge.org) with automerge-repo and Keyhive, [Yjs](https://yjs.dev),
  [Jazz](https://jazz.tools), [Evolu](https://www.evolu.dev), [Loro](https://loro.dev) and
  [p2panda](https://p2panda.org)
- [x] Record in the research doc which transports Safari and Chrome allow a page, such as Web
  Bluetooth and WebRTC, for the forwards compatibility that piece 3 asks for
- [ ] Choose the library and the relay host with the user, and record both under Decisions
- [x] Choose the browser test tool with the user, and record it under Decisions

#### Refactors / extensions

- [ ] Add a browser test to `webapp/tests` that toggles a bookmark in one tab and finds it in a
  second, which pins down today's BroadcastChannel behaviour before the store changes

#### Sync between devices

- [ ] Replace the TinyBase store in `createModel` in `assets/model.js` with the chosen library,
  keeping the methods of `Model`, so that `assets/bookmarks.js` stays unchanged
- [ ] Copy the values under the `fosdem2027` local storage key into the new store, once, on first
  load
- [ ] Add pairing by short code to `/bookmarks`, in `webapp/templates/bookmarks.html` and
  `assets/bookmarks.js`
- [ ] Run the relay where the survey chose, with its keys in 1Password
- [ ] Add a browser test: two paired browser profiles, where a bookmark set in one appears in the
  other
- [ ] Add a browser test: a third profile, paired after the bookmarks were set, catches up
- [ ] Add a test that the relay's stored state holds no event id in plain text

#### Wrap-up

- [ ] Add a `Justfile` recipe that runs the relay locally, if the relay is self-hosted
- [ ] Add the relay's accounts and keys to `DEVELOPMENT.md`
- [ ] Add a section on bookmarks sync to `README.md`, citing the chosen library
- [ ] Run `just test`
