---
name: complete-slice
description: Archive the current slice to its milestone's completed-slices doc
user-invocable: true
---

This skill is shared across apps. All `docs/…` paths below are **relative to the
current working directory**, so it operates on the slice docs of whichever app you're
running in (e.g. `apps/lookout/docs/…` when run from `apps/lookout`). Run it from an
app dir that has a `docs/` with the three slice files.

## Steps

1. **Read** `docs/current-slice.md`, and the milestone its `Milestone:` line names. If it has no
   such line, ask the user which milestone the slice belongs to.

2. **Archive current slice to its milestone's doc**, `docs/completed-slices-<milestone>.md`, named
   as the slices rule describes. If that doc does not exist yet, create it with the heading
   `# Completed Slices: <milestone name>`.
   - Take the content of `docs/current-slice.md` and convert it to a condensed summary matching the style already used in the project's completed-slices docs:
     - A heading with the slice name
     - A **short** prose summary of what was built and any key decisions or observations made
         - **Hard cap: 300–400 words total**, including the intro paragraph. This applies regardless of how much work the slice contained — bigger slices mean *more aggressive* trimming, not a longer summary.
         - Each bullet should be ~1–2 sentences. If you find yourself writing `(1) … (2) … (3) …` inside one bullet, that's a sign the bullet is doing too much — pick the headline outcome and drop the rest.
         - Don't preserve investigation detail from the slice doc: specific metric values, dated observations, intermediate hypotheses, file names, and code-level identifiers belong in `current-slice.md` and git history, not the archive. Keep at most one headline number per bullet when it's load-bearing (e.g. "cut R2 ops by 95%").
         - **Don't reference the slice doc's internal structure** — no "Group 0/1/…", "Phase N", "§N", "H1–H8", or task/PR numbers. These label *where* work sat in the working doc, not *what* was built, and they're meaningless once the slice doc is gone. Summarise by outcome and group bullets by theme, not by the doc's groups.
         - Do mention any new crates introduced / deleted — those are durable architectural facts. Method-level changes are not.
     - No individual checkbox items — summarise by outcome
   - Append this summary to the end of the milestone's doc.

3. **Clear `docs/current-slice.md`** (leave the file existing): replace its entire contents with a placeholder indicating no active slice, e.g. a `# Current Slice` heading plus a line noting there is none.

4. **Archive finished milestones:** In `docs/next-slices.md`, find each `# Milestone:` heading
   with no `## Slice:` under it, and ask the user whether that milestone is done. For each one
   that is:
   - Append it to the end of its own doc, `docs/completed-slices-<milestone>.md`, as
     `## Milestone: <name>`, followed by its Target.
   - Remove its heading and Target from `docs/next-slices.md`.

5. **Report** what you did: which slice was archived, which milestones were archived, and any other special steps taken not mentioned above
