# A recording that finishes uploading after the agent exits and restarts goes into the new draft instead of staying available for Send

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

If the agent ends during a voice upload and the editor reopens before completion, the recording and preamble can land in
the reopened draft and disappear from the recording bar. They are not automatically sent.

## Details

### Source from `reconnect/l19`

Change under review: 57f00eb361525411e117ad4d02ff49e6b5f6e9c4 admits transfers during Restart. Pre-existing completion
check from 882d219372c3d4d2c7739e587decf0503026deb9.

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:5810-5853`

CONTRACT/voice-dictation.md:350-358 R-27FD6 requires no draft change and keeping the recording with a reason when the
agent ended during upload. Trace an outstanding transfer through an observed close and replacement snapshot on the same
surface (crates/gui/farhelm-gui/src/direct_agent/tests.rs:14819-14848). Under that src directory
direct_agent/view.rs:3314-3322,5740-5745 interrupts voice and terminal/attachments.rs:1141-1159 only updates the leaving
reason. The editor reopens at view.rs:6183-6187. voice/recordings.rs:388-409 and terminal/attachments.rs:1119-1137 still
deliver success. With a visible enabled editor and spare slot view.rs:5810-5853 checks only current closure, marks
delivered (voice/recordings.rs:441-445 removes the local copy), adds the chip and prepares the preamble. Generation
mismatch prevents auto-send at :5921-5936 but does not preserve the recording. Track agent exit separately through
transfer completion and call not_sent before editing. Supervisor service/handlers.rs:2800-2825 and
service/uploads.rs:1010-1033 allow the wait through restart. A transfer already streaming also releases the lifecycle
claim at staging (:988-990).

Suggested bucket: other, the file remains uploaded and available as a chip. No lost audio or automatic submission
established. Confidence: confirmed by source assuming upload completion after editor reopens.

Possible cover: R-27FD6 explicitly distinguishes agent exit from other interruptions.

Proposed drop: none
