# claude-dev

The rules, skills, and notes for Claude Code that hold in any project. Each project commits a copy
at `.claude/shared/`, kept in step with `git subtree`, so every clone and worktree works as checked
out. Guidance for one project stays in that project's own `.claude/`.

This README is for anyone adding claude-dev to a project, or changing what it holds.

## What it holds

- `rules/`: rules Claude Code loads, each always or for the paths its `paths:` names.
- `skills/`: skills, each in a directory of its own.
- `memory/`: notes on working practice, which a project's `CLAUDE.md` indexes.
- `doclinks.toml`: the links in these files that [doclinks](https://github.com/mikemoraned/doclinks)
  ignores, each with its reason.

Every project copies all of it, so it holds nothing else.

## Adding it to a project

From the project's repository root:

1. Add the copy, into a project that has no `.claude/shared/` yet:

       git subtree add --prefix=.claude/shared https://github.com/mikemoraned/claude-dev main --squash

2. Link the rules, so Claude Code loads them:

       ln -s ../shared/rules .claude/rules/shared

3. Link each skill into `.claude/skills/`:

       ln -s ../shared/skills/<name> .claude/skills/<name>

4. Index each note in `memory/` in the project's `CLAUDE.md`, with a link to
   `.claude/shared/memory/<note>.md` and a line on what it covers.
5. Commit the links and the `CLAUDE.md` change together.

The writing rules require two skills before any prose is drafted.
[prose-gate](https://github.com/mikemoraned/prose-gate) is a Stop hook that blocks a session which
changed prose without invoking them. Its README covers installing it and wiring it in.

doclinks checks that the links between these files resolve. doclinks skips a dotted directory, so
a project passes `.claude/shared` to it as a root of its own, beside the project's own docs.

## Keeping it in step

Two of its skills keep a project's copy in step, and run only when invoked:

- `/claude-dev-pull` brings in claude-dev's changes, and links any new skill into
  `.claude/skills/`.
- `/claude-dev-push` sends the project's changes to claude-dev, then pulls straight back.

A push copies each commit message into claude-dev. A change to `.claude/shared/` therefore gets a
commit of its own, which touches no other file.

## Skills from elsewhere

- `technical-writing` is from
  [rnorth/technical-writing](https://github.com/rnorth/technical-writing) at `d52ef92d`, under the
  MIT licence its directory holds.
- `softaworks-agent-toolkit-writing-clearly-and-concisely` is from
  [joshuadavidthomas/agent-skills](https://github.com/joshuadavidthomas/agent-skills), under the
  MIT licence, as its own README credits.
