# Interruption drops queued microphone buffers beyond the allowed final tenth of a second

Reviewed commit: 1c862fa6d296c7d09cb713316a7efdae3abcff27

## TLDR

Switching sessions with a busy window can leave a saved recording missing several words or no recording at all. A later
Send has no way to recover them.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/l8` at `crates/gui/farhelm-gui/src/voice/controller.rs:931-957`.

Commit `1c862fa6d296c7d09cb713316a7efdae3abcff27` introduced the GUI handoff. 184406a42e4f68bcf4e44d484be29855c9f8370c
extended keeping to interruptions.

Under crates/gui/farhelm-gui/src/, voice/mod.rs:67-75 explicitly allows multiple pending audio chunks. Only the GUI task
drains them into the holder (voice/controller.rs:1152-1169,860-867). session_pane.rs:568 interrupts synchronously on a
changed selection. controller.rs:635-638 removes the capture, and 931-957 uses only its existing recording ID, dropping
the receiver task with Stream (399-405). Even a later poll requires the removed capture. If multiple 100 ms deliveries
are pending before that task runs, none survive, independently of disk speed. This includes interruption while Send
drains. Leaving the chat draft alone then is required by R-27FD6, but the retained or unattended copy is incomplete.
Check ordering between pending GUI work, the worker's independent deliveries
(crates/farhelm-desktop/src/voice.rs:851-860) and session sync. Seal and drain already queued samples into the original
capture on non-discard stops before keeping or uploading. Do not target the new draft.

Suggested bucket: highest, irretrievable audio loss. Queue depth depends on GUI scheduling.

Confidence: confirmed by source for pending events, no runtime timing observed.

Possible cover: R-2P4J5 allows about the last tenth of a second, not all accumulated chunks. R-37E83 requires keeping
delivered samples.

Proposed drop: none
