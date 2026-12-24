---
name: claude-dev-pull
description: Bring claude-dev's changes into this project's `.claude/shared/`, and link any new shared skill into `.claude/skills/`
user-invocable: true
disable-model-invocation: true
---

This skill brings [claude-dev](https://github.com/mikemoraned/claude-dev)'s `main` into the
project's copy at `.claude/shared/`. Run every command from the repository root.

Invoking it approves the commits it makes. It makes no other commit, and pushes nothing.

## Steps

1. **Check that the working tree is clean** with `git status --porcelain`. If it lists anything,
   stop and name the files to the user, since `git subtree pull` refuses a dirty tree.
2. **Pull:**

       git subtree pull --prefix=.claude/shared https://github.com/mikemoraned/claude-dev main --squash \
         -m "pull claude-dev"

   If the pull reports a conflict, stop and show the user the conflicted files. Leave the merge
   unresolved, for the user to decide.
3. **Link each new shared skill.** For each directory in `.claude/shared/skills/` with no entry
   of the same name in `.claude/skills/`, run
   `ln -s ../shared/skills/<name> .claude/skills/<name>`.
4. **Remove each link whose skill has gone.** A link in `.claude/skills/` that points into
   `../shared/skills/` but no longer resolves is removed with `git rm`.
5. **If steps 3 or 4 changed anything**, stage only those links and commit them as
   `link the skills claude-dev added or removed`.
6. **Report** the commits claude-dev brought in, from the squashed commit's message, and any skill
   linked or unlinked.
