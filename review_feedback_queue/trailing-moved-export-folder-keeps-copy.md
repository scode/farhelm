# Moving the destination directory during export leaves a hidden copy behind on quit

Reviewed commit: 533f3a6f4732136cc11008ac68dba136d07ece99

## TLDR

Renaming the folder containing an in-progress export can leave a partial file behind even on normal quit. It may contain
the credentials the user chose to include.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `config-1/l1` at `crates/farhelm-helm-client/src/transfers.rs:881`.

Commit `533f3a6f4732136cc11008ac68dba136d07ece99` (incomplete cleanup)

Source only. crates/farhelm-desktop/src/lib.rs:254-260 calls cleanup.
crates/farhelm-helm-client/src/transfers.rs:850-884 tracks the original pathname only. An ordinary folder rename during
write or sync preserves the file in that folder but makes the original path absent. Cleanup ignores NotFound, and lines
927-953 also remove by the old name and forget it after failure. Compare the existing mid-write test with a changed
parent name. Retain an open parent directory and unlink the temporary basename relative to it on failure and quit. No
startup sweep needed.

Suggested bucket: highest, because the retained copy can contain unencrypted credentials. No third-party access assumed.

Confidence: confirmed by source.

Possible cover: R-BX66A allows crash or force-quit leftovers only. An ordinary folder rename requires neither filesystem
damage nor aliasing (R-DCCV6, R-GKP1N).

Proposed drop: none
