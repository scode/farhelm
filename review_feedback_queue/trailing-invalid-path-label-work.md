# Refusing a second large batch of invalid paths rebuilds every previous error label for every file on the GUI thread

Reviewed commit: 068ebd9d7d5668a89522b7c563cc94bdec163bc7

## TLDR

Pasting many files from unsupported folders twice can stall the window while it checks for duplicate messages.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l23` at `crates/gui/farhelm-gui/src/terminal/attachments.rs:1225`.

vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs:563-595 preserves Unix path bytes. Under
crates/gui/farhelm-gui/src/, terminal/attached.rs:1692,1717,1751-1757 passes the entire list to
terminal/attachments.rs:914-933 synchronously. At :1222-1226 each incoming rejection scans every prior line and
reconstructs each older accessible name (host_text.rs:864-881 allocates a new string). Two disjoint groups of N such
paths cost N² old label constructions before control returns. Repeating the same distinct names still costs N(N+1)/2.
The parent simply appended lines. Collect incoming rejection labels and prune older matching lines once per batch,
preserving all same-batch duplicates. Verify by counting visits in the two loops.

Suggested bucket: other, uncommon bulk GUI latency.

Confidence: confirmed quadratic work by source only, no timing measurement.

Possible cover: R-FSQB0, R-EDBS2.

Proposed drop: none.
