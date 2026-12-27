# Chat can auto-submit a second voice prompt while the same session still shows an unfinished upload

Reviewed commit: 4bf393c9e39aa2d8d7bb916d33008e971e5d7f50

## TLDR

After switching away and returning, a later dictation can go straight to the agent ahead of a recording still uploading
instead of waiting in the draft.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-3/l16` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:5854`.

Under crates/gui/farhelm-gui/src, trace session_pane/tests.rs:3645-3670 with the first reply still pending when
returning from the shell tab. voice/controller.rs:635-637,947-953 removes capture and starts voice/recordings.rs:347-366
outside the view queue. The same session reports uploading at :568-590. A new take is allowed (controller.rs:485-525),
with a fresh generation at direct_agent/view.rs:5717-5719. Transfers run independently
(crates/farhelm-helm-client/src/transfers.rs:439-440 and crates/farhelm-supervisor/src/service/uploads.rs:858-870). If
the second finishes first, terminal/attachments.rs:1119-1136,904-905 leaves the view count zero. In an empty ready
editor direct_agent/view.rs:5847-5863 can thus auto-submit despite R-27FD6 (CONTRACT/voice-dictation.md:353-356). Check
the session holder for any other unfinished upload, excluding the completing ID, and keep the second prompt as a draft.
No need to insert the first into that draft.

Suggested bucket: other, unintended automatic submission with a pending recording.

Confidence: confirmed by source for this order. No execution.

Possible cover: R-F8PMQ describes draft lifetime but does not exempt unfinished uploads outside the view. R-2P4J5 keeps
the first out of the editor.

Proposed drop: none

Discovery: At direct_agent/view.rs:5760 the current recording has already been removed via voice/recordings.rs:443-445
before voice_prompt checks the guard. Counting any remaining upload for that session is sufficient. send_prompt at :4133
onward takes completed chips and does not add an app-wide upload check.
