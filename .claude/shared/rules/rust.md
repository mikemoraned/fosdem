---
paths:
  - "**/*.rs"
  - "**/Cargo.toml"
---

# Rust Rules

These rules **extend** the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html) and the [Microsoft Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/) — the canonical baselines for naming (`C-CASE`, the `as_`/`to_`/`into_` conversions), trait derivation, and API design. What follows is our **additions, emphases, and deliberate deviations**, not a full restatement; where a rule mirrors a named guideline it cites the `C-*` code.

- **Comments start at none.** [`does-it-bring-joy.md`](does-it-bring-joy.md) is the rule: write
  no comment by default, and keep one only where you can justify that one. The bullets below
  describe the survivor; they are no licence to add one.

- **A surviving comment describes long-lived properties of the code, not the workflow that
  produced it.** Apply this test: *would it still read correctly to a stranger if every caller,
  every input value, every motivating task, and every surrounding circumstance changed?* Only
  the function's own contract and invariants survive that test — everything else is leakage and
  will rot the moment work moves on. The principle is the test, not a list. Things that
  typically fail it: slice/phase/PR/task references, "previously did X, now does Y" framing, the
  calling site that motivated the change, and current snapshots of inputs (specific counts,
  specific file paths a caller happens to use today, the current default of a flag, the current
  name of a model). Describe the contract in terms of the parameters, not the values they hold
  this week. If the only honest justification is "the current task needs this," it belongs in
  the task/slice doc, not the code.

