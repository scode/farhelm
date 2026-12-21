# Terminal voice delivery snapshots VoiceGuard after async audio drain

Reviewed commit: 2c9ee46870f3ab5e86884c91f4acd230e51c1e0b

## TLDR

After you stop a voice recording to send it to an agent terminal (releasing the hold key or pressing Send), the
recording indicator disappears immediately, but Farhelm does not start watching for intervening terminal typing, pastes,
or dialogs until the macOS audio thread finishes draining its final buffer. Anything you type or paste into the terminal
(or any dialog opened and closed) during that drain window is ignored by the auto-submit guard, so when the audio
finishes uploading Farhelm still presses Enter and submits your intervening input alongside the voice prompt (borderline
`highest`/`high`).

## Details

Bucket: `highest` (borderline `highest`/`high`, kept in `highest` under the unattended bucketing rule in
`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). What keeps it in `highest`: `R-D30DP`'s
Enter guards exist to prevent auto-submitting unintended terminal text or approving an unrecognized prompt in a live
agent terminal (including YOLO agents), and the async drain route is established in shipped code. What would move it
down to `high`: if unintended Enter on post-send drain-window input is judged ordinary UX degradation rather than a
security or work-loss boundary.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `AttachedTerminal::voice_attach` snapshots `VoiceGuard` after `Intent::Send` finishes draining

Reviewer record `voice-delivery-and-panes/f1` (finding, log line 11); location:
`crates/gui/farhelm-gui/src/terminal/attached.rs:1743-1801`.

- Reviewed commit: `2c9ee46870f3ab5e86884c91f4acd230e51c1e0b` (still present at
  `2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282`)
- Suggested bucket: `highest` (borderline `high`/`highest`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

`AttachedTerminal::voice_attach` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1743-1770`) constructs `VoiceGuard`
(`destination: self.voice_destination`, `input: self.user_inputs`, `layer: layers::last_focus_layer(window, cx)`,
`can_submit: !layers::focus_layer_open(window, cx) && self.marked.is_none()`) only when `voice_attach` is called.

On the caller side (`crates/gui/farhelm-gui/src/voice/controller.rs:414,499,543-555`), triggering Send calls
`capture.stop(Intent::Send, cx)`, which signals `stream.handle.stop()` and immediately hides the recording indicator
(`status(cx)` returns `None` at line 275 and `active(cx)` returns `false` at line 286, per `R-MC1DX`). On macOS
(`crates/farhelm-desktop/src/voice.rs:80-83`), `Handle::stop()` sets an atomic flag polled asynchronously by the capture
thread, which drains buffered audio before sending `VoiceEvent::Finished`. `Controller::event`
(`voice/controller.rs:748-780`) calls `surface.attach(...)` -> `AttachedTerminal::voice_attach(...)` only when
`VoiceEvent::Finished` arrives.

Any terminal input sent during `Intent::Send` — a sequence already exercised in
`crates/gui/farhelm-gui/src/session_pane/tests.rs:2353-2375` (`voice_hold_waits_for_pcm_then_hands_off_one_wav`, where
`alt-backspace` reaches the terminal as `GridInput::Key { Backspace }` after release and before `VoiceEvent::Finished`)
— increments `self.user_inputs` before `voice_attach` snapshots it. Likewise, any focus-taking layer opened and closed
during that window advances `layers::last_focus_layer` before `voice_attach` reads it, and any marked IME text present
at Send and cleared before `VoiceEvent::Finished` is missed.

When the WAV upload completes, `AttachedTerminal::upload_input` (`attached.rs:1786-1800`) compares against the late
`VoiceGuard`, sees `guard.input == self.user_inputs` and `last_focus_layer == guard.layer`, and appends
`committed_text("\r")`, auto-submitting the user's intervening terminal input alongside the pasted prompt against
`R-D30DP`.

`DirectAgentView` does not share this drain-window typing, ask-bar, or slash-menu issue because
`DirectAgentView::voice_prompt` (`direct_agent/view.rs:4519-4558`) checks live `draft.is_empty()`, `history`,
`transcript.ask()`, and `focus_layer_open` at upload completion, and target loss cancels `Intent::Send` immediately via
`cancel_voice` / `controller::cancel` (the separate `/clear` race is recorded in
`trailing-direct-agent-clear-allows-voice-autosubmit.md`).

How to verify: Extend `voice_hold_waits_for_pcm_then_hands_off_one_wav`
(`crates/gui/farhelm-gui/src/session_pane/tests.rs:2336-2385`): after line 2353 (releasing Right Option) and line 2358
(sending terminal input before `VoiceEvent::Finished`), answer the resulting upload with `Ok("/state/voice.wav")` and
observe that `AttachedTerminal` sends `(GridInput::Text { data: "\r" }, true)` after the paste.

Fix: Expose a `voice_guard(&self, window: &Window, cx: &App) -> VoiceGuard` snapshot helper on `AttachedTerminal` and
capture it when `Capture::stop(Intent::Send, ...)` runs (falling back to capturing at handoff for the 10-minute auto-cap
where no `Intent::Send` wait occurred), passing that pre-captured guard into `voice_attach`.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-delivery-and-panes/f1` (finding), group `voice-delivery-and-panes`, findings log line 11
