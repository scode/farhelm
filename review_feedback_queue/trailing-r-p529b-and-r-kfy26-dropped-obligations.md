# Spec text: tightening R-P529B and R-KFY26 dropped 504 carry-on and Restart-with obligations

Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223

## TLDR

No runtime bug, but tightening `R-P529B` and `R-KFY26` summaries in `#5463` dropped 504 carry-on and Restart-with
obligations that were not present in their detail sections.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Tightening R-P529B (session_list/CONTRACT.md) and R-KFY26 (CONTRACT/sessions-restart.md) dropped 504 carry-on and Restart-with obligations without moving them to detail

Reviewer record `spec-mod-gui/l4` (finding, log line 7); location:
`crates/gui/farhelm-gui/src/session_list/CONTRACT.md:149`.

Closing lead l4 after auditing all 19 files in commit 26f15b72e18f8c6c420a73599f9c97acb5a7d223. Alongside f1 (`R-PQBQ7`)
and f2 (`R-QHC43`/`R-X7A0R`), two further rules lost obligations that lived only in `## Summary` without being moved
into `## Rules` (all other edited rules in commit 26f15b72 preserved their full obligations in `## Rules` or cited
rules). Reviewed commit: 26f15b72e18f8c6c420a73599f9c97acb5a7d223 Suggested bucket: other Confidence: confirmed
proposed_drop: none possible_cover: none Caveats: Existing tests
(`a_504_at_the_bound_is_not_a_failure_but_a_refusal_shows` and
`restart_with_starts_the_replacement_when_nothing_was_saved`) remain unchanged; the defect is spec-text loss when
tightening summaries without migrating detail. TLDR: Two further spec rules lost requirements when their summaries were
shortened: environment-session Delete after a 504 carry-on no longer specifies suppressing immediate whole-environment
Delete and late remaining-session counts, and Claude's missing-transcript Restart fallback no longer specifies that
Restart with runs the replacement launch's start command rather than the old session's. Details:

1. `crates/gui/farhelm-gui/src/session_list/CONTRACT.md:149-151` and `438-446` (`R-P529B`): Commit
   `26f15b72e18f8c6c420a73599f9c97acb5a7d223` shortened the summary from "On the 504 that says Delete carries on, the
   desktop drops the pending operation and follows pushes, offering no immediate whole-environment Delete and no late
   count." to "on a 504 carry-on, drop the pending op and follow pushes (detail)." However,
   `### R-P529B: Environment session Delete on the wire and after a 504` (`lines 438-446`) never mentions 504 carry-on,
   dropping the pending operation, suppressing immediate whole-environment Delete (for both sandboxes and containers;
   `R-6T8VQ` covers only sandboxes and does not cover late counts), or suppressing late remaining-session counts.
2. `CONTRACT/sessions-restart.md:23-25` and `174-191` (`R-KFY26`): Commit `26f15b72e18f8c6c420a73599f9c97acb5a7d223`
   shortened the summary from "Restart runs the session's start command (Restart with: the replacement launch's) and
   clears the capture (R-XV9Y4)" to "Restart runs the start command and clears capture silently (R-XV9Y4)". Neither the
   new summary nor `### R-KFY26` (`lines 174-191`) states that for `Restart with`, it runs the replacement launch's
   start command rather than the original session's start command (even though
   `restart_with_starts_the_replacement_when_nothing_was_saved` is listed in `enforced_by`). Verification: Inspect
   `crates/gui/farhelm-gui/src/session_list/CONTRACT.md:149-151,438-446` and
   `CONTRACT/sessions-restart.md:23-25,174-191` against `26f15b72e18f8c6c420a73599f9c97acb5a7d223~1`. Fix: Add the 504
   carry-on behavior (dropping the pending operation, following pushes, offering no immediate whole-environment Delete
   and no late count) into `### R-P529B`, and add `(Restart with: the replacement launch's start command)` into
   `### R-KFY26`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-mod-gui/l4` (finding), group `spec-mod-gui`, findings log line 7
