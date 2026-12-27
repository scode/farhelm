# Quit may leave a staging folder after a failed save

Reviewed commit: 9b4974773b40de3535e9f7964984376befedcd18

## TLDR

If marking a download or checking its mark fails just as Farhelm quits, the staging folder may remain.

## Details

Later fix removes the old extra probe link and thus that staged-copy example. Early marking or lookup refusal can still
precede locking, leaving the ordinary Quit directory-cleanup question. R-M10FN exempts crashes and forced quits only.
Persistent debris falls outside the rare glitch filter. See `crates/farhelm-helm/src/downloads.rs`
(NativeSave::publish), `CONTRACT/file-links.md` (R-4NRBB: Saved files are marked as downloaded).

### Evidence at the reviewed revision

Later fix removes the old extra probe link and thus that staged-copy example. Early marking or lookup refusal can still
precede locking, leaving the ordinary Quit directory-cleanup question. R-M10FN exempts crashes and forced quits only.
Persistent debris falls outside the rare glitch filter. See `crates/farhelm-helm/src/downloads.rs`
(NativeSave::publish), `CONTRACT/file-links.md` (R-4NRBB: Saved files are marked as downloaded).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `download-1/l9` at `crates/farhelm-helm/src/downloads.rs:386-398`.

crates/farhelm-helm/src/downloads.rs:375-398 returns before taking the lock on marking refusal. The mixed-drive branch
has created an extra link named link. Dropping the stream removes its own name, leaving TempDir to remove the directory
and any link. The last Arc decrements its strong count to zero before executing TempDir destruction. If paused there,
cleanup at :29-42 cannot upgrade the weak registration at :331. crates/farhelm-desktop/src/lib.rs:258-259,861-865
signals shutdown without joining. crates/gui/farhelm-gui/src/bootstrap.rs:421-435 describes the Mac process exit, so the
destructor need never finish. Compare the explicit locked drop at downloads.rs:409-412. Route early refusal cleanup
through the same exclusion or keep registration valid until removal finishes. This adds an early exit on a healthy drive
to an existing ownership limitation.

Suggested bucket: other, staging debris on close.

Confidence: confirmed by source for directory cleanup race, extra file depends on mixed drive support. No execution.

Possible cover: R-KE4A4, R-NVVVC. R-M10FN covers crash and force-quit only.

Proposed drop: none
