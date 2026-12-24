# Reference docs style

How docs under `docs/` (as opposed to slice docs) are written in a project.

- **Describe patterns abstractly; don't anchor rules to concrete components.** Naming
  specific crates, binaries, tables or services inside a rule ("postgres, the
  `orders` table, is landing"; "`order_poll` writes here") dates the doc as soon
  as those parts move. State the rule over the role instead: "the capture log a polling
  process appends to". Concrete examples are occasionally worth including, but they decay
  and need maintaining, so the abstract description carries the weight.
- **Name what is referred to; never point at it by position.** "The same, with `params`
  bound", "the id above", "as described below" all break the moment an item moves, and read
  as nothing to someone arriving at that item first. Name the thing, or say it in full again.
  Where a general form and a convenience form both exist, the general one carries the
  description and the convenience one refers to it by name. This holds in doc comments and
  READMEs as much as in `docs/`.
- **Use dry, impassionate language.** No colloquialism or emphasis for its own sake:
  "not allowed" rather than "not on the table"; "permitted" rather than "fine and
  expected"; "expected at this layer" rather than "the point here". Prefer plain
  declaratives ("a projected column may additionally be pre-computed") over exhortation
  ("**Always** pre-compute…").
- **State what holds now, not how it came to be known.** A reference doc is not a record of
  the work that produced it, so remove the retellings: which diagnoses were wrong before the
  right one, what an earlier estimate assumed, what a superseded workaround did. A fact that
  still constrains a decision stays — a measurement and its sample size, a reproducible
  symptom and the versions it appears in, a suspect ruled out with the evidence against it —
  but it is stated as a standing property rather than narrated as an episode. Write
  comparisons with an alternative in the present tense, since past tense turns a live
  rationale into an anecdote. The history itself belongs in the slice record.
- **A reference doc stands alone.** It never refers to a dated research doc or to a slice, by
  link or by name. A research doc disappears once what holds of it moves into reference docs, and
  a slice disappears once it completes. A reference doc restates any fact it needs from either.

- **A doc records nothing of its own history.** It can state its purpose and who it is for, where
  a reader needs that. It never says how it was produced or what it was made from, such as
  "condensed from that year's TODO list", since a reader of the doc has no use for either. This
  holds for slice docs as well.

- **Say "trait", not "port", for an interface the code depends on.** Where a project has servers or
  devices, a bare "port" reads as a network or serial port. Name the trait instead: "behind the
  `AuthStore` trait", not "behind a port".

- **Describe new behaviour in the crate's README in the same change, and ground it in sources.**
  If a change adds behaviour, the change also updates the README of the crate it lands in. Link
  the standard, specification section, or library documentation behind each claim, so a reader
  can check the claim at its source. Link to the exact section where one exists, and pin library
  docs to the version in use.

- **Link another project at its first mention.** A passage that names another of the user's
  projects, such as [bobby](https://github.com/mikemoraned/bobby), links its GitHub repository the
  first time it names it, in slice docs as in reference docs. A reader then knows which project
  is meant, and can reach it.

- **Write for a human reader, and leave Claude's environment out.** READMEs, `docs/` and slice
  docs are read by the people working here. The sandbox Claude runs in, and what it can or cannot
  reach, belongs in the project's notes under `.claude/`. A doc states what a step needs, such as
  "with the drive mounted", rather than why Claude cannot do it.

This applies to long-lived reference docs. Slice docs (`current-slice.md`,
`next-slices.md`, `completed-slices-<milestone>.md`) are a record of specific work and stay concrete. The
human-reader rule and the rule against a doc recording its own history hold for slice docs as
well, and the human-reader rule for READMEs too.
