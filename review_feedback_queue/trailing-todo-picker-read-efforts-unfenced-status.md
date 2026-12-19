# `todo-picker.py` `read_efforts` scans whole effort briefs unfenced, breaking on quoted `Status:` lines

Reviewed commit: 5867552b5ddff2639586acc33b4e16d1400cffd4

## TLDR

Maintainer tooling: an effort brief that quotes any line starting with `Status: ` (for example in a fenced code block,
log excerpt, or review note) breaks TODO picking, board checks, review-page generation, and plan approval for that
effort — and conversely a brief missing its header `Status:` line falsely adopts a quoted `Status: open` from a code
block.

## Details

Bucket: `other` (maintainer tooling correctness; no security or user data-loss impact). From the trailing review of
`9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `read_efforts` runs an unfenced `^Status: ` regex over the entire brief

Reviewer record `maintainer-todo-and-landing-scripts/f1` (finding, log line 1); location: `scripts/todo-picker.py:224`.

- Reviewed commit: `0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (introduced in `5867552b5ddff2639586acc33b4e16d1400cffd4`,
  `#5722`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

In `scripts/todo-picker.py:216-231`, `read_efforts` extracts the brief's disposition by running an unfenced regex across
the entire file:

```python
title = re.match(r"# (.+)", text)
statuses = re.findall(r"^Status: (.*)$", text, re.MULTILINE)
if (not re.fullmatch(r"[a-z0-9][a-z0-9-]*", path.stem) or not title or not title[1].strip()
        or len(statuses) != 1 or statuses[0] not in ("open", "paused", "finished")):
    raise PickerError(f"invalid effort {path.name}: check slug, title and Status per efforts/AGENTS.md")
```

By contrast, `plan_links` directly below it (`scripts/todo-picker.py:245-248`) was updated in
`99b85cd847ca22155f1cdd95147158c771b06988` to use `plans_queue._section_spans(text)` specifically so fenced examples
cannot collide with Markdown metadata.

Two failure modes follow from scanning the whole brief unfenced:

1. **False refusal**: `efforts/AGENTS.md` instructs agents to keep significant findings and `## Review of <plan>`
   decisions in the brief. Any fenced code block or quoted output containing a line starting with `Status: ` (an HTTP
   header, `systemctl` snippet, monitor log excerpt, or example brief) makes `len(statuses) > 1` and raises
   `PickerError("invalid effort ...")`. That fails `todo-picker.py check`, `todo-picker.py efforts`,
   `landing.py review-page`, and `landing.py approve` for the linked plan, and causes `todo-picker.py skeleton`
   (`scripts/todo-picker.py:626-633`) to strip all effort steps across every bucket.
2. **False acceptance**: if a brief omits its top-level `Status:` header (violating `efforts/AGENTS.md`: "Start with
   `# <title>`, a blank line and one `Status: open` line") while quoting `Status: open` inside a fenced block or body
   section, `read_efforts` silently accepts the quoted text as the effort's disposition.

How to verify: construct a brief containing `# Example\n\nStatus: open\n\n```\nStatus: 200 OK\n```\n` and call
`read_efforts` (raises `PickerError`), or `# Example\n\n```\nStatus: open\n```\n` (silently returns
`disposition='open'`).

Fix: parse the brief's lines with `plans_queue._scan_fences(text)` (rejecting an unclosed fence), or require
`Status: <value>` in the brief's opening header before the first `## ` section (ignoring fenced lines) while still
rejecting duplicate unfenced `Status:` lines in the header.

### Provenance

Trailing code review of `9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `maintainer-todo-and-landing-scripts/f1` (finding), group `maintainer-todo-and-landing-scripts`, findings log line 1
