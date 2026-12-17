# Docs refresh notes

Optional notes left by regular code or spec PRs for the next dedicated docs refresh (`website/.agents/refreshing.md`).

Regular changes never edit user-facing documentation pages under `website/src/content/docs/` (`website/AGENTS.md`,
"Regular changes do not edit docs pages"). Most PRs need no note here either: the docs refresh reads `git log`,
`CONTRACT/`, and `releasing/changelog.d/` on its own.

Add a note (`<mnemonic>.md`, never `README.md`) only when a change introduces a subtle gotcha, non-obvious behavioral
shift, hidden caveat, or cross-cutting nuance that a docs writer looking at the diff and `CONTRACT/` could easily miss.

## What to write

Write brief factual pointers only:

- What behavior changed and what a user could be tripped up by.
- Where to look in the code or specs (file paths, rule IDs, commit or PR context), and which docs area it probably
  affects.

Do **not** draft user-facing documentation copy here. The docs writer uses these notes strictly as leads to go inspect
the code and specs and author the documentation fresh — never as text to copy into the site.

## Lifecycle

A full docs refresh (`website/.agents/refreshing.md`) reads every note file here and deletes the consumed notes in the
same commit that advances `refreshed_through`.
