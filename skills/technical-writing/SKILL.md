---
name: technical-writing
description: Use when writing or editing technical text — READMEs, docs, runbooks, release notes, error messages, API references — or when asked to simplify, de-slop, or clean up technical writing.
---

# Technical Writing

Apply the Google Technical Writing courses and ASD-STE100 Simplified Technical English. You know both; the rules below are the ones you break by default.

**Before drafting:**

- Classify each passage: procedural (instructions, imperative mood) or descriptive (explanations). Do not mix them.
- Pick ONE term per concept and use no other anywhere, headings included: check/verify/confirm/validate → one; config/configuration/settings → one; run/execute/invoke → one; error/issue/failure → one.

**While drafting:**

- Hard caps: 20 words per procedural sentence, 25 per descriptive. Inline code counts as one word. Em-dash and semicolon splices count against the cap.
- Condition before command: "If the build fails, read the log." Never the reverse.
- Numbered lists are for ordered steps only, each starting with an imperative verb.
- The first paragraph states what the document covers and who it is for.
- Banned: should (write "must", or state the fact), ensure ("make sure that"), simply, just, easily, may/might/could ("can"), semicolons, "note that".
- Never change code, identifiers, commands, flags, paths, config keys, or quoted errors.

**Self-check before delivering (not optional):**

1. Count your three longest sentences. Over cap → split.
2. Search for each banned word. Fix every hit.
3. Search for the synonyms you did not pick. Replace every hit.
4. Every "if" and "when" starts its sentence.
