---
paths:
  - "**/docs/completed-slices*.md"
  - "**/docs/current-slice.md"
  - "**/docs/research/*.md"
---

# Slice Documentation Rules

- **Each completed-slices doc is append-only history**: never edit existing slice entries. Only add new entries when archiving a completed slice.
- **Milestones group the slices in next-slices.md**: a milestone is a `# Milestone: <name>`
  heading, then a `## Target` stating what its slices achieve together, then its `## Slice:`
  blocks. Slices with no milestone sit under `# Unassigned`, the last heading in the doc. To
  move a slice into a milestone, out of one, or between two, move its whole block and change
  nothing inside it.
- **A slice is chosen only from a milestone**: a slice under `# Unassigned` moves into a milestone
  before it can be chosen.
- **The current slice names its milestone**: `current-slice.md` holds a `Milestone: <name>` line
  under its heading, naming the milestone the slice was chosen from.
- **Each milestone has its own completed-slices doc**: a finished slice is archived to
  `docs/completed-slices-<milestone>.md`, where `<milestone>` is the milestone's name lowercased,
  with each run of spaces turned into a hyphen. `V1 MVP` becomes `completed-slices-v1-mvp.md`.
- **A doc names a slice rather than linking to it**: a slice moves from `next-slices.md` to
  `current-slice.md`, and on to a completed-slices doc, so a link to it goes stale. A research
  doc, for example, writes `the slice "<name>"`.
- **Checking off a task in current-slice.md**: just flip `[ ]` to `[x]`, leaving the task text as written. Don't append a summary of what you changed or where — the diff and commit history already record that. Add a note only when it conflicts with the task as written (e.g. you did it differently than described) or meaningfully enriches it (a decision or caveat a future reader needs).
- **A task with subtasks is ticked last**: a parent stays `[ ]` until every subtask under it is
  `[x]` or `[-]`. Work that produces subtasks, such as a review that finds refactors, is a task of
  its own, ticked when it is done, with the subtasks under a new parent.
- **Sections the work adds**: a slice starts with the sections
  [`decompose-slice`](../skills/decompose-slice/SKILL.md) gives it. Three more appear as the
  work runs, each only once there is something to put in it:
  - `Investigation` — what chasing a symptom established, and the evidence for it.
  - `Observations` — what a run or a field trip showed, dated where the date matters.
  - `Pending refactors` — a deferred refactor that belongs to no task group, unticked. It sits
    after `Tasks`. A refactor that belongs to a group goes into that group as a task.
- **Task checkbox states**: `[ ]` = todo, `[x]` = done, `[-]` = moot/cancelled (no longer worth doing — e.g. superseded, or the premise was refuted). Use `[-]` rather than deleting or striking through the task, and add a short note saying why it's moot.
