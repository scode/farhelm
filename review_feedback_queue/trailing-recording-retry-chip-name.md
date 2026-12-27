# Retrying an already uploaded recording labels the chat chip with a different file name

Reviewed commit: 882d219372c3d4d2c7739e587decf0503026deb9

## TLDR

Chat can offer to remove voice-2.wav when the recording actually going to the agent is voice-1.wav.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/l12` at `crates/gui/farhelm-gui/src/terminal/attachments.rs:1127-1134`.

Under crates/gui/farhelm-gui/src, send the first recording, hide the chat tab while uploading
(direct_agent/view.rs:2560-2568,5747-5751), then return with draft text and retry. The same queue increments its naming
counter again at terminal/attachments.rs:989-994. voice/recordings.rs:386-387 returns the original path without using
this new name. terminal/attachments.rs:1127-1134 emits the new name alongside the old path.
direct_agent/view.rs:5766,6045-6049,9088-9098 shows that name visually and to assistive technology, while :4146 sends
the old path and :9534-9538 labels the sent recording by that path. Use the landed basename for a reused recording and
check both labels with the same view retained. The counter predates this change, the cached result path does not.

Suggested bucket: other, misleading attachment identity, actual bytes still correct.

Confidence: confirmed from source assuming an initially unused voice-1.wav name. No runtime observation.

Possible cover: R-MQKCY covers the sent label, not a different draft label.

Proposed drop: none

Discovery: The retry name is moved from Queued to Running at terminal/attachments.rs:1048-1064 and recovered at
:1119-1123. Blame confirms :1129-1133 belongs to 882d219372, independent of the later supersede call.
direct_agent/tests.rs:11118 onward exercises the hidden-view setup.
