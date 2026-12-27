# Reset guarantees disagree once saving starts

Reviewed commit: 23e5bccaa9747eb5ded4f6ddfc5472e8408f6dc8

## TLDR

A window reset can leave a saved download behind. Two rules still say that resetting ends the save without mentioning
this exception.

## Details

Later fix in R-BN1BE and R-1ZM6T explicitly accepts the save surviving a reset once publication begins. That resolves
the store contradiction. R-9XT34 and R-X7G70 still state the unqualified reset guarantee and the reset test proves only
transfer abandonment. Retain that narrower wording issue. See `crates/gui/farhelm-gui/src/store/CONTRACT.md` (R-BN1BE:
Each download has its own entry), `crates/gui/farhelm-gui/src/store/CONTRACT.md` (R-1ZM6T: Dropping a waiter cancels
nothing but an attachment upload or a contents copy), `CONTRACT/file-links.md` (Summary),
`crates/gui/farhelm-gui/src/terminal/INTERNALS.md` (R-X7G70: File checks and contents copies end with their terminal,
saves don't).

### Evidence at the reviewed revision

Later fix in R-BN1BE and R-1ZM6T explicitly accepts the save surviving a reset once publication begins. That resolves
the store contradiction. R-9XT34 and R-X7G70 still state the unqualified reset guarantee and the reset test proves only
transfer abandonment. Retain that narrower wording issue. See `crates/gui/farhelm-gui/src/store/CONTRACT.md` (R-BN1BE:
Each download has its own entry), `crates/gui/farhelm-gui/src/store/CONTRACT.md` (R-1ZM6T: Dropping a waiter cancels
nothing but an attachment upload or a contents copy), `CONTRACT/file-links.md` (Summary),
`crates/gui/farhelm-gui/src/terminal/INTERNALS.md` (R-X7G70: File checks and contents copies end with their terminal,
saves don't).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `download-1/l4` at `crates/gui/farhelm-gui/src/store/CONTRACT.md:353-357`.

crates/gui/farhelm-gui/src/operations.rs:1501-1506 drops the waiting task. Trace reset during flush after EOF in
crates/farhelm-helm/src/downloads.rs:454-466,398-407. The running blocking job owns the file, and only desktop Quit
closes its registry (crates/farhelm-desktop/src/lib.rs:259). Even dropping the HTTP handler does not prevent
publication. The fake at crates/gui/farhelm-gui/src/terminal/files/tests.rs:3183-3188 proves only waiter abandonment.
Revised after reading CONTRACT/helm-connection.md:46-52 R-SWM7Z/R-EYM56. Keep the generic notice. Qualify
CONTRACT/file-links.md:64-68 R-9XT34, crates/gui/farhelm-gui/src/store/CONTRACT.md:125-126,353-357 R-1ZM6T and
terminal/INTERNALS.md:392-395 R-X7G70 to distinguish a dropped transfer from publication already underway. Existing
publication behavior, new incorrect guarantee.

Suggested bucket: other, spec and test overstatement.

Confidence: confirmed by source.

Possible cover: R-EYM56 covers the generic notice but does not settle the explicit contrary cancellation guarantee.

Proposed drop: none
