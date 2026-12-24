# Switching session or tab right after Send silently discards the dictated prompt

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user finishes dictating, presses Send (or releases the key), and at once moves to another session or tab. If the
microphone has not finished closing, the prompt is thrown away without a word. A moment later the same switch would
leave a message about the upload.

## Details

Bucket: `highest`. The user pressed Send, and up to ten minutes of speech that cannot be recreated in a moment is thrown
away without a word. The window is short and its length is unknown, which does not lower the bucket.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-4/c5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-2P4J5 (`CONTRACT/voice-dictation.md`): 'Switching sessions or tabs, closing the target
tab, UI-session reset, displacement and Quit all cancel immediately.' It is under 'Discarding a recording' and does not
mention one already sent; it should say so either way.

Location: `crates/gui/farhelm-gui/src/voice/controller.rs:521`.

`Capture::stop`(`Intent::Send`) (`controller.rs:677`) hides the pill and waits for `VoiceEvent::Finished`. Until then
the audio is only in the recorder and capture.samples. `SessionPane::sync` calls `controller::cancel` when the selection
changes (`crates/gui/farhelm-gui/src/session_pane.rs:545`), and a tab switch reaches `cancel_target` through
`tab_hidden`. discard takes the capture whatever its intent and posts nothing for either. After hand-off the attachment
queue handles a switch and leaves an interruption notice.

Why it is wrong: R-MC1DX (`CONTRACT/voice-dictation.md`) says that on send the audio goes to the attachment queue and
'The usual upload progress, failures, interruption notices and file lifetime apply'. R-D30DP covers a switch after Send:
show the uploaded path or report the interruption. Its window for intervening input runs 'from when Send stops capture
(including draining the final audio buffer ...)', so the rules already treat the drain as part of sending. The user has
no way to tell the two moments apart, since the pill is gone in both.

Window: the time AudioQueueStop and AudioQueueDispose take, normally short, and unknown in practice. Verified by
reading; not run.

Fix: let a capture in Send survive a switch long enough to reach the attachment queue, which then reports the
interruption, or post a notice. Test: Send, switch session before Finished, then expect the upload or a notice.

Confidence: confirmed by source.

Possible cover: R-2P4J5 (`CONTRACT/voice-dictation.md`): 'Switching sessions or tabs, closing the target tab, UI-session
reset, displacement and Quit all cancel immediately.' It is under 'Discarding a recording' and does not mention one
already sent; it should say so either way.
