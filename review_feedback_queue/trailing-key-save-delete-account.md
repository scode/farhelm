# Changing accounts during sandbox deletion

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

Confirming deletion while saving another account’s key can leave the original sandbox running with no visible report of
failure. Whether sandbox identifiers can repeat across accounts is unknown.

## Details

R-B0TBS accepts suppressing late answers on a replaced key’s list, but does not authorize acting with the new key on
confirmation frozen for the prior account. Record the admission and unseen cleanup failure, without assuming ID reuse.
See `crates/gui/farhelm-gui/src/settings/tensorlake/INTERNALS.md` (R-B0TBS: A Delete from a replaced key only rereads
the new list).

### Evidence at the reviewed revision

The reviewer traced this behavior to an earlier change, c1f0ee667b7b454b0a30200cc49eb182f344c45a. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

R-B0TBS accepts suppressing late answers on a replaced key’s list, but does not authorize acting with the new key on
confirmation frozen for the prior account. Record the admission and unseen cleanup failure, without assuming ID reuse.
See `crates/gui/farhelm-gui/src/settings/tensorlake/INTERNALS.md` (R-B0TBS: A Delete from a replaced key only rereads
the new list).

### Evidence at the reviewed revision

The reviewer traced this behavior to an earlier change, c1f0ee667b7b454b0a30200cc49eb182f344c45a. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `sandboxes-1/l6` at `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:402`.

Commit `c1f0ee667b7b454b0a30200cc49eb182f344c45a`. 9a98887502508cbb1a4c667bc2ea7626d8cdcbc4 reviewed the affected
controls. Pre-existing in the range, not introduced by this commit.

Attribution update. Blame identifies the reply key capture at line 402. The narrower claim is that this guard ignores
the refusal, not that it introduced cross-account dispatch. Source only.
crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs:917-956 explicitly exercises Save followed by
confirmation. settings/tensorlake_sandboxes.rs:337-368 freezes only the row, 392-414 sends just its ID, checks the key
only upon reply and discards a refusal. crates/farhelm-helm/src/ui_channel.rs:1034-1045 orders Save before Delete.
crates/farhelm-helm/src/tensorlake/orphans.rs:198-220 reads the new key, checking a digest only for a retained cleanup.
Compare R-CYFE7 and R-0GZCQ. Prevent submission during key changes, invalidate the question when the account changes and
test that no request follows the save.

Suggested bucket: other, a silent failed cleanup in a narrow overlap. No established route to deleting different work
without IDs reused between accounts.

Confidence: confirmed by source for the lost refusal.

Possible cover: R-B0TBS addresses late answers, not admitting a stale confirmation.

Proposed drop: none
