# Maintainer tooling: spec-for --diff --since mishandles pinned_rules widening and merging

Reviewed commit: 7906f215b668d4e4bce472f7e6ae5010ca2d0353

## TLDR

Maintainer tooling only: `scripts/spec-for --diff --since` can drop newly pinned rules or base-only pin text and
duplicate reason strings when merging `implements_rules` deltas.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `spec-for --diff --since` mishandles `pinned_rules` widening and merging (drops newly routed pins/base-only pin text and duplicates tagged/untagged reasons)

Reviewer record `spec-for-disclosure/l2` (finding, log line 10); location: `scripts/spec-for:3305`.

Revision (Turn 3): adding sub-defect 3 (duplicate untagged/tagged reason twins when `is_pin_widened` routes through
`merge_entry(delta_entry)` at `scripts/spec-for:3305-3306`, confirmed from cross-group check with `spec-for-routing`).
Sub-defects 1 and 2 remain confirmed unchanged.

Reviewed commit: 7906f215b668d4e4bce472f7e6ae5010ca2d0353 Suggested bucket: other (harm is confined to maintainer
spec-routing tooling, not shipped product code or user data; no bucket uncertainty) Confidence: confirmed (established
directly from source in `scripts/spec-for:3150-3171`, `3273-3322`) proposed_drop: none possible_cover: none Caveats:
Sub-defect 1 triggers in `--diff <base>[..<head>] --since <prev>` when an `INDEX`-tier product part is routed by the
interdiff (`prev..head`) with a narrower `pinned_rules` subset than `base..head` requires while `r_prev` already held a
superset (or unpinned full-part index) and `prev..head` added a new routing edge (e.g. a front-matter-only
`implements`/`implements_rules` edit). Sub-defect 2 triggers when merging pinned rules across revisions where a pinned
rule was deleted from `head` (or the part file was deleted in `head`). Sub-defect 3 triggers whenever `is_pin_widened`
is true for an `INDEX` path already present in `delta_entries` at `INDEX` from `inter_res`. TLDR: During follow-up
spec-compliance review passes (`spec-for --diff ... --since <prev>`), a product part flagged as newly routed can
silently stay narrowed to only the interdiff's pinned-rule subset (hiding newly required rules or the full part index),
drop the text of a pinned rule removed at `head`, or duplicate untagged reasons alongside their
`(newly routed since <prev>)` twins in `also`. Details:

1. Narrow `delta_entries` not widened when `is_pin_widened` is false (`scripts/spec-for:3273-3322`):
   - `is_pin_widened` compares `entry.pinned_rules` (from `r_head`, `base..head`) against `prev_entry.pinned_rules`
     (from `r_prev`, `base..prev`).
   - At line 3305, when `entry.path` is already in `delta_entries` (e.g. inserted from `inter_res` at `INDEX` with
     `pinned_rules=(<rule-1>,)`), `merge_entry(delta_entry)` is only called if
     `TIER_RANK.get(entry.tier, 0) > TIER_RANK.get(existing.tier, 0) or is_pin_widened`.
   - If `r_prev` already held `(<rule-1>, <rule-2>)` (or unpinned `()`) and `prev..head` both edited a `pin_a` file
     (`<rule-1>`) and made a front-matter-only edit adding `implements_rules = [<rule-2>]` or
     `implements = ["sessions"]` on another module touched in `base..prev`, `is_pin_widened` is `False` while
     `new_reasons` marks the part `newly_routed`. Execution enters `else` (lines 3307-3320), updating reasons only and
     leaving `existing.pinned_rules`, `index_text`, `index_bytes`, and `detail_bytes` narrowed to `(<rule-1>,)` (where
     `<rule-1>` and `<rule-2>` are synthetic fixture rule IDs as in `scripts/test-spec-for.py`).
2. `merge_entry` drops base/prev-only pinned rule text (`scripts/spec-for:3150-3168`):
   - Unlike `merge_base` (`scripts/spec-for:2565-2582`), which preserves lines from `entry.index_text` for rules in
     `merged_pinned` absent from `head_spec.rules`, `merge_entry` calls `render_spec_index(head_spec, merged_pinned)`
     without `missing_in_head` preservation (and leaves `existing.index_text` untouched when `head_spec is None`).
3. `is_pin_widened` duplicates untagged reasons and their `(newly routed since <prev>)` twins in `also`
   (`scripts/spec-for:3305-3306`, `3169-3171`):
   - When `entry.path` is already in `delta_entries` at `INDEX` from `inter_res` (e.g. `prev..head` edited both
     `crates/pin_a/src/lib.rs` and `crates/pin_b/src/lib.rs`, inserting
     `existing.reason = "rules pinned by crates/pin_a (<rule-1>)"` and
     `existing.also = ["rules pinned by crates/pin_b (<rule-2>)"]`) and `is_pin_widened` is `True`, line 3305 calls
     `merge_entry(delta_entry)`.
   - Because `TIER_RANK[INDEX] == TIER_RANK[INDEX]`, `merge_entry` skips the tier-upgrade replacement and runs lines
     3169-3171, appending `delta_entry.reason` and `delta_entry.also` (the `(newly routed since <prev>)`-tagged twins)
     onto `existing.also` without replacing the untagged originals in place — directly violating the deduplication
     invariant stated at lines 3308-3309. How to verify: Add unit tests in `scripts/test-spec-for.py`
     (`PinnedRulesAndScopedBlastRadiusTest`) covering (a) the `base..prev` superset + `prev..head` narrow interdiff +
     front-matter-only pin/implements edit, (b) merging a pinned rule deleted in `head`, and (c) `prev..head` editing
     `pin_a` + `pin_b` (so `is_pin_widened` is true with `CONTRACT/sessions.md` already in `delta_entries`) and checking
     `also_reasons` has no duplicate untagged/tagged twins. Fix: Separate pinned-rule widening from tier replacement at
     `scripts/spec-for:3303-3320`: only call `merge_entry(delta_entry)` when
     `TIER_RANK.get(entry.tier, 0) > TIER_RANK.get(existing.tier, 0)`; in the equal-or-lower-tier branch, widen
     `existing` via a shared helper whenever
     `existing.tier == INDEX and entry.tier == INDEX and existing.pinned_rules and (not entry.pinned_rules or not set(entry.pinned_rules).issubset(set(existing.pinned_rules)))`,
     and apply in-place reason tagging for `new_reasons` plus `head_reasons[0] -> tagged_primary` when `is_pin_widened`
     (or `is_remapped`) holds. Share `merge_base`'s `missing_in_head` index-rendering helper with `merge_entry` (and
     append missing `- R-...` lines from `entry.index_text` when `head_spec is None`).

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-for-disclosure/l2` (finding), group `spec-for-disclosure`, findings log line 10
