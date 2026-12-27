---
name: claude-dev-push
description: Send this project's commits to `.claude/shared/` to claude-dev, then pull claude-dev straight back
user-invocable: true
disable-model-invocation: true
---

This skill sends the project's changes to `.claude/shared/` to
[claude-dev](https://github.com/mikemoraned/claude-dev)'s `main`. Run every command from the
repository root.

Invoking it approves the push, and the pull that follows it. A push copies each commit message
into claude-dev, so a commit that touches `.claude/shared/` holds nothing else.

## Steps

1. **Check that the working tree is clean** with `git status --porcelain`. If it lists anything,
   stop and name the files to the user.
2. **List what goes.** Fetch claude-dev's `main`, split the project's copy, and show the user the
   commits that claude-dev lacks:

       git fetch https://github.com/mikemoraned/claude-dev main
       git log --oneline FETCH_HEAD..$(git subtree split --prefix=.claude/shared)

   If the list is empty, stop, since nothing goes. Each listed commit carries the message of a
   project commit. If one of those project commits also changes a file outside `.claude/shared/`,
   stop and name it, since its message would reach claude-dev describing changes that claude-dev
   never receives.
3. **Push:**

       git subtree push --prefix=.claude/shared https://github.com/mikemoraned/claude-dev main

   The push splits the project's whole history, so it can take minutes. If claude-dev rejects
   the push because its `main` has moved on, run `/claude-dev-pull`, then start this skill again.
4. **Pull straight back** by following `/claude-dev-pull`. Without this pull, the next pull
   reports a conflict on changes that the project already holds.
5. **Report** the commits pushed, and the commit the pull made.
