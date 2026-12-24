# A dictated recording is lost for good when its upload fails or the user switches sessions

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After the user presses Send on a voice prompt, the audio exists only in the upload. If that upload fails, or the user
moves to another session before it finishes, the recording, up to ten minutes of speech, is gone. The message says the
file was not uploaded or was interrupted, but offers no retry and does not say the audio is lost.

## Details

Bucket: `highest`. Up to ten minutes of speech is user-made content that cannot be recreated in a moment, and the routes
are shipped controls. Uncertain: a one-sentence prompt can be said again, and that case alone would be `high`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-files-2/f9`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-MC1DX` says "The usual upload progress, failures, interruption notices and file
lifetime apply", which may be meant to cover this, but its text does not say the audio may be lost, or why.

Location: `crates/gui/farhelm-gui/src/terminal/attachments.rs:1019`

Surface::attach (crates/gui/farhelm-gui/src/voice/controller.rs) builds the WAV in memory and hands it to the attachment
queue. next() moves Source::Bytes into transfers.upload_bytes, which consumes it
(crates/farhelm-helm-client/src/transfers.rs). On Outcome::Failed, finished() adds only a text line. hand_over() turns
the running and queued uploads into Interrupted, which holds name, title and sent, not the bytes. The same loss for a
dropped file or a paste is mild, since the file or clipboard is still there; a recording has no other copy, and a
ten-minute WAV is about 19 MB.

Routes, all from shipped controls: press Send, then select another session while the upload runs or waits behind another
file (R-DYVZK's 'cut off by leaving its session'); the host's disk is full or the host drops during the upload; the
window's connection resets.

Rules: R-MC1DX says 'The usual upload progress, failures, interruption notices and file lifetime apply', and R-D30DP
says to report the interruption. Neither says the audio may be lost, or why. R-2P4J5 lists when a recording is discarded
and a failed upload is not on the list. R-PPJJJ keeps earlier audio for a retry after a microphone failure, so the
product treats recorded speech as worth saving there.

How to verify: follow Source::Bytes from attach() through next(), finished() and hand_over(); no copy outlives the
request.

Fix: keep a recording's bytes until its upload is acknowledged and offer retry or discard, or at least say that the
recording was discarded.

Confidence: confirmed from source, not executed.

Possible cover: R-MC1DX's 'usual upload failures apply' may be meant to cover this, but its text does not accept the
loss.
