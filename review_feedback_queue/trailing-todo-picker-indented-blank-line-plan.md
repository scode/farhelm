# `todo-picker.py` `parse_bucket` rejects a valid `Plan:` assignment followed by a whitespace-only indented line

Reviewed commit: d3d605418de972b4b96aa1d32073325852a0b108

## TLDR

Maintainer tooling: if a TODO entry ending in `Plan: `plans/queue/<slug>.md`.` is followed by a blank line containing
two or more spaces (for example before `dprint fmt` strips trailing whitespace), `todo-picker.py` rejects the valid
assignment with a misleading "expected one final Plan reference after all nested bullets" error.

## Details

Bucket: `other` (maintainer tooling correctness; spurious parse failure on unformatted `TODO.md` before `dprint` runs).
From the trailing review of `9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `line.startswith("  ")` runs before `line.strip() == ""` and `text[plan.end():]` omits `.strip()`

Reviewer record `maintainer-todo-and-landing-scripts/f4` (finding, log line 4); location:
`scripts/todo-picker.py:157,179-185`.

- Reviewed commit: `0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (introduced in `d3d605418de972b4b96aa1d32073325852a0b108`,
  `#5721`, and kept in `5867552b5ddff2639586acc33b4e16d1400cffd4`, `#5722`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

In `scripts/todo-picker.py:182-185`:

```python
elif current is not None and line.startswith("  "):
    current.append(line)
elif current is not None and line.strip() == "":
    continue
```

Because `line.startswith("  ")` is checked before `line.strip() == ""`, a blank line containing two spaces (`"  "`) is
appended to `current` as a continuation line. When `flush()` builds `text` (`scripts/todo-picker.py:149`):

```python
text = " ".join(part.strip() for part in current)
```

the stripped empty string at the end produces a trailing space on `text` (for example,
``"**Item.** Plan: `plans/queue/x.md`. "``).

Then at `scripts/todo-picker.py:157`:

```python
if assignments and (not plan or text[plan.end():] or len(assignments) != 1):
    raise PickerError(f"{bucket}: {key}: expected one final Plan reference after all nested bullets")
```

Unlike the `Effort:` check five lines below (`text[effort.end():].strip()` at `scripts/todo-picker.py:162`),
`text[plan.end():]` does not call `.strip()`, so the trailing `" "` is truthy and raises `PickerError`.

How to verify: call ``parse_bucket("## Immediate\n- **Item.** Plan: `plans/queue/x.md`.\n  \n", "Immediate")``; it
raises `PickerError("Immediate: Item.: expected one final Plan reference after all nested bullets")`.

Fix: check `elif current is not None and line.strip() == "":` before
`elif current is not None and line.startswith("  "):` (or filter `if part.strip()` when joining `current`), and use
`text[plan.end():].strip()` consistently with line 162.

### Provenance

Trailing code review of `9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `maintainer-todo-and-landing-scripts/f4` (finding), group `maintainer-todo-and-landing-scripts`, findings log line 4
