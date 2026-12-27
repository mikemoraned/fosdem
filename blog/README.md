# blog

`blog` reads the site's blog posts from a directory of Markdown files.

## Post files

A post is a file named for its date, as `YYYY-MM-DD.md`. The date in the name is the post's
date, and the name without `.md` is its slug, as in `/blog/2026-02-02/`.

A file opens with YAML front matter, which holds the post's `title` and, optionally, its `tags`.
The Markdown after it is the post's content.

```markdown
---
title: Data Update
tags:
  - data
---

The content of the post.
```
