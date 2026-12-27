# Case-insensitive volumes leave the staged-copy test with only one independently removable copy

Reviewed commit: 5ece02f30c63e222fd0371531ec18a09aca98e96

## TLDR

On a case-insensitive volume, this test can pass without checking that one sweep deletes multiple matching copies.

## Details

The corrected finding concerns weaker coverage on case-insensitive drives. The independent check agreed to retract only
the claim that cleanup would fail the test.

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `credentials-1/f1` at `crates/farhelm-common/src/files.rs:1814–1850`.

In crates/farhelm-common/src/files.rs:1814–1826,1833–1850 the uppercase name meant to survive and one lowercase name
meant for removal use the same UUID. On a case-insensitive, case-preserving volume they alias. The uppercase spelling
remains in the expected inventory and the final read at 1850 checks token itself. The earlier claim that correct cleanup
necessarily fails the test is retracted. Independent review agreed with that correction but disagreed with setting aside
the remaining coverage gap. Only the independently generated copy at 1835 exercises deletion on those volumes. Use a
different UUID for the uppercase name so both matching copies are distinct.

Suggested bucket: other

Confidence: confirmed by source for the stated filesystem semantics. No execution.

Possible cover: review_feedback_queue/FILTER.md, “A finding with an established lesser consequence beside an
unestablished stronger one does not match”. Retracting the failure claim leaves the test limitation intact.

Proposed drop: none
