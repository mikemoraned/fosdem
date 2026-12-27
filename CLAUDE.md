# fosdem

See [README.md](README.md) for what fosdem is, and [DEVELOPMENT.md](DEVELOPMENT.md) for the keys
and accounts it needs. This file covers how to work on it.

## Notes

The notes under `.claude/shared/memory/` come from
[claude-dev](https://github.com/mikemoraned/claude-dev), with its rules and skills. Read the
relevant note before working in its area:

- [`.claude/shared/memory/working-with-claude.md`](.claude/shared/memory/working-with-claude.md) —
  committing only on explicit instruction, staging only the files the work changed, recording each
  step as a tree until it is committed, keeping a slice's decomposition to a plan the user can
  check, keeping formatting out of feature commits, tracing a repeat to its source before
  memoising it, keeping an optimisation only once a measurement justifies it, committing a spike
  before removing it, keeping shell plain, clearing prose that states a rejected design, writing
  code for a changed design as though that design had been there from the start, keeping every
  note and setting in a repository, never in Claude Code's global memory, and verifying a change
  with an integration test, never a manual smoke test
- [`.claude/shared/memory/test-expectations.md`](.claude/shared/memory/test-expectations.md) — a
  test writes its expected values as literals, never through the code's own constants or helpers,
  and names a literal that stands for something in a test-local `const`
- [`.claude/shared/memory/docs-style.md`](.claude/shared/memory/docs-style.md) — reference docs
  are written abstractly and in dry language, a README change cites the sources behind it, and
  another project is linked at its first mention
- [`.claude/shared/memory/open-source-dependencies.md`](.claude/shared/memory/open-source-dependencies.md)
  — prefer community-governed open-source libraries and formats over a vendor's

A change to `.claude/shared/` gets a commit of its own, which `/claude-dev-push` sends to
claude-dev. Guidance for fosdem alone goes in `.claude/` outside `shared/`.

## Prose

Any turn that writes or edits prose a human reads starts by invoking both writing skills with the
Skill tool, before the first draft:

- `softaworks-agent-toolkit-writing-clearly-and-concisely`
- `technical-writing`

Prose covers the READMEs, slice docs, blog posts, commit messages, comments, page templates, and
every string in the code that a person reads, such as an error message or a CLI argument's help.
Spelling is British.

A Stop hook enforces this. [prose-gate](https://github.com/mikemoraned/prose-gate) is the gate,
`.claude/settings.json` wires it, and `just prerequisites` installs it, once per machine.

## Slices

Work is planned as slices, in `docs/`:

- `docs/current-slice.md` — the slice in progress and its remaining tasks
- `docs/next-slices.md` — upcoming slices, grouped by milestone. Each milestone is a year's
  conference, named by its year, such as `2027`
- `docs/completed-slices-<milestone>.md` — the finished slices of each milestone

`/choose-slice`, `/decompose-slice` and `/complete-slice` work on these files.

## Committing

Never `git commit` or `git push` without explicit approval. At a commit point, propose a short
message for review, and commit only once the user says to.

## Building and testing

    just prerequisites
    cargo build --release
    just test

`just test` checks the links between the docs, then runs the Rust tests.
