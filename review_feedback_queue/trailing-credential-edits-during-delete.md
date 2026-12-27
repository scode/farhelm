# The token field accepts edits after credential deletion is confirmed and silently drops them on success

Reviewed commit: d2cdfd6137ed1470c1af64c1dac66b467bfc7e34

## TLDR

The token field still invites a replacement paste after confirming Delete. Text entered during the wait disappears when
deletion succeeds.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `confirm-1/l12` at `crates/gui/farhelm-gui/src/settings/credentials/editor.rs:359`.

Commit `d2cdfd6137ed1470c1af64c1dac66b467bfc7e34` routes confirmation to this pre-existing pending-delete behavior.

Under crates/gui/farhelm-gui/src, settings/credentials/editor.rs:107-124,551-565 mounts an editable masked DraftInput.
drafts.rs:261-269 accepts changes. editor.rs:316-363 only sets deleting, disabling the buttons (:169-171,413-445,529)
and hiding draft dirtiness (:194-201). Success closes unconditionally via settings/credentials.rs:454-470. Compare
settings/credential_tests.rs:1473-1493, which checks only Back and Cancel during the wait. Hold the token field
read-only during Delete and restore on refusal.

Suggested bucket: other, avoidable loss of newer draft input, no evidence of additional stored data loss.

Confidence: confirmed by source, not executed.

Possible cover: R-NR1D5 waits for Delete on close. R-7HPJ6 guards closing answers and page Saves, neither authorizes
dropping input after an explicit Delete. Pre-existing behavior in the changed path.

Proposed drop: none
