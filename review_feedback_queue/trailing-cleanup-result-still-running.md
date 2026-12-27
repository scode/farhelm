# Cleanup still described as running after failure

Reviewed commit: 3311a5b196a2b7cad39cfda4f4e135e1c556008a

## TLDR

Refresh can show that sandbox cleanup failed alongside an earlier message saying cleanup is still running.

## Details

Later fix in R-VB603 retires the notice after a subsequent successful empty Refresh. Deliberate readability delay on the
first read does not explain or accept contradictory running wording after Refresh shows a failure. Keep that narrower
claim. Leftover-cleanup-message-never-clears concerns containers before Refresh. See
`crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md` (R-VB603: What the leftover-sandbox list keeps).

### Evidence at the reviewed revision

Later fix in R-VB603 retires the notice after a subsequent successful empty Refresh. Deliberate readability delay on the
first read does not explain or accept contradictory running wording after Refresh shows a failure. Keep that narrower
claim. Leftover-cleanup-message-never-clears concerns containers before Refresh. See
`crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md` (R-VB603: What the leftover-sandbox list keeps).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `sandboxes-1/l16` at `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:422`.

Commit `3311a5b196a2b7cad39cfda4f4e135e1c556008a` directs users to Refresh but inherits persistent refusal display.

Source only. Additional verification. The existing test at tensorlake_sandbox_tests.rs:586-592 actually supplies the
failed snapshot, then immediately clicks Retry which clears the notice before checking. Inspect before that click.
tensorlake_sandboxes.rs:599-662 appends the notice even beside None found.
crates/farhelm-helm/src/tensorlake/orphans.rs:363-380 returns present-tense status.
crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:422-426 stores it as a refusal. Neither the automatic nor
manual answer at 278-301 updates it. At 653-658 it remains unqualified until a new question at 333 or account reset
at 221. Follow tensorlake_sandbox_tests.rs:562-571 with a snapshot containing a failed cleanup for that ID or a
successful empty list. Retire the pending notice once a newer snapshot resolves that ID, preserving unrelated refusals.

Suggested bucket: other, contradictory status.

Confidence: confirmed by source.

Possible cover: R-F17SX concerns focus. The 504 response itself meets the wording requirement.

Proposed drop: none
