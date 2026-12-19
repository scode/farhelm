# `todo-picker.py` `parse_bucket` malformed-link check misses bold-before-colon labels (`**Plan**:` / `**Effort**:`)

Reviewed commit: 99b85cd847ca22155f1cdd95147158c771b06988

## TLDR

Maintainer tooling: a TODO entry that bolds the word before the colon (`**Plan**: `plans/queue/x.md`.` or
`**Effort**: `efforts/x.md`.`) bypasses `todo-picker.py`'s malformed-link check and is silently treated as an unplanned
or unlinked ordinary item.

## Details

Bucket: `other` (maintainer tooling correctness; could offer an already-assigned or effort-linked TODO as ordinary
unplanned work). From the trailing review of
`9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `parse_bucket` detectors check `[*]*` only after the colon, not before it

Reviewer record `maintainer-todo-and-landing-scripts/f3` (finding, log line 3); location:
`scripts/todo-picker.py:156,160`.

- Reviewed commit: `0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (widened in `99b85cd847ca22155f1cdd95147158c771b06988`,
  `#5723`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

In `scripts/todo-picker.py:155-163` (widened in `99b85cd847ca22155f1cdd95147158c771b06988` to catch Markdown-bolded
labels like `**Plan:**` tested in `scripts/test-todo-picker.py:89`):

```python
plan = PLAN_REF.search(text)
assignments = re.findall(r"\bPlan:[*]*\s*`?plans/queue/", text)
if assignments and (not plan or text[plan.end():] or len(assignments) != 1):
    raise PickerError(f"{bucket}: {key}: expected one final Plan reference after all nested bullets")
effort = EFFORT_REF.search(text)
links = re.findall(r"\bEffort:[*]*\s*`?efforts/", text)
if links and (not effort or len(links) != 1
              or text[effort.end():].strip() != (plan.group() if plan else "")):
    raise PickerError(f"{bucket}: {key}: expected one Effort reference before any Plan assignment")
```

The `[*]*` wildcard appears only after the colon (`Plan:[*]*`), not before it. In Markdown,
`**Plan**: `plans/queue/x.md`.` and `**Effort**: `efforts/x.md`.` (closing the bold span before the colon) are just as
common as `**Plan:**`. For those inputs:

- `PLAN_REF.search(text)` / `EFFORT_REF.search(text)` returns `None`.
- `assignments` / `links` returns `[]` because `Plan**:` does not match `Plan:[*]*`.
- `parse_bucket` silently records `plan=None` / `effort=None` instead of raising `PickerError`.
- `skeleton` then offers an already-planned TODO for duplicate planning, or offers an effort step as an ordinary
  unlinked item without enforcing the one-step-per-effort or open-status constraints.

How to verify: call ``parse_bucket("## Immediate\n- **Item.** **Plan**: `plans/queue/x.md`.", "Immediate")`` or
``parse_bucket("## Immediate\n- **Item.** **Effort**: `efforts/x.md`.", "Immediate")``; both return an `Entry` with
`plan=None, effort=None` instead of raising `PickerError`.

Fix: match optional emphasis markers on both sides of the colon in both detector regexes:
`r"\bPlan[*_]*:[*_]*\s*`?plans/queue/"`and`r"\bEffort[*_]*:[*_]*\s*`?efforts/"`, and add a test case alongside
`**Plan:**` in `scripts/test-todo-picker.py`.

### Provenance

Trailing code review of `9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `maintainer-todo-and-landing-scripts/f3` (finding), group `maintainer-todo-and-landing-scripts`, findings log line 3
