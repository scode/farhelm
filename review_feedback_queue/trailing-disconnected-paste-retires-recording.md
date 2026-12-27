# Terminal delivery deletes the local recording even when a disconnect drops the queued paste

Reviewed commit: 882d219372c3d4d2c7739e587decf0503026deb9

## TLDR

The host can have the audio while the agent gets no prompt and the user loses the bar for retrying delivery.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-1/l6` at `crates/gui/farhelm-gui/src/terminal/attached.rs:1991`.

Commit `882d219372c3d4d2c7739e587decf0503026deb9` (speech-3 follow-up)

crates/gui/farhelm-gui/src/terminal/attached.rs:1988-1991 calls send_user then delivered immediately. Lines 1437-1464
lead to crates/farhelm-helm-client/src/terminal.rs:321-324, which queues input without a result. R-GTBE3 explicitly
drops input for ended attachments. When the stream ends after the UI check but before the input is written,
voice/recordings.rs:443-445,555-561 has already removed the retry and scheduled file deletion. R-3J7J9 defines delivery
to require the prompt in the terminal. session_pane/tests.rs:3834-3854 inspects fake input, not actual delivery. Track
completion on that attachment and retain the known upload for explicit retry on failure or uncertainty.

Suggested bucket: high, lost submission and retry, host copy remains

Confidence: confirmed by source and stream contract only

Possible cover: R-GTBE3 requires dropping stale input, not forgetting the recording

Proposed drop: none

Synthesis: Same defect as speech-3/l2 and upload-1/l4. Consolidate under speech-3/l2, which traces the worker selection
and drop branches. upload-1/l15 is distinct, addressing dismissal of unrelated path messages when an existing upload is
reused. Confirmed the distinction in source. crates/farhelm-helm-client/src/terminal.rs:906-916,1011-1018 ignores input
on the wrong attachment or during reconnect. Independently, voice/recordings.rs:386-409 returns a known path without
starting a transfer and terminal/attachments.rs:1127-1134 supersedes earlier messages for any returned path, even before
paste. Keep upload-1/l15 separately.

### speech-3/l2 — A terminal stream can discard the voice paste after Farhelm deletes the local recording

`crates/gui/farhelm-gui/src/terminal/attached.rs:1990-1991`

Commit `882d219372c3d4d2c7739e587decf0503026deb9`

If the terminal connection breaks as an upload finishes, the file can be on the host with no prompt or path in the
terminal and no recording left to retry in Farhelm.

crates/gui/farhelm-gui/src/terminal/attached.rs:1985-1994 calls delivered as soon as send_user returns. Lines 1438-1463
only pass the group to the handle. crates/farhelm-helm-client/src/terminal.rs:315-325 queues without a result. A socket
end at 904 can win before input at 906, and reconnect wait at 1011-1017 or the next attachment at 912-915 discards that
input. No GUI race assumption is needed if the socket breaks after enqueue but before dequeue. R-GTBE3 correctly
prohibits replay, but R-3J7J9 requires both the file and the prompt. Preserve the local recording on known non-delivery
and give a manual, uncertain-outcome choice for an interrupted write. Trace the worker branch with pending input rather
than assuming the fake input log means delivery.

Suggested bucket: high, user loses the prompt and normal retry access, though the WAV survives on the host.

Confidence: confirmed by source.

Possible cover: R-GTBE3 requires dropping stale input, not deleting undelivered recordings.

Proposed drop: none

Synthesis: Same failure as speech-1/l6 and upload-1/l4, retained after e785c6362f5bf4c0bf8e8ab861cc13dd06742d6b.
Consolidate here. voice/recordings.rs:443-445,555-561 deletes on enqueue. session_pane/tests.rs:3834-3854 verifies fake
successful input only. upload-1/l15 is separate and concerns the message strip on cached success.

### upload-1/l4 — A dropped terminal paste can retire a dictated recording before the program receives it

`crates/gui/farhelm-gui/src/terminal/attached.rs:1991`

Commit `882d219372c3d4d2c7739e587decf0503026deb9` (attribution corrected by git history, retained by
e785c6362f5bf4c0bf8e8ab861cc13dd06742d6b).

Send can remove the recording from the app even though the terminal never got the prompt. The uploaded audio remains on
the host.

Source only. In crates/gui/farhelm-gui/src/terminal/attached.rs:1987-95 send_user is immediately followed by delivered,
which takes the recording at crates/gui/farhelm-gui/src/voice/recordings.rs:443-45 and deletes the saved copy at
:555-61. As in l3, terminal.rs:912-915,1016 in crates/farhelm-helm-client/src drops stale requests. Compare an upload
callback running before the queued detach with the opposite order. Preserve the recording and path on rejected input,
warning about uncertain delivery if needed.

Suggested bucket: high, potentially lengthy dictation no longer available in the UI. No established loss of the host
file.

Confidence: confirmed by source.

Possible cover: speech groups, R-D30DP, R-GTBE3.

Proposed drop: none.

Synthesis: Same trigger, deletion and missing acknowledgement as speech-1/l6 and speech-3/l2. Consolidate under
speech-3/l2, which establishes that socket end at terminal.rs:904 can precede dequeue even after enqueue. Keep l3 for
nonvoice fallback.
