# After Send, nothing bounds the wait for macOS to close the microphone

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Send hides the recording pill and waits for the recorder to close the microphone and hand over the audio. If that close
never returns, nothing tells the user. Escape no longer applies, the voice shortcut is swallowed, and a billed sandbox
is kept awake until the user switches session or tab, or the target or helm connection is lost.

## Details

Bucket: `other`. The missing bound is confirmed, but the hang that would lose the dictated prompt is not established. An
observed or documented hang of AudioQueueStop or AudioQueueDispose would move it to `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-4/l3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover, judged insufficient. (review_feedback_queue/FILTER.md, Harm whose route is
not established in shipped code)

Location: `crates/gui/farhelm-gui/src/voice/controller.rs:677`.

`Controller::event` clears `wait_timeout` on Ready (`controller.rs:880`). `Capture::stop`(`Intent::Send`)
(`controller.rs:677`) starts no new deadline. While the intent is Send, status() returns None (324), active() is false
(352-357) so Escape and blur skip it, and `press_shortcut` returns true without acting (393). Capture still holds
_activity, which blocks idle suspension. The native worker sends Finished only after queue.close() returns
(`crates/farhelm-desktop/src/voice.rs:642-660`, 766); close calls AudioQueueStop and AudioQueueDispose synchronously,
and the file's header (lines 1-3) names slow synchronous disposal as a reason for the separate thread. The recorder's
own 5 s no-audio check runs only inside the capture loop, before close. By contrast a live switch sets a deadline before
draining the old stream (`controller.rs:601-606`), and Send during opening keeps the opening deadline.

Checks done: read the controller, the native recorder and its callers; the timeout tests in `session_pane/tests.rs`
cover opening, a live switch, a paused retry and Send during a stalled opening, not Send from Listening. No run.

Missing premise: that AudioQueueStop or AudioQueueDispose really can block indefinitely on macOS. The code shows only
that the authors expected it to be slow. An observed hang, or Apple documentation or reports of one, would settle it.

Fix: start the same deadline, or a much shorter one, when Send stops a listening stream, and report the lost recording
when it expires.

Confidence: likely for the missing bound (it is plain in the source); the hang is the unverified premise.

Possible cover: R-22S1P (`voice/CONTRACT.md`) says to clear the deadline when the stream enters Listening and bounds
openings and pauses only. R-AM9XZ accepts that 'If the stream then stops delivering buffers without reporting an error,
the sandbox can stay awake and billing indefinitely until the recording ends or the window disconnects (accepted).' That
may cover the billing part, not the missing report or the swallowed shortcut after Send.
