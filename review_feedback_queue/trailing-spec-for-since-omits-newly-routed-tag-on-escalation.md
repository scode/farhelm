# Maintainer tooling: spec-for --diff --since omits newly-routed tag on tier escalation with unchanged reason

Reviewed commit: dd26ac5fb09be20aa5e63c28d858fb1e070935dd

## TLDR

Maintainer tooling only: `scripts/spec-for --diff --since` omits the `(newly routed since <prev>)` marker when an
already-listed spec escalates to a fuller tier under the same routing reason.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### spec-for --diff --since omits the (newly routed since <prev>) reason tag when a path escalates tier with an unchanged reason string

Reviewer record `spec-for-routing/f2` (finding, log line 5); location: `scripts/spec-for:3311`.

Reviewed commit: dd26ac5fb09be20aa5e63c28d858fb1e070935dd (interaction verified at
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: other (maintainer tooling correctness bug; not user-facing
per review_feedback_queue/AGENTS.md Priority buckets) Confidence: confirmed proposed_drop: none possible_cover: none
Caveats: Triggered in `--diff <base>[..<head>] --since <prev>` when an entry already present in `r_prev` at `INDEX` tier
escalates to `SUMMARY` tier in `r_head` with the exact same reason string (for example,
`implements changed part <name>`, `depends on changed <mod>`, or `participant of changed <path>` promoted from `INDEX`
to `SUMMARY` when `<prev>..<head>` edits a rule directly cited or enforced by that module) and `inter_res` has already
inserted that entry into `delta_entries` at `SUMMARY` tier. The root omission (`if not pairs and is_remapped:` missing
`is_escalated`) was introduced in `dd26ac5fb09be20aa5e63c28d858fb1e070935dd` and became reachable once
`INDEX`->`SUMMARY` same-reason blast-radius promotion landed (cross-group interface with `spec-for-disclosure`). TLDR:
When a follow-up edit escalates an already-routed contract or implementer from rule-index tier to full summary tier
without changing its reason text, `spec-for --diff ... --since <prev>` lists the file in `newly_routed` and the top
note, but omits the `(newly routed since <prev>)` tag from the entry's own reason in both the human listing and JSON
`entries[].reason`. Details: In `scripts/spec-for`, `resolve_diff_since` (lines 3303-3320 at
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`; lines 2746-2763 in `dd26ac5fb09be20aa5e63c28d858fb1e070935dd`) merges each
changed `r_head` entry into `delta_entries`. When `entry.path` is already in `delta_entries` (placed there by
`inter_res` at `SUMMARY` tier) and `entry.tier` equals `existing.tier` (both `SUMMARY`), execution takes the `else:`
branch at line 3307: `pairs = [(r, mark(r)) for r in new_reasons]` `if not pairs and is_remapped:`
`    pairs = [(head_reasons[0], tagged_primary)]` When `is_escalated` is True (`r_prev` had `INDEX`, `r_head` has
`SUMMARY`) and the reason string is identical (`implements changed part X`, `depends on changed Y`, or
`participant of changed Z`), `new_reasons` is empty and `is_remapped` is False, so `pairs` stays empty and
`existing.reason` is never updated with `(newly routed since <prev>)` even though `entry.path` was appended to
`newly_routed` at line 3289. `.agents/spec-compliance-review.md` (Tier 1b, line 495) tells delta reviewers to check
`<base>..<head>` against every file marked `(newly routed since <prev>)`, so the missing tag on the listing row and JSON
entry contradicts both the top note/`newly_routed` array and `--summaries` output (which tags by membership in
`newly_routed`). How to verify: Edit a product part in `base..prev` touching only a rule not cited/enforced by
implementer `M` (`r_prev` lists `M/CONTRACT.md` at `INDEX` with `implements changed part <name>`). In `prev..head`, edit
a rule in the same part that `M` directly cites or enforces (`inter_res` and `r_head` list `M/CONTRACT.md` at `SUMMARY`
with the same reason string). Run `spec-for --json --diff base..head --since prev`: `M/CONTRACT.md` appears in
`newly_routed`, but its entry's `reason` lacks `(newly routed since <prev>)`. Fix: Change line 3311 from
`if not pairs and is_remapped:` to `if not pairs and (is_remapped or is_escalated):` (and similarly handle `is_new_path`
if reachable).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-for-routing/f2` (finding), group `spec-for-routing`, findings log line 5
