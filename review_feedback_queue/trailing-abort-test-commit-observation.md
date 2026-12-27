# The pre-commit abort test cannot tell whether a commit was sent anyway

Reviewed commit: a86a766350eea83bf3cf61f20b9619a2eaf1061e

## TLDR

The test can miss an unnecessary commit after the supervisor already cancelled an upload.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/f3` at `crates/farhelm-helm/src/client.rs:9282`.

Commit `a86a766350eea83bf3cf61f20b9619a2eaf1061e` (new assertion)

crates/farhelm-helm/src/client.rs:9266-9289 waits for UploadAborted then asserts unpublished with “no commit was sent”.
The peer reader is never checked. Without the early return at :4788-4792, the biased request at :4811 can enqueue a
commit before wait_ended returns the same reason with unpublished true because end.by_supervisor is true at :4822-4824.
All assertions still pass. Check the peer stream up to a subsequent ordered control or inspect request registration to
prove the no-send claim. The reason and publication outcome checks themselves do discriminate.

Suggested bucket: other, test precision only.

Confidence: confirmed from source.

Possible cover: none.

Proposed drop: none.
