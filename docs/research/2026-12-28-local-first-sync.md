# Research: local-first sync for bookmarks

2026-12-28. This doc compares libraries that can sync fosdem's bookmarks between devices through a
relay that cannot read them. It also records which transports Safari and Chrome give a page. It is
for whoever chooses the library, the relay's host and the browser test tool in the slice "make a
local-first bookmarks system that works across device and across site".

The doc uses four terms throughout:

- **Collection**: one year's bookmarks, the unit that devices share.
- **Device**: one browser profile on one machine. A browser extension counts as one more device.
- **Relay**: the server that passes changes between devices and stores them, whatever a library
  calls it.
- **Pairing**: giving a new device access to the collections.

## Today

`assets/model.js` holds the bookmarks in a TinyBase 5.4.4 `MergeableStore`. The store holds one
value per event id, such as `2025-12345`, set to `true` or `false`. A local persister saves the
store under the local storage key `fosdem2027`. A BroadcastChannel synchronizer copies each change
to the other tabs. The page imports all three modules from jsDelivr, with no build step.

## The four pieces

The slice's Straw Man names four pieces. Each candidate is checked against them:

| Piece | What it asks |
| --- | --- |
| 1. Local store | Runs in Safari and Chrome. Loads into a page from a CDN with no build step, saves locally, and syncs the tabs of one browser. |
| 2. Pairing and authorisation | A device joins by a short code, or something as light, with no central account. The relay serves a collection only to its devices. |
| 3. Propagation | Changes reach the other devices through a relay that cannot read them. A protocol that runs over several transports leaves room for Bluetooth or a local network later. |
| 4. Catch-up | The relay stores each collection, encrypted, and sends it to a device paired later. Change history is a nice-to-have. |

Each candidate's core language, licence, governance and maturity count as well. The slice leans
towards languages with strong correctness guarantees, and fosdem prefers community-governed open
source. Alpha and beta releases are acceptable here, since the site's author is the first user.
That holds most for an early release of a project heading towards wider community support.

## Candidates

