# Restart during the first continuation write can upload an unchanged saved recording twice

Reviewed commit: 882d219372c3d4d2c7739e587decf0503026deb9

## TLDR

After a crash just as the user adds speech, Send can make a second copy of the original recording without warning.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/l11` at `crates/gui/farhelm-gui/src/voice/recordings.rs:716-724`.

Commit `882d219372c3d4d2c7739e587decf0503026deb9` (follow-up to the saved recording writer)

Under crates/gui/farhelm-gui/src/voice/, consider an upload that succeeded while the user switched away. On Continue,
recordings.rs:506-510 retains the known path. The first new buffer queues a description without the path or uncertainty
flag before the PCM append (716-724). These are separately awaited operations (752-761, files.rs:277-296). If the app
exits after description replacement but before any whole new sample reaches disk, files.rs:365-381 recovers exactly the
previous audio with no host association. recordings.rs:115-118,386-391 uploads identical audio again. Compare R-D30DP,
CONTRACT/voice-dictation.md:309-311. Retain the prior host association with its matching sample count through the first
append, using it on recovery only if audio still matches. Check restart at the boundary between the two writes. Unlike
speech-3/l10 the two copies are identical and neither write need fail.

Suggested bucket: other, unnecessary duplicate upload

Confidence: confirmed by source for this ordering, no execution

Possible cover: R-3J7J9 allows losing the latest buffer. R-D30DP permits reupload when the host lacks the new part, but
the recovered recording has no new part.

Proposed drop: none
