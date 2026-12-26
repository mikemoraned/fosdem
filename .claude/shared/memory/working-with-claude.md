# Working with Claude

Corrections and confirmed working practices, beyond what CLAUDE.md already states.

## Committing

Only run `git commit` after an explicit instruction to commit ("commit this", "please
commit"). Approval to *do* a task — "yes", "proceed", "next task" — is not approval to
commit its result: finish the work, propose a pithy commit message, and stop.

Even after an instruction to commit, expect the diff to be reviewed first. An instruction to
commit covers only a diff the user has seen. When code went in after the last diff shown, or
none was shown, show what the commit holds and wait. If a commit has already been made and
review was wanted, `git reset --soft HEAD~1` puts it back as staged changes rather than
discarding it.

Stage by path, naming each file the work changed, and never with `git add -A` or `git add .`.
The working tree can hold files the user is writing, such as an untracked dated doc, and a
blanket add commits them. Before committing, compare `git status --short` with the files the
work touched.

Keep mechanical churn out of feature commits. When `cargo fmt` would touch files a change
never went near, stash the work, commit the formatting on its own, then restore and
continue.

Work that runs ahead of approval can still land as one commit per step. After each step,
record the working tree as a tree object through a scratch index. That commits nothing and
leaves the real index alone:

```sh
GIT_INDEX_FILE=<scratch>/step.index git read-tree HEAD
GIT_INDEX_FILE=<scratch>/step.index git add <the paths the work touched>
GIT_INDEX_FILE=<scratch>/step.index git write-tree
```

The last command prints the tree's hash. Once the user approves the commits, `git read-tree
<hash>` loads a step into the real index for `git commit`. Each tree holds every step before
it, so commit the steps in order. If `HEAD` moves first, as when another session commits
polls, rebuild each tree on the new `HEAD`.

## Decomposing a slice

A decomposition plans a slice, and leaves the solving to the slice's tasks, so the user can judge
each step as it lands. On 2026-11-03, a re-run of `/decompose-slice` measured the store, ran a
throwaway preview of several predictors, and rebuilt the slice around the results. The user had no
way to assess any of it, and reverted it.

- Keep the plan small enough to read and check, and build it up from scratch in steps.
- Ask the user rather than measure. Where a decision depends on a number, make measuring it a task.
- Change only the current slice. Another slice's text stays as written unless the user asks.
- Write in plain words. "The chosen settings" says what "operating point" says, without the jargon.

## Memos and caches

A memo that saves much time shows that something upstream repeats work. Find why the same input
comes back, and remove the repeat there. Keep a memo only where no upstream change removes the
repeat. On 1 November 2026, a memo of country lookups saved 156 s, and its repeats came from a read
that joined each polyline's text onto every leg.

## Optimisations

Keep a speed or memory change only once a measurement shows it is worth its code. Before a change
is proposed, time a release build of the old and new binaries over the real store, back to back,
with `/usr/bin/time -l`, and compare the peak memory footprint as well as the time. Another
application holding memory can double a run's time, so run the two versions under the same
conditions. Then lay out the gain against the code it adds, and let the user decide. On
9 November 2026, a change that saved 100 s of a re-derive but added 0.9 GB was reverted, as was
one that saved 0.27 GB of 2.97 GB. A change that cut matching's peak from 15.2 GB to 2.0 GB, and
removed code, was kept.

## Spikes

Throwaway code written to answer a question — does this library accept this shape, does
this round-trip — is **committed and then removed in a later commit**, not deleted before
committing. The question, the code that answered it and the answer then sit in the
history, where the next person to ask the same question can find them. A spike deleted
before it is committed leaves only its conclusion, with no way to check the conclusion.

Say in the spike commit message what is being asked; say in the removing commit what the
answer was.

## Memory

Every memory belongs in a source repo: a project's own notes in its `.claude/memory/`, and notes
that hold in any project in claude-dev's `memory/`. None goes in Claude Code's external memory
under `~/.claude/projects/`. That covers project knowledge, working preferences, and corrections
alike. A note in a repo is reviewed in a diff, shared with whoever else works there, and kept in
step with the code it describes. A note outside the repos gets none of that, so a note found
there moves into its repo.

Claude Code's configuration follows the same rule. Rules, skills, and settings live in each
project's `.claude/`. Outside the repos sits only what a machine needs to run Claude Code.

## Verifying a change

Verify a change with an integration test, never with a manual smoke test such as a server started
in the background and probed with `curl`. A smoke test is thrown away, fails at random, and leaves
no regression cover. An integration test is committed, and runs again on every change.

The test boots the real application, such as on an ephemeral `TcpListener`, and drives it
through its public interface with a real client. A seam that runs anywhere, such as a trait with an
in-memory implementation, is preferred over a dependency on Docker. A test that does need Docker
carries the `_docker` suffix, so a run without Docker skips it.

## Reference docs

See [docs-style.md](docs-style.md).

## Shell

Keep shell plain: a recipe runs commands in sequence, with at most a simple `if`. When a recipe
starts to need arrays, parameter-expansion tricks, or workarounds for a shell's version, move
the logic into Rust or Python. macOS ships bash 3.2, so a construct that works in a newer bash
can fail there. One example: under `set -u`, bash 3.2 rejects an empty array as unbound.

## Rejected designs

When a review rejects a design, correct or remove every uncommitted doc and comment that still
states it. Do it before reporting the review, not in a later rewrite. Prose reads as current: a
README left for a later rewrite once described a credential-ID leak the review had already
rejected.

## Changing a design

A change of design leaves the code as it would read had the new design been there from the start.
An adapter from the new shape back to the old keeps the diff small, but hides the new design.

On 26 December 2026, a flag that took an optional path became a switch and a path. The user
rejected `args.video_content_dir.filter(|_| args.include_video_content)`, which rebuilt the old
`Option`, as indirect. The replacement checks the switch first, and reads the path only once the
switch is on.

## Where notes live

Corrections and confirmed working practices live in the repository. A note for any project goes in
`.claude/shared/`, and one for the project alone goes in its own `.claude/`. A new note is a change
to a file there, reviewed and committed like any other. Claude Code's global memory, under
`~/.claude/projects/`, holds none of them. That directory stays on one machine, outside every
clone. On 26 December 2026, the user stopped Claude writing a note there.