| Candidate | Release | Licence | Governed by | Core | Relay reads bookmarks |
| --- | --- | --- | --- | --- | --- |
| [TinyBase](https://tinybase.org) | [10.1.0](https://github.com/tinyplex/tinybase/releases/tag/v10.1.0) (2026-11-12) | MIT | one maintainer | TypeScript | Yes |
| [Automerge](https://automerge.org) with [Keyhive](https://github.com/inkandswitch/keyhive) and [Subduction](https://github.com/inkandswitch/subduction) | [automerge 3.6.0](https://github.com/automerge/automerge/releases/tag/js%2Fautomerge-3.6.0) and [automerge-repo 3.0.0](https://github.com/automerge/automerge-repo/releases/tag/v3.0.0) (2026-12-18) | MIT, with Apache-2.0 for Keyhive and MIT OR Apache-2.0 for Subduction | Automerge contributors, and Ink & Switch | Rust | No |
| [Evolu](https://www.evolu.dev) | [@evolu/common 8.30.0](https://github.com/evoluhq/evolu/releases/tag/%40evolu%2Fcommon%408.30.0) (2026-11-21) | MIT | Evolu | TypeScript | No |
| [Jazz](https://jazz.tools) | [2.0.0-beta.10](https://github.com/garden-co/jazz/releases/tag/v2.0.0-beta.10) (2026-12-14) | MIT for the core | Garden Computing | Rust | Yes, except columns marked encrypted |
| [Loro](https://github.com/loro-dev/loro) with [Loro Protocol](https://github.com/loro-dev/protocol) | [loro-crdt 1.21.3](https://github.com/loro-dev/loro/releases/tag/loro-crdt%401.21.3) (2026-12-24) | MIT | loro-dev | Rust | No, for `%ELO` documents |
| [Yjs](https://yjs.dev) | [13.6.33](https://github.com/yjs/yjs/releases/tag/v13.6.33) (2026-09-23) | MIT | Kevin Jahns | JavaScript | Yes, through y-websocket |

Each candidate's section gives its fit against the four pieces, then its pros and cons, then talks
that explain it.

### TinyBase

TinyBase is the store fosdem uses today, at 5.4.4. Version 10.1 adds authorisation to its relay,
`WsServer`. A hook decides which devices join a path, and what each one can write
([Using A Synchronizer](https://tinybase.org/guides/synchronization/using-a-synchronizer/)).

- **Local store**: met today. The modules load from a CDN, a persister saves locally, and a
  BroadcastChannel synchronizer covers tabs.
- **Pairing**: none. The relay's hook decides access from what a device presents, such as a token
  in the URL's query string.
- **Propagation**: the relay merges each change into its own copy of the store, then passes it on
  ([`createWsServer`](https://tinybase.org/api/synchronizer-ws-server/functions/creation/createwsserver/)).
  The docs describe no end-to-end encryption. Hiding event ids from the relay would take encryption
  written in the application.
- **Catch-up**: a `WsServer` with a persister per path keeps each store for devices that connect
  later. Without a persister, a path's data is lost once its last device leaves.
- **Relay host**: Node with the `ws` package, or a Cloudflare Durable Object.

Its FAQ describes TinyBase as a spare-time project ([FAQ](https://tinybase.org/guides/faq/)).

Pros:

- Keeping it needs no migration of existing bookmarks.
- It loads from a CDN with no build step, and syncs tabs over BroadcastChannel today.
- It is stable, and version 10.1 lets the relay authorise each device.

Cons:

- The relay reads every bookmark, and the docs describe no end-to-end encryption.
- It has no pairing, and documents no change history.
- Its relay runs on Node or Cloudflare, so it cannot run inside the Rust web app.
- One person maintains it, in their spare time.

Talks:

- [TinyBase, Local First Reactive In Browser Database](https://www.youtube.com/watch?v=hXL7OkW-Prk),
  James Pearce on devtools.fm
- [#12 – James Pearce: TinyBase](https://www.youtube.com/watch?v=1DyaHuTyJkE), Local First Podcast

### Automerge with Keyhive and Subduction

Automerge is a CRDT library in Rust, compiled to WebAssembly for the browser. Version 3 of
automerge-repo syncs through Subduction, a protocol designed to sync encrypted data without
decrypting it ([Automerge, December 2026](https://automerge.org/blog/2026-december/)). Keyhive adds
end-to-end encryption and access control through `@automerge/automerge-repo-keyhive`, at
0.9.0-alpha.3. The Keyhive and Subduction repositories both warn against use in production.

- **Local store**: the docs load automerge-repo 3 from esm.sh with no build step, through its
  `/slim` entry points and two WebAssembly modules
  ([Library Initialization](https://automerge.org/docs/reference/library-initialization/)).
  Documents persist to IndexedDB. Version 3 dropped the BroadcastChannel adapter. Tabs share
  changes through a MessageChannel to a shared worker, or through the relay
  ([Migrating to v3](https://automerge.org/docs/guides/migrating-from-automerge-repo-2-to-automerge-repo-3/)).
  The Keyhive package inlines its WebAssembly, but its docs show no page without a build step.
- **Pairing**: each device creates its own Ed25519 key pair on first run. Devices exchange contact
  cards, which are JSON strings of public keys, and grant each other `relay`, `read`, `edit` or
  `admin` access ([ARK API guide](https://automerge.org/docs/keyhive/ark-api-guide/)). In
  Keyhive's threat model, a user group delegates to one key per device, so the group can revoke a
  lost device alone
  ([threat model](https://github.com/inkandswitch/keyhive/blob/main/design/threat_model.md)). No
  short-code flow ships. The guide states "There is currently no key backup or recovery
  mechanism".
- **Propagation**: a relay holds only `relay` access. It "stores and forwards your documents, but
  can't read them" ([Automerge, November 2026](https://automerge.org/blog/2026-november/)). It still
  sees operation hashes, padded content sizes, timing and the membership graph
  ([threat model](https://github.com/inkandswitch/keyhive/blob/main/design/threat_model.md)).
  Subduction runs over WebSocket and HTTP long-poll, and over Iroh (QUIC) between native devices
  ([Subduction CLI](https://github.com/inkandswitch/subduction/tree/main/subduction_cli)).
- **Catch-up**: the relay stores each document in its data directory. A new member "can read the
  full history without anyone having to hand over a pile of old keys"
  ([Automerge, November 2026](https://automerge.org/blog/2026-november/)). Automerge keeps every
  change, and `view` reads a document as it stood at any earlier point
  ([`implementation.ts`](https://github.com/automerge/automerge/blob/main/javascript/src/implementation.ts)).
- **Relay host**: `subduction_cli server`, a Rust binary on crates.io and in the container image
  `ghcr.io/inkandswitch/subduction`. It enforces Keyhive access by default
  ([Subduction CLI](https://github.com/inkandswitch/subduction/tree/main/subduction_cli)). The crate
  `subduction_hyper` mounts the same endpoint in a server built on hyper, such as axum
  ([Subduction](https://github.com/inkandswitch/subduction)). The library ships with two hosted
  relays, `subduction.sync.inkandswitch.com` and `keyhive.sync.automerge.org`, with no published
  terms.

Pros:

- The relay holds ciphertext, and Keyhive's threat model lists what it still sees.
- Each device holds capabilities of its own, with no accounts, so one lost device can be revoked
  alone.
- A device added later reads the full history.
- Its core, encryption and relay are Rust, and the relay mounts in axum through `subduction_hyper`.
- The protocol runs over WebSocket, HTTP long-poll and Iroh, which leaves room for local transports
  in native apps.
- It is open source under the Automerge project and Ink & Switch, with a monthly progress report
  on [automerge.org](https://automerge.org/blog/2026-december/).

Cons:

- Keyhive and Subduction are alpha, and both warn against use in production. Keyhive has had no
  security audit ([Keyhive](https://github.com/inkandswitch/keyhive)).
- No short-code pairing ships, and lost keys have no recovery.
- Version 3 of automerge-repo has no BroadcastChannel adapter, so tabs sync through a shared worker
  or the relay.
- A page loads three WebAssembly modules: Automerge's, Subduction's and Keyhive's.
- The docs lag the code in places. The ARK API guide and the December 2026 post show different
  Keyhive APIs.

Talks:

- [Safe in the Keyhive: Local-first access control with E2EE and capabilities](https://www.youtube.com/watch?v=iLp2xBMud10),
  Brooklyn Zelenka, Local-First Conf
- [Beelay, a (reasonably) generic encrypted sync protocol for CRDTs](https://www.youtube.com/watch?v=neRuBAPAsE0),
  Alex Good, Local-First Conf. Keyhive's README names Subduction "the successor to Beelay".
- [Creating Local-First Collaboration Software with Automerge](https://www.youtube.com/watch?v=esMjP-7jlRE),
  Martin Kleppmann, GOTO 2023

### Evolu

Evolu 8 keeps data in SQLite, in the browser's origin private file system (OPFS), and syncs through
relays. Every change belongs to an owner, and is encrypted with that owner's key
([Evolu 8 is released](https://www.evolu.dev/blog/evolu-8-is-released)).

- **Local store**: tabs share one runtime through a shared worker. A build step emits its SQLite
  WebAssembly ([@evolu/web](https://github.com/evoluhq/evolu/tree/main/packages/web)), and the docs
  show no page without one. Safari's private browsing refuses OPFS, and Evolu then keeps an
  in-memory database per tab
  ([Evolu now has local auth](https://www.evolu.dev/blog/evolu-now-has-local-auth)).
- **Pairing**: an account's secret is backed up as a 24-word mnemonic, which restores the account
  on a second device. Evolu suggests a hand-over in person, "such as by scanning a QR code on the
  other device" ([Privacy](https://www.evolu.dev/docs/privacy)). `SharedOwner` scopes data for
  sharing, but the docs describe no flow for handing one over.
- **Propagation**: relays "store and forward changes they can't read". A relay sees owner ids,
  timestamps, a random session id, padded sizes and IP addresses
  ([Privacy](https://www.evolu.dev/docs/privacy)). It admits "anyone who knows an OwnerId", and
  keeps the write key of the first write it accepts ([Relay](https://www.evolu.dev/docs/relay)).
  Sync without a relay "is possible but not implemented yet"
  ([Sync](https://www.evolu.dev/docs/sync)).
- **Catch-up**: "A new device downloads an owner's full message history by design"
  ([Sync](https://www.evolu.dev/docs/sync)). Column changes stay in the `evolu_history` table
  ([Time travel](https://www.evolu.dev/docs/time-travel)). Evolu cannot yet delete an owner's data
  from relays.
- **Relay host**: the reference relay runs on Node.js, as the `@evolu/relay` package or the
  `evoluhq/relay` Docker image ([Relay](https://www.evolu.dev/docs/relay)).
  `wss://free.evoluhq.com` is a relay for testing, and its data can be deleted.

The Evolu 8 announcement states "We are not yet recommending Evolu local-first to a general
audience". Evolu plans to fund itself by selling apps, hardware and support
([Relay](https://www.evolu.dev/docs/relay)).

Pros:

- It encrypts every change, and no setting turns the encryption off
  ([Comparison](https://www.evolu.dev/docs/comparison)).
- Catch-up and history work today, and a new device downloads the full history.
- It is a release, not an alpha, and its docs state what a relay sees, down to padded sizes.
- The relay starts with one `npx` command, or from a Docker image.

Cons:

- Its core and relay are TypeScript. The relay runs on Node, so it cannot run inside the Rust web
  app.
- It expects a build step, and runs SQLite as WebAssembly in a shared worker.
- A device joins by a 24-word mnemonic or a QR code. Sharing one collection alone has no documented
  flow.
- A relay admits anyone who knows an owner id, and a write key cannot yet be rotated or revoked
  ([Relay](https://www.evolu.dev/docs/relay)).
- Data cannot yet be deleted from a relay.
- Its own announcement does not yet recommend it to a general audience.

Talks:

- [Evolu 1.0 release - Why local-first software matters](https://www.youtube.com/watch?v=J4BjdunzbqI),
  Daniel Steigerwald, PragueJS 2023. It covers Evolu 1.0, seven major versions before Evolu 8.

### Jazz

Jazz 2 is a beta rewrite whose engine is in Rust. "Jazz v2 treats the server as trusted for access
control" ([What we learned from classic Jazz](https://jazz.tools/blog/what-we-learned-from-classic-jazz)).
End-to-end encryption covers only the columns a schema marks `.encrypted()`
([2.0.0-beta.6](https://github.com/garden-co/jazz/releases/tag/v2.0.0-beta.6)).

- **Local store**: IndexedDB, with a WebAssembly engine in a shared worker. Without a build step,
  the page sets `brokerWorkerUrl` or `baseUrl`
  ([Local-first client](https://jazz.tools/docs/setup/web-client/local-first-client)).
- **Pairing**: sign-in comes from the application's own auth library. A new device on such an
  account waits until an active device approves it, after "Both devices show a six-digit code"
  ([Devices and recovery](https://jazz.tools/docs/e2ee/devices-and-recovery)). A device account
  holds its own secret instead, as a 24-word phrase or a passkey.
- **Propagation**: "The server sees everything that isn't an encrypted column", including
  membership and "who wrote each row and when" ([Limits](https://jazz.tools/docs/e2ee/limits)).
- **Catch-up**: the relay keeps every row, and "History keeps every version of a row"
  ([Own server](https://jazz.tools/docs/setup/deployment/own-server)).
- **Relay host**: the application's own backend serves sync at `/jazz`, through Jazz's native
  module, and stores to SQLite on a lasting disk. Jazz Cloud is deprecated.

Garden Computing sells Jazz Pro, which is source-available, and Jazz Scale beside the MIT core
([Jazz](https://jazz.tools)).

Pros:

- Its engine is Rust. The crate
  [`jazz-server`](https://github.com/garden-co/jazz/tree/main/crates/jazz-server), "The Jazz sync
  server, as a library", builds on axum 0.8, as the web app does.
- Device approval by a six-digit code ships, as does recovery by a 24-word phrase or a passkey.
- It keeps every version of every row.

Cons:

- The relay is trusted for access control. It sees everything outside the encrypted columns,
  membership and authorship included.
- A second device joins an account only through the application's own auth library.
- It is beta, and Garden Computing sells paid tiers beside the MIT core.
- The docs describe only a TypeScript backend, and say nothing of `jazz-server` inside a Rust
  server.

Talks:

- [Oops, my sync engine has become a database](https://www.youtube.com/watch?v=wils2KFCgEU), Anselm
  Eickhoff, Local-First Conf
- [Jazz - a framework for local-first data/permissions](https://www.youtube.com/watch?v=pBvGeU7bL5A),
  Anselm Eickhoff, Local-First Meetup Berlin #1. It describes classic Jazz, before version 2.

### Loro with Loro Protocol

Loro is a CRDT library in Rust, with JavaScript bindings through WebAssembly. Its README lists
"Fast Time Travel Through History". Loro Protocol syncs documents over WebSocket, and defines
`%ELO`, a document type encrypted end to end ([Loro Protocol](https://github.com/loro-dev/protocol)).

- **Local store**: `loro-crdt` publishes a `base64` build that inlines its WebAssembly, so it loads
  as one ES module ([package.json](https://cdn.jsdelivr.net/npm/loro-crdt@1.21.3/package.json)).
  Loro exports and imports updates as bytes, and leaves local storage and tab sync to the
  application.
- **Pairing**: none. "Keys and key agreement are application-provided and out of scope"
  ([Loro Protocol](https://github.com/loro-dev/protocol)). The relay's join hook can refuse a
  device, on credentials the application defines. Encryption adds no sender identity, so any
  holder of the key can write.
- **Propagation**: the relay never decrypts `%ELO` records. It reads their headers, which carry the
  room, the writer's peer id, operation counters and the key id
  ([E2EE spec](https://github.com/loro-dev/protocol/blob/main/protocol-e2ee.md)).
- **Catch-up**: the relay keeps encrypted records for new devices to backfill. Storage is optional
  in both reference relays.
- **Relay host**: `loro-websocket-server`, in Rust with SQLite, or `SimpleServer` in Node. There is
  no hosted relay.

Pros:

- Its CRDT library is stable, written in Rust, and offers time travel through history.
- `%ELO` documents keep their content from the relay, and the relay is written in Rust.
- Its `base64` build loads into a page as one ES module.

Cons:

- Key sharing and pairing are left to the application, and any holder of the key can write.
- It has no local storage or tab sync of its own.
- The encryption spec is at protocol version 0.
- Its Rust relay accepts connections on a TCP listener of its own
  ([`lib.rs`](https://github.com/loro-dev/protocol/blob/main/rust/loro-websocket-server/src/lib.rs)).
  Inside the web app, it runs beside axum on a second port, not mounted in it.
- The published `loro-websocket-server` crate is 0.1.0, from 2025-11-30.

Talks:

- [Loro Is Local-First State With CRDT](https://www.youtube.com/watch?v=NB7HRfyufLk), Jacob Bolda

### Yjs

Yjs is a CRDT library in JavaScript, with version 14 in release candidates. Its WebSocket relay,
[y-websocket](https://github.com/yjs/y-websocket), holds documents in plain text.
[y-webrtc](https://github.com/yjs/y-webrtc) encrypts its traffic over signalling servers with a
shared password, but keeps nothing for catch-up. Its last push was on 2024-04-28.
[secsync](https://github.com/nikgraf/secsync) relays end-to-end encrypted Yjs and Automerge
documents, and its last push was on 2024-09-21. Encryption and pairing for Yjs are the
application's to build.

Pros:

- It is the most-starred candidate on GitHub, and it is plain JavaScript, with no WebAssembly to
  load.
- Many providers exist, including peer-to-peer sync over WebRTC.

Cons:

- No maintained option keeps documents encrypted on a relay that stores them.
- It has no pairing.
- Its core is JavaScript.

Talks:

- [Yjs: A CRDT framework for shared editing](https://www.youtube.com/watch?v=RqXMh4C_HkI), Kevin
  Jahns, FOSDEM
- [How Yjs works from the inside out](https://www.youtube.com/watch?v=0l5XgnQ6rB4), Kevin Jahns
  with Joseph Gentle

### Not compared

- [p2panda](https://github.com/p2panda/p2panda) (MIT OR Apache-2.0, Rust, 0.8.3) has group
  encryption and authorisation. It is "broadcast-only", so that data can travel over Bluetooth Low
  Energy or LoRa. Its bindings cover GObject, Node.js, Python and Go, but not browsers.
- [local-first-web/auth](https://github.com/local-first-web/auth) paired devices by invitation
  code, and was archived on 2026-10-08.
- [NextGraph](https://github.com/nextgraph-org/nextgraph-rs) (Apache-2.0 OR MIT, alpha) is a
  platform centred on RDF data and SPARQL queries, which bookmarks do not need.
- [DXOS](https://github.com/dxos/dxos) is under FSL-1.1-Apache-2.0, a source-available licence
  rather than an open-source one.
- [willow-js](https://github.com/earthstar-project/willow-js) (LGPL-3.0) had its last push on
  2025-03-26.

## Against the four pieces

| | TinyBase | Automerge with Keyhive | Evolu | Jazz 2 | Loro |
| --- | --- | --- | --- | --- | --- |
| 1. Page with no build step | Yes | Yes, from esm.sh | Not documented | With worker URLs set | Yes, `base64` build |
| 1. Tabs | BroadcastChannel | Shared worker, or the relay | Shared worker | Shared worker | Application's own |
| 2. Pairing with no account | No | Contact cards, with no short code | Mnemonic or QR code | Needs an auth library, or a 24-word secret | No |
| 3. Relay reads bookmarks | Yes | No | No | Except encrypted columns | No |
| 4. Relay stores for catch-up | With a persister | Yes | Yes | Yes | Optional |
| 4. History | Not documented | Every change | Every column change | Every row version | Every change |
| Relay | Node | Rust binary or container | Node | TypeScript backend | Rust or Node |
| Relay inside the Rust web app | No | Yes, through `subduction_hyper` | No | `jazz-server`, undocumented | Beside axum, on a second port |
| Maturity | Stable | Alpha | Released, not yet for a general audience | Beta | Stable library, encryption at protocol version 0 |

## Pairing by short code

A six-digit code has a million values, few enough to try them all offline. A short code therefore
cannot encrypt a secret by itself. Three designs make pairing by short code safe:

- **Compare codes.** The new device posts public material, such as a Keyhive contact card, to a
  rendezvous under the short code. The existing device fetches it, and both screens show a short
  code derived from it. When the two match, the existing device grants access. Jazz's device
  approval works this way.
- **Run a PAKE.** A password-authenticated key exchange turns a short, one-time code into a strong
  shared key. [Magic Wormhole](https://github.com/magic-wormhole/magic-wormhole/blob/master/docs/welcome.rst)
  works this way, with SPAKE2 ([RFC 9382](https://datatracker.ietf.org/doc/rfc9382/)). Each code
  allows one guess, even to a malicious rendezvous server. This suits a secret that devices share,
  such as Evolu's mnemonic or a Loro key.
- **Carry a long secret.** A QR code or a link fragment carries the whole secret, and no server sees
  it. This needs a camera, or a way to pass the link.

Keyhive needs only the first design, since a contact card holds public keys and no secret.

Talks:

- [Magic Wormhole: Simple Secure File Transfer](https://www.youtube.com/watch?v=oFrTqQw0_3c), Brian
  Warner, PyCon 2016

## Transports a page can use

Versions come from [MDN browser-compat-data 8.1.14](https://github.com/mdn/browser-compat-data/releases/tag/v8.1.14),
released on 2026-12-17. "No" means that no version supports the API.

| API | Chrome desktop | Chrome Android | Safari macOS | Safari iOS |
| --- | --- | --- | --- | --- |
| [WebSocket](https://developer.mozilla.org/docs/Web/API/WebSocket) | 5 | 18 | 5 | 4.2 |
| [WebRTC data channel](https://developer.mozilla.org/docs/Web/API/RTCDataChannel) | 24 | 25 | 11 | 11 |
| [WebTransport](https://developer.mozilla.org/docs/Web/API/WebTransport) | 97 | 97 | 26.4 | 26.4 |
| [Web Bluetooth](https://developer.mozilla.org/docs/Web/API/Bluetooth) | 56 on macOS, 70 elsewhere, off by default on Linux | 56 | No | No |
| [Web NFC](https://developer.mozilla.org/docs/Web/API/NDEFReader) | No | 89 | No | No |
| [WebUSB](https://developer.mozilla.org/docs/Web/API/USB) | 61 | 61 | No | No |
| [Web Serial](https://developer.mozilla.org/docs/Web/API/Serial) | 89 | 148 | No | No |
| [Background Sync](https://developer.mozilla.org/docs/Web/API/SyncManager) | 49 | 49 | No | No |
| [BroadcastChannel](https://developer.mozilla.org/docs/Web/API/BroadcastChannel) | 54 | 54 | 15.4 | 15.4 |
| [SharedWorker](https://developer.mozilla.org/docs/Web/API/SharedWorker) | 5 | 148 | 16 | 16 |
| [`navigator.storage.persist()`](https://developer.mozilla.org/docs/Web/API/StorageManager/persist) | 55 | 55 | 15.2 | 15.2 |
| [OPFS](https://developer.mozilla.org/docs/Web/API/StorageManager/getDirectory) | 86 | 109 | 15.2 | 15.2 |

- WebKit has decided not to implement Web Bluetooth, Web NFC, WebUSB or the Serial API yet. It
  cites "fingerprinting, security, and other concerns"
  ([Tracking Prevention in WebKit](https://webkit.org/tracking-prevention/)).
- App Review Guideline 2.5.6 requires a browser on iOS to use WebKit, apart from entitled
  alternative engines in the EU and Japan
  ([App Review Guidelines](https://developer.apple.com/app-store/review/guidelines/)). Chrome on an
  iPhone therefore follows the Safari iOS column.
- WebRTC "can't create connections without some sort of server in the middle", and leaves that
  server to the application
  ([WebRTC connectivity](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API/Connectivity)).
  After that first exchange, two devices on one network can send data directly.
- Safari 26.4 added WebTransport over HTTP/3 and QUIC, with HTTP/2 and TCP as a fallback
  ([WebKit Features for Safari 26.4](https://webkit.org/blog/17862/webkit-features-for-safari-26-4/)).
- Chrome 142 asks permission before a public page reaches a local network address through `fetch()`,
  a subresource or a subframe. Chrome planned the same for WebSocket, WebTransport and WebRTC
  ([Local Network Access](https://developer.chrome.com/blog/local-network-access)).
- Safari deletes a site's script-writable storage, IndexedDB and local storage included, "after 7
  days of no user interaction with the website". A web app on the home screen is exempt
  ([Tracking Prevention in WebKit](https://webkit.org/tracking-prevention/)). Safari grants
  `persist()` on heuristics "like whether the website is opened as a Home Screen Web App"
  ([Updates to Storage Policy](https://webkit.org/blog/14403/updates-to-storage-policy/)).

A page in either browser can use WebSocket, WebTransport and WebRTC. Bluetooth works only in Chrome,
and WebKit has decided not to implement it yet. A Safari page therefore has one route that avoids
the internet: WebRTC on a shared network, once a signalling server has introduced the two devices.
Native apps keep more routes open. Subduction also runs over Iroh, and p2panda aims at Bluetooth Low
Energy. A protocol that runs over several transports, as Subduction does, keeps those routes open
without a change of library.

Safari's 7-day cap covers a device's keys as well. A Safari device keeps them only while its owner
interacts with the site at least every 7 days. Adding the site to the home screen lifts that limit.
A device that loses its keys pairs again from another device.

## Where the relay runs

| Host | Suits | Costs |
| --- | --- | --- |
| A new Fly.io app beside `fosdem2024` and `fosdem2024-tika`, running a published image as `fosdem2024-tika` runs Tika's | Any relay with a container image, such as `ghcr.io/inkandswitch/subduction` or `evoluhq/relay` | One more app to deploy, and a volume |
| Inside the `fosdem` web app | A relay that ships as a Rust library, such as Subduction through `subduction_hyper` | The stateless web app takes on a volume, and its deploys follow the relay crate's API |
| The library's hosted relay | Trying a library out | No published terms. Evolu's free relay is for testing, and its data can be deleted |

A [Fly Volume](https://fly.io/docs/volumes/overview/) is a slice of an NVMe drive on its Machine's
host. It attaches to one Machine at a time, and Fly does not replicate it. Fly snapshots each
volume daily, and keeps the snapshots for five days by default. Fly warns that a single Machine with
one volume "leaves you at risk for downtime and data loss".

Each device holds a full copy of its collections, and sync sends the relay whatever it lacks. A
relay that loses its volume therefore loses catch-up until a device reconnects, but not the
bookmarks. That holds while the relay keeps its identity, so its signing key belongs in 1Password
and Fly secrets rather than on the volume.

## Browser test tools

| Tool | Language | Licence and governance | Browsers | Two devices in one test |
| --- | --- | --- | --- | --- |
| [fantoccini](https://github.com/jonhoo/fantoccini) 0.22.2 | Rust | MIT OR Apache-2.0, community | Any with a WebDriver server: Chrome through ChromeDriver, Safari through `safaridriver` | Two Chrome sessions, or Safari with Chrome |
| [Playwright](https://playwright.dev) | TypeScript, Python, Java, .NET | Apache-2.0, Microsoft | Chromium, Firefox, and its own WebKit build | Several isolated contexts in one browser, WebKit included |

- ChromeDriver gives each session a new temporary profile by default
  ([Capabilities and ChromeOptions](https://developer.chrome.com/docs/chromedriver/capabilities)).
- `safaridriver` ships with macOS and drives the installed Safari. Its man page states "Safari on
  macOS and iOS can only host one WebDriver session at a time". `safaridriver --enable` turns on
  remote automation once, after a password prompt. It also drives Safari on a paired iOS device or
  in the iOS Simulator.
- Playwright "doesn't work with the branded version of Safari since it relies on patches". Its
  WebKit comes from WebKit's main branch, and runs closest to Safari on macOS
  ([Browsers](https://playwright.dev/docs/browsers)). A browser context is "equivalent to
  incognito-like profiles" ([Isolation](https://playwright.dev/docs/browser-contexts)).
- Playwright needs Node.js 22, 24 or 26 ([Installation](https://playwright.dev/docs/intro)), and
  has no Rust binding ([Supported languages](https://playwright.dev/docs/languages)).

fantoccini keeps `cargo nextest` as the one test runner, and drives the real Safari. Its two-device
tests pair Safari with Chrome, since Safari hosts one session at a time. Playwright runs many WebKit
devices in one test, but its WebKit is not Safari. It also adds a Node toolchain and a second test
runner. [thirtyfour](https://github.com/stevepryde/thirtyfour) 0.38.3 is another Rust WebDriver
client.

## Recommendation

**Library: Automerge 3, with Keyhive and Subduction.** It is the one candidate whose design meets
all four pieces. Its relay holds ciphertext, and access follows capabilities with no accounts. A new
device gets the full history, and the protocol runs over several transports. Its core, its
encryption and its relay are all Rust. Its relay is also the one documented to mount in axum, which
a relay inside the `fosdem` web app needs. It is open source under the Automerge project and Ink &
Switch, rather than a vendor's product. The cost is alpha software, and three pieces of work:

- Pairing by short code, through compared codes over contact cards.
- Tab sync through a shared worker, since automerge-repo 3 has no BroadcastChannel adapter.
- A way back after lost keys, since Keyhive has no recovery yet. Export and import on `/bookmarks`
  stay for that.

**Runner-up: Evolu.** It encrypts every change, its relay holds ciphertext, and catch-up and
history work with no alpha warning. It falls short on the local store and on pairing. It expects a
build step, and a device joins by mnemonic or QR code. Its core and relay are TypeScript, and its
relay needs a Node host beside the web app.

TinyBase, Yjs and Loro leave encryption or pairing to the application. Jazz 2 trusts its relay with
access control, which piece 2 rules out.

## Background talks

- [The past, present, and future of local-first](https://www.youtube.com/watch?v=NMq0vncHJvU),
  Martin Kleppmann, Local-First Conf
- [CRDTs: The Hard Parts](https://www.youtube.com/watch?v=x7drE24geUw), Martin Kleppmann

## Open questions

- Whether `/bookmarks` suggests adding the site to the home screen, which lifts Safari's 7-day cap
  on storage.
- Whether the pairing rendezvous is a route of the web app's own, or a message through the relay.
