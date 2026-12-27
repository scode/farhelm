# GUI bootstrap controls whether queued uploads start at Quit but omits the transfer interruption rule

Reviewed commit: 4bf393c9e39aa2d8d7bb916d33008e971e5d7f50

## TLDR

Future reviews of quitting the desktop app can miss the promise to interrupt outstanding transfers.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/f1` at `crates/gui/farhelm-gui/CONTRACT.md:6-7`.

crates/gui/farhelm-gui/src/bootstrap.rs:415-423 now marks recordings as quitting before teardown, directly determining
whether voice/recordings.rs:349-367 starts queued transfers. CONTRACT/attachments.md:79,322 R-W5BYY specifically cites
the queued-recording quit test. The owning GUI manifest at crates/gui/farhelm-gui/CONTRACT.md:6-7 pins R-D30DP and later
R-DYVZK but neither implements attachments nor pins R-W5BYY. Add the narrow pin per Manifest honesty. The separate
desktop module already implements attachments.

Suggested bucket: other, review routing only.

Confidence: confirmed by source.

Possible cover: R-D30DP references R-W5BYY but is not its manifest declaration.

Proposed drop: none
