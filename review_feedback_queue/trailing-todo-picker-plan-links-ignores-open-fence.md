# `todo-picker.py` `plan_links` ignores unclosed fences, silently dropping `## Effort` links and approval guards

Reviewed commit: 99b85cd847ca22155f1cdd95147158c771b06988

## TLDR

Maintainer tooling: if a queued or landed plan file has an unclosed Markdown code fence anywhere before its `## Effort`
section, `todo-picker.py` silently treats the plan as unlinked instead of refusing it. During review that omits the
effort reassessment picker on the review page and lets `landing.py approve` delete the plan and report without requiring
`## Review of <plan>` in the effort brief.

## Details

Bucket: `other` (maintainer tooling correctness; could delete a landed plan and report without its brief review record,
though git history keeps the deleted files and the impact is confined to maintainer tooling). From the trailing review
of `9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `plan_links` calls `plans_queue._section_spans` without checking `open_fence`

Reviewer record `maintainer-todo-and-landing-scripts/f2` (finding, log line 2); location:
`scripts/todo-picker.py:245-248`.

- Reviewed commit: `0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (introduced in `99b85cd847ca22155f1cdd95147158c771b06988`,
  `#5723`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

In `scripts/todo-picker.py:241-251`, `plan_links` parses `## Effort` sections with `plans_queue._section_spans(text)`:

```python
sections = [text[start:end].partition("\n")[2].strip()
            for name, start, end in plans_queue._section_spans(text) if name == "Effort"]
if not sections:
    continue
```

`plans_queue._section_spans` (`scripts/plans-queue.py:341-354`) calls `_scan_fences(text)[0]` and discards the second
return value (`open_fence: bool`). `plans-queue.py`'s own `violations()` check (`scripts/plans-queue.py:486-553`) also
never checks `open_fence` on plan files (only `splice_problems` at `scripts/plans-queue.py:407` checks it on
`block`/`answer`/`follow-up`/`landed` inputs).

If a plan file contains an unclosed fence before `## Effort` (which sits near the end of the file, before
`## Spec compliance`), `_scan_fences` marks `## Effort` as fenced, `_section_spans` omits it, and `plan_links` hits
`if not sections: continue` and silently returns no effort link for that plan:

- When `todo-picker.py check` runs while the TODO still exists with `Effort:`, the TODO/plan mismatch
  (`entry.plan != effort.plan`) catches it. If the unclosed fence is introduced during a plan revision after the TODO is
  removed (a follow-up round, say), or if the TODO omitted `Effort:` as well, nothing catches it
  (`entry.plan in linked_plans` at `scripts/todo-picker.py:291` also sees no link).
- `landing.py review-page` (`scripts/plans-landing/landing.py:801-806, 920`) invokes `todo-picker.py efforts --review`,
  receives `{}` for that plan, skips the `recommendation` requirement, and omits the `effort:<slug>` picker.
- `landing.py approve` (`scripts/plans-landing/landing.py:809-838`) calls `require_review_record`, receives `None`, and
  proceeds to `queue approve`, deleting `plans/queue/<slug>.md` and `plans/reports/<slug>.report.md` without enforcing
  `## Review of <slug>`.

How to verify: put an unclosed ` ``` ` block ahead of `` ## Effort\n\n`efforts/connect.md` `` in `plans/queue/first.md`
and call `plan_links(queue, {'first'})`; it returns `{}` rather than raising `PickerError`.

Fix: in `plan_links`, check `_, open_fence = plans_queue._scan_fences(text)` (or check `open_fence` before
`_section_spans`) and raise `PickerError(f"{path.name}: unclosed code fence")` when `open_fence` is true, so malformed
fences fail closed instead of silently severing effort links.

### Provenance

Trailing code review of `9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `maintainer-todo-and-landing-scripts/f2` (finding), group `maintainer-todo-and-landing-scripts`, findings log line 2
