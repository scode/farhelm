# Recorder API promises crash safety before the disk writer has seen the samples

Reviewed commit: 1c862fa6d296c7d09cb713316a7efdae3abcff27

## TLDR

The recorder interface tells implementers that every delivered buffer survives a crash, including buffers still in
memory.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/f3` at `crates/gui/farhelm-gui/src/voice/mod.rs:83`.

crates/gui/farhelm-gui/src/voice/mod.rs:82-84 and 127-129 guarantee delivery is saved. Compare controller.rs:1152-1166
and recordings.rs:721-761 where the event must still be polled and the write applied. Even without l5, the last buffer
can disappear, and without a folder all samples disappear. Limit the comments to worker handoff and cite R-3J7J9 and
R-37E83 for actual durability. Verify by tracing the two queues before disk completion.

Suggested bucket: other, inaccurate public interface contract

Confidence: confirmed from source

Possible cover: R-3J7J9 explicitly allows tail loss, which contradicts these comments.

Proposed drop: none
