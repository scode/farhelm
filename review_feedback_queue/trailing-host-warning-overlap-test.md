# Wrapped host test can pass with a folder list covering the warning

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A folder suggestion could hide the advice for correcting a path and the test would still pass.

## Details

Review report launcher-1/f1 on f7ebad1dcc7dd26ef82ceb82ce49c9b43569c944

crates/gui/farhelm-gui/src/launcher/wake_tests.rs:1515–1541 claims coverage of both list placements. The check only
requires the anchor to reach past the address and the list to miss the input. view.rs:3017–3028 puts a gap before the
warning. An anchor ending inside that gap would meet both assertions even if suggestions below the input covered the
warning. Check actual warning bounds against the anchor and list, including the last line, and preserve the existing
wrapped-host premise.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
