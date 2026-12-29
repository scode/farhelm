# Changelog fragments

How a PR leaves a pending release-note draft under `releasing/changelog.d/`. Release curation (turning fragments into
`CHANGELOG.md`) is in `releasing/.agents/changelog.md`.

## When a PR adds, edits, or removes a fragment

`releasing/changelog.d/` holds one file per pending change. A PR whose title type is `feat`, `fix`, `perf`, `style`, or
`revert`, or whose type carries `!`, adds a fragment in the same commit as the change, without asking; the agent writes
it. A PR of any other type adds one only when its change has a user-facing effect.

- A `fix` or `feat` that amends work not yet released (a follow-up to an unreleased PR) edits that PR's fragment instead
  of adding a second entry; the curation sweep counts an edited fragment as coverage.
- A `revert` of something that shipped in a stable release gets a fragment; a revert of something that never shipped
  only removes the original's fragment.

The file name is a free mnemonic (`cursor-launch.md`, `fix-detach-notification.md`); nothing parses it, and `README.md`
there is not a fragment.

## Format and front matter

```
---
kind: added
---

Cursor is a harness choice in the session launcher (launch only: Farhelm does not track or resume its conversations).
```

Use a leading `---` YAML-style front matter block (a `---` line directly under text is a setext heading in Markdown, and
a leading block is the shape Markdown tools treat as metadata).

- `kind:` is one of `breaking`, `added`, `changed`, `fixed`, `removed`, or `none`. It names the category the entry lands
  in (the full list's, and the highlights' too when highlighted: `fixed` maps to Fixed in the full list and Fixes worth
  highlighting in highlights).
- `none` records a required-type commit that was considered and has nothing user-facing; its body explains why, so
  curation can tell an intentional omission from a missing fragment. A change whose only effect on users is that remote
  hosts must be updated to match, such as a protocol version bump, is `none`, not `breaking`.
- Optional `pr: 123` (or `pr: 123, 456`) claims PR numbers when a fragment is written after its change merged, or covers
  several PRs at once. A fragment added in the change's own commit needs no `pr:`, because the sweep pairs it with the
  commit that added it.

## Writing the body

Read `releasing/EDITORIAL_GUIDANCE.md` for the maintainer's wording rules before drafting. Write for someone running
Farhelm: name features as the UI or CLI names them, say what changed for them, and leave out internal mechanics.

The first paragraph is the entry candidate; further paragraphs supply context for curation. Write one paragraph per
physical line (`releasing/changelog.d/*.md` is excluded from dprint wrapping). Err toward including caveats, except that
the release cannot be downgraded from, which no entry mentions. When a draft rests on a guess (for example, a PR with no
description), say so in the body so the curator verifies it.

Fragments are drafts, not final text: they are not reviewed at PR time, and release-time curation rewrites them.

## Validation

Run `python3 releasing/check-changelog.py format` after adding or editing a fragment.