- **A surviving doc comment states what the caller can observe, not what the code does
  inside**, and follows the [Rust doc guidelines](https://doc.rust-lang.org/stable/rustdoc/write-documentation/what-to-include.html).
  Name the effect, never the collaborator: "Records one reading, answering whether the total has
  changed", not "Tells the aggregator". A caller cannot see that a `parser` field
  exists, and naming it in the docs both leaks the design and rots the moment it changes. What
  belongs there is the return value, every argument the call mutates, and any state it changes
  that the signature does not show — and state in that last group is better made explicit than
  documented. Rationale for a decision is welcome in a second paragraph; it is the *first* line
  that must be the contract.

- **A crate's `Cargo.toml` carries no commentary by default.** What a library is for is
  answered by the code importing it, and a crate's purpose by its README.
  Comment an entry only where it *deviates* from the workspace in a way a reader would
  otherwise undo: a `default-features = false` that drops something, a version that is not the
  latest, the same crate appearing twice. Say what would break, not what the library does.

- **Prefer adding a battle-tested dependency over hand-rolling non-trivial logic.** Datetimes, RNG, statistics, ML metrics, parsers — if a published crate solves it, take the dep.
  - Default to the dep even when the standard-library or hand-rolled version "looks short". Bespoke code accumulates: it needs tests, edge-case handling, and ongoing maintenance.
  - Before claiming a library doesn't support what you need, check the *latest* version's docs (the API may have changed since older releases). State the version you checked.
  - Hand-rolling is acceptable only for genuinely application-specific logic (e.g. domain enums, business rules) — not for replicable algorithms like ROC-AUC, train/test split, or seeded shuffling.
- When multiple crates share a dependency, pull it to workspace-level `[workspace.dependencies]`
- Always use latest stable Rust version and edition; do not use nightly
  - Specify version in `rust-toolchain.toml` and edition in `Cargo.toml`

- Always remove dead code — never suppress warnings with `#[allow(dead_code)]` to keep code "for later". Git history is the archive; the working tree should only contain what's currently used.
- Prefer an explicit `Result` with a `thiserror` error over a panic. Reserve `unwrap()`/`expect()` for cases that are genuinely infallible by construction (a compile-time constant, a just-checked invariant) or where panicking is the intended behaviour (build scripts, a once-per-process startup install); mark each as the next rule describes. When replacing an `expect()` whose message explained *why* it failed, carry that reason into a `thiserror` variant rather than dropping it into a bare `?` or a stringly error. `unwrap()` and `expect()` are fine in tests.
- **A call that cannot fail is an `unwrap()` under an `#[expect]` that gives the reason.** The
  workspace lints `clippy::unwrap_used` and `clippy::expect_used` flag every call outside a test.
  Put `#[expect(clippy::unwrap_used, reason = "...")]` on the narrowest item that holds the call: a
  statement, a match arm, or a function. An `#[expect]` warns once the call it covers has gone. The
  lints `allow_attributes` and `allow_attributes_without_reason` refuse an outer `#[allow]` and an
  allowance with no reason.
  - The reason is one plain sentence stating the fact that stops the call failing, such as
    "`Interval::new` refuses an end before its start". It states neither the call nor what the code
    checked.
  - An integration-test crate, a crate that only tests use, and a build script allow both lints
    once at their root, since each reports failure by panicking.
  - Code a generator writes keeps an `#[allow]` on the module that includes it, since what it
    suppresses changes with the generator's output. That `#[allow]` names `allow_attributes` and
    `allow_attributes_without_reason` too.
- **The build checks a constant.** A constant built through a check that the compiler evaluates
  needs no `unwrap()` and no allowance.
  - A type with constants gains a `const fn checked` that returns `Option<Self>` beside its `new`.
    Each constant is `checked(..).expect("...")` in a `const` item. A wrong constant fails the
    build, with the reason as its message. Clippy skips an `expect` that the compiler evaluates.
  - Two values that a rule relates become one type with the same pair of constructors.
  - Prefer a `const` item to a `const { }` block. `cargo check` and Clippy evaluate a `const` item,
    and only `cargo build` evaluates a block.
  - `Result::expect` does not run in a `const` item. Match a constructor's `Result` instead, and
    `panic!` with the reason in the `Err` arm.
  - A UUID constant is a `uuid!` literal, which the compiler parses.
  - A rule between constants that builds no value is a `const _: () = assert!(..)`.
- **Refuse invalid input where it enters, then rely on the check.** A constructor checks what the
  rest of the code relies on, such as an interval that ends after it starts or a line of at least
  two points, and returns an `Err` for input that breaks it. Code downstream relies on that check
  rather than repeating it.
  - A constructor that converts, decodes, or measures its input keeps the result, so a later
    method has nothing to unwrap.
  - Where a library call still returns an `Option` or a `Result` that the check has made
    impossible to fail, `unwrap()` it under a reason, as the rule above describes.
  - Where no constructor holds the invariant, such as one that spans rows read from a store, map
    a failure to an error naming the inconsistency and return it.
  - Never drop a failure silently with `filter_map`, and never replace it with a default.
- Follow the [NewType](https://doc.rust-lang.org/rust-by-example/generics/new_types.html) idiom — avoid bare Strings or f32s
  - When creating a NewType in Rust that is parsed from a `String`, implement the `FromStr` trait, which returns `Result<Self, Self::Err>` where Err is an associated error type you define. 
  - Additionally, provide a `pub fn new(s: impl Into<String>) -> Result<Self, YourError>` constructor for ergonomic direct construction, and have your `FromStr` implementation delegate to `new()`.
  - `FromStr + .parse()` is the Rust community standard for "string → validated domain type" conversions.
- Use typed representations instead of untyped arrays (e.g. `DynamicImage` not `Vec<u8>` for images)
- Arguments convey meaning through types (`C-CUSTOM-TYPE`) — don't take a bare `bool` or `Option` parameter whose meaning is opaque at the call site (`f(true, false)`); use a two-variant enum (`Overwrite::Yes`/`No`). This is the argument-side mirror of "never return `bool` for success" below.
- **A function hands back what it produces through its return type (`C-NO-OUT`).** A function that
  fills a `&mut Vec` its caller passes hides its output among its arguments, and its result depends
  on what the collection already held. A recursive helper is the usual offender: have each call
  return its own `Vec`, and `extend` the caller's with it. The exception is data the caller already
  owns and means to modify, such as a buffer reused as in `Read::read`, or an allocation that
  profiling shows matters.
- **A constructor leaves its arguments unchanged.** Write `new(points: Vec<Point>)`, never
  `new(mut points: Vec<Point>)`. Build what the value holds through an iterator, such as
  `points.into_iter().sorted_by_key(...)` from `itertools`, rather than changing the argument.
- Eagerly derive common traits (`C-COMMON-TRAITS`, `C-DEBUG`) — `Debug, Clone, PartialEq, Eq, Hash, Default` wherever they apply, and every public type implements `Debug`.
- **A span of time a person writes is human-readable, never a count of seconds or minutes.** A
  flag, a config value, or a recipe argument for a duration, an interval, or an age takes text
  such as `30s`, `10m`, or `4h`, read by the `humantime` crate. Name the flag for what it
  measures, `--poll-interval` rather than `--poll-interval-secs`, since the unit travels with the
  value.
- Represent missing/not-set/disabled data that is expected and valid with `Option<T>` (`None`) — never with sentinel values like `0`, `-1`, or empty strings to encode absence. Use `Result::Err` when the absence instead represents an invalid state the caller should propagate with `?`
- Errors (`C-GOOD-ERR`): structured [thiserror](https://docs.rs/thiserror/latest/thiserror/) enums for library/domain code, where callers match on outcomes. At a binary's `main`/orchestration layer a type-erased error (`Box<dyn std::error::Error>`) is acceptable — nobody matches on it, a human reads it.
  - Functions that can fail must return `Result<T, E>`, never `bool` for success/failure
  - Enums used as return types must only contain success variants; failure cases belong in the `Err` side of a `Result`. For example, a `verify()` function should return `Result<VerifyResult, E>` where `VerifyResult` has `Match`/`NotFound`/`Mismatch` (all valid outcomes) — not a `Failed` variant baked into the enum
- Module structure: different kinds of things (schemas, layers) belong in their own module with their own tests
- We should aim to keep `lib.rs` files below 300 lines (found via a command like `find . -name "lib.rs" | grep -v "target" | xargs wc -l`). Any `lib.rs` file going above this limit should trigger us to apply other rules, for example related to extracting modules, that will allow us to split into into logical chunks.
- Cross-crate models go in a `shared` crate's `lib.rs`
- **Import a type directly from the crate that owns it; don't re-export it through an intermediary to keep an old path alive.** When a type's home is `shared` (or any crate), consumers write `use shared::Foo` directly. Do **not** add a `pub use shared::Foo` to some middle crate just so an existing `middle_crate::Foo` import keeps compiling — that hides where the type really lives and couples consumers to the wrong crate. We control every crate in this workspace, so it is fine (and preferred) to break an internal cross-crate import path when a type moves to its proper home: update the call sites to import from the new owner in the same change. A re-export is only justified when it is a deliberate, documented part of *that* crate's own public API — never as a compatibility shim.
- Keep shared/library types as pure data types — don't add policy or business-logic methods to them. Policy logic belongs in the crate that owns the decision. Only inherent behaviour (formatting, parsing, construction) belongs on the type itself.
- Testing:
  - Run tests with `cargo nextest run` (via `just test` / `just test-no-docker`), not `cargo test`
  - Tests needing Docker (e.g. testcontainers) get a `_docker`-suffixed name so the `no-docker` nextest profile skips them; `just test-no-docker` is the sandbox-safe run
  - Core functionality gets inline unit tests
  - Multi-part integration gets integ tests (use captured real data)
  - Prefer high-level invariant-based tests over bespoke examples; use [proptest](https://docs.rs/proptest/latest/proptest/) for property-based tests
  - Integration tests must use real application types (e.g. `App`, `Project` impls), not test-only duplicates
  - Integration tests should exercise the public HTTP interface for both setup and assertions — avoid calling store/service methods directly as back-doors when an HTTP endpoint exists for the same operation
- Binary layout:
  - All binaries must be named files in `src/bin/` (e.g. `src/bin/finder.rs`), never `src/main.rs` or subdirectories like `src/bin/finder/main.rs`
  - Modules used by binaries live under `src/` and are exposed through `lib.rs`, not placed alongside binaries in `src/bin/`
  - A binary names no recipe, script, or other caller of it. A message states what is missing, such as `DATABASE_URL must be set`, and never how one caller supplies it. A binary that knows its caller breaks when that caller is renamed, and misleads anyone who runs it another way. Library code a binary calls and tests follow the same rule. A binary may name its own subcommands.
- **Identity-keyed maps over positionally-aligned `Vec`s for parallel/async work.** When a function takes `&[Input]` and produces one output per input, return `HashMap<Id, Output>` keyed by something derived from the input — not a `Vec<Output>` that callers zip by index. Positional alignment depends on the implementation preserving order: `futures::Stream::buffered` does today, `buffer_unordered` does not, and a `par_iter` or task-pool scheduler may not either. A future switch silently desyncs each output from its input, the bug is invisible at the call site (`scored[i]` looks correct), and only manifests as wrong downstream results. Look up by id at the call site instead — making mismatched positions structurally impossible.
- Keep feature enablement flags (e.g. `--use-redis`) separate from their configuration values (e.g. `--redis-url`). A feature's on/off switch should not be derived from whether its config happens to be present — these are independent concerns.
- **Prefer functions over macros — reach for `macro_rules!` only when you genuinely need syntax or control flow a function can't express, and the duplication it removes is actually painful.** A macro being *able* to dedup something is not reason enough. Removing repetition is not, on its own, a justification: accepting a few lines of straightforward duplication (e.g. two `tracing` calls that differ only by level and message) is almost always better than a `macro_rules!` that a reader has to mentally expand. Macros cost more than they look — worse error messages, no go-to-definition, awkward to read and refactor — so the bar is "a function provably can't do this *and* the duplication is genuinely costly", not "this is slightly repetitive".
- **Avoid `continue`.** It makes control flow indirect — the conditions for skipping live separately from the body of the loop. Prefer:
  - `Iterator::filter_map` / `filter` / `?` inside a closure for skip-on-condition patterns
  - Extract the inner body into a helper function that returns `Option<T>` and use `filter_map` over it
  - `if let Some(x) = ... { ... }` for guarded execution
  - Restructure so the loop body has a single straight-line path
- Prefer simple, readable techniques over clever ones until profiling identifies a real hotspot.
  - When the borrow checker pushes back, reach for `.clone()` first. Only escalate to tricks like `std::mem::take`, manual index loops, `RefCell`, or restructuring fields once a benchmark or trace shows the clone matters.
  - Example: in a per-tick loop that needs `&mut self` access while iterating one field, `let xs = self.xs.clone(); for x in xs { self.do_something(&x); }` beats `for x in std::mem::take(&mut self.xs) { ... }`. Both work; the clone is one line, obvious to read, and ~free for small Vecs of small values. Save the cleverness for when it's earned.
- **Derive a magic value from its name rather than embedding it.** A UUID namespace, or any other
  number or string whose value means nothing by itself, is computed from a name that says what it
  is. `Uuid::new_v5(&Uuid::nil(), b"SESSION_NAMESPACE")` shows what the namespace is and
  where it comes from. `Uuid::from_u128(0x1066_8aee_…)` shows neither. The derivation can cost a
  `const` and a computation per call. Pay that unless profiling shows the computation matters.
