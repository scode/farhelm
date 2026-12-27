# Startup recovery blocks all new saves and can lose a whole recording marked saved

Reviewed commit: 1c862fa6d296c7d09cb713316a7efdae3abcff27

## TLDR

Quitting while Farhelm is loading old recordings can lose everything dictated since launch, even when the bar says it
was saved.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/l5` at `crates/gui/farhelm-gui/src/voice/recordings.rs:740`.

Source trace at crates/gui/farhelm-gui/src/ bootstrap.rs:374-391 starts recovery without awaiting it before opening the
window. voice/recordings.rs:736-761 awaits voice/files.rs:318-375 reading and decoding every recording before processing
even the first new write. The collection is unlimited. New dictation is available meanwhile
(voice/controller.rs:471-524,866). Enqueue success at voice/recordings.rs:221-230,728-731 becomes Saved on this computer
at voice/overlay.rs:471-474. Quit at bootstrap.rs:421-426 and voice/recordings.rs:468-470 never flushes. Trace a large
collection still loading at quit, with no disk fault. Separate the initial file inventory from loading old samples,
service new writes independently and show pending until acknowledged. Verify with held recovery and independent writes.

Suggested bucket: highest, user speech beyond the accepted tail can disappear

Confidence: confirmed by source, timing depends on backlog and throughput, not measured

Possible cover: R-3J7J9 accepts about the last second on quit, not an unlimited wait behind recovery. R-37E83 requires
continuous saving.

Proposed drop: none
