# scripts/spec-for --since suppresses a real INDEX-to-SUMMARY escalation when a bookkeeping file is also added in that module

Reviewed commit: def75d93bf55f560968bc35fdfe54e605babf18a

## TLDR

When a follow-up edit after a spec-compliance review both adds a `[[bookkeeping]]` file (such as a
`website/docs-notes.d/` note or changelog fragment) and changes a spec rule in a way that escalates that same module's
`CONTRACT.md` from `INDEX` to `SUMMARY` under the same blast-radius reason, `scripts/spec-for --diff --since` drops the
escalated contract from `newly_routed` and from the `(newly routed since ...)` tag.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### scripts/spec-for --since suppresses a real INDEX->SUMMARY tier escalation from newly_routed when a bookkeeping file is also added in that module

Reviewer record `agent-host-and-spec-docs-tooling/f3` (finding, log line 7); location: `scripts/spec-for:3350-3363`.

- Reviewed commit: `def75d93bf55f560968bc35fdfe54e605babf18a` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

- In `scripts/spec-for:2331,2362,2375`, `resolve()` emits the exact same reason string
  (`implements changed part <name>`, `depends on changed <mod>`, `participant of changed <shared>`) whether the affected
  module's `CONTRACT.md` is routed at `INDEX` or promoted to `SUMMARY` (`direct = True`).
- Suppose `<base>..<prev>` edits a rule in `CONTRACT/<part>.md` (or a depended-on `CONTRACT.md` or `SHARED/` file) that
  does not directly hit module `M`, so `r_prev` lists `M/CONTRACT.md` at `INDEX` with reason
  `implements changed part <part>`.
- Suppose `<prev>..<head>` then (a) edits another rule in that same `CONTRACT/<part>.md` that `M` directly cites or
  enforces — promoting `M/CONTRACT.md` from `INDEX` to `SUMMARY` under the same reason string — and (b) adds a
  `[[bookkeeping]]` file in `M` (e.g. `website/docs-notes.d/gotcha.md` or `releasing/changelog.d/entry.md`), placing `M`
  in `bookkeeping_only_owners` (`scripts/spec-for:3309`).
- In `resolve_diff_since` (`scripts/spec-for:3335-3363`), `M/CONTRACT.md` has `is_escalated = True`,
  `head_reasons = ["owner", "implements changed part <part>"]`, and `prev_reasons = {"implements changed part <part>"}`,
  so `new_reasons = ["owner"]`.
- `is_bookkeeping_only_expansion` (`scripts/spec-for:3354-3359`) checks only
  `bool(new_reasons) and not is_remapped and not is_pin_widened and all(is_bookkeeping_owner_reason(entry.path, r) for r in new_reasons)`,
  which evaluates to `True` because the only _new_ reason string is `"owner"`. Line 3360 then sets
  `is_newly_routed = False`, hiding the real `INDEX -> SUMMARY` escalation from `newly_routed` and
  `(newly routed since ...)`.
- Verification: trace `resolve_diff_since` on a two-step diff where commit 1 edits an uncited rule in a part implemented
  by `website`, and commit 2 edits a rule cited by `website/CONTRACT.md` in that same part plus adds
  `website/docs-notes.d/note.md`; `scripts/spec-for --json --diff <base>..<head> --since <prev>` returns
  `newly_routed: []`.
- Fix: determine whether `entry` would still be newly routed or escalated without the bookkeeping-only paths (for
  example, record on `Entry` the highest tier granted by non-bookkeeping reasons, or compute the non-bookkeeping diff
  resolution when `bookkeeping_only_owners` is non-empty and treat an entry as bookkeeping-only expansion only if it did
  not also escalate or enter via non-bookkeeping paths).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `agent-host-and-spec-docs-tooling/f3` (finding), group `agent-host-and-spec-docs-tooling`, findings log line 7
