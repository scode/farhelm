# AttachedTerminal voice target and upload input fail open on non-live SessionStatus

Reviewed commit: 2c9ee46870f3ab5e86884c91f4acd230e51c1e0b

## TLDR

When an agent session exits, if the session list reports the exit before the terminal stream delivers its exit banner,
voice dictation still treats the session as a live target and pastes/submits the uploaded audio into the exited terminal
instead of showing the uploaded file path in the attachment strip.

## Details

Bucket: `other`. Narrow exit-status race between the UI channel and terminal grid stream (plus non-exhaustive matching
over `SessionStatus` and missing `row.stale` check); the file still lands on the host with no established security or
work-loss route, though the landed WAV path is hidden from the attachment strip during the race.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `voice_destination_status` and `upload_input` do not match `SessionStatus` exhaustively

Reviewer record `voice-delivery-and-panes/f2` (finding, log line 2); location:
`crates/gui/farhelm-gui/src/terminal/attached.rs:1707-1799`.

- Reviewed commit: `2c9ee46870f3ab5e86884c91f4acd230e51c1e0b` (still present at
  `2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/gui/farhelm-gui/src/terminal/attached.rs`:

- `voice_destination_status` (`attached.rs:1707-1723`) checks `self.committed.as_ref()?.read(cx).state?.exit.is_some()`
  and `!row.info.launch.is_shell()`, then returns `Some(&row.info.status)` without checking `!row.stale` or whether
  `row.info.status` is live/unclassified (`Running`, `Idle`, `Waiting`, `Unknown`).
- `upload_input` (`attached.rs:1776-1799`) checks only `*status == SessionStatus::Waiting` (to return `None` and show
  the landed path via `attachments.not_typed`) and `*status != SessionStatus::Unknown` (to append
  `committed_text("\r")`), instead of matching `SessionStatus` exhaustively (against the warning in
  `crates/farhelm-proto/src/lib.rs:1011-1035`).

Because `SessionRow` updates arrive over the UI channel independently of `GridOutput::State` (`TerminalState::exit`) on
the terminal stream, `row.info.status` can already be `SessionStatus::Exited { .. }`, `SessionStatus::Error { .. }`, or
`SessionStatus::Interrupted` while `view.state.exit` is still `None`:

- In that window, `voice_ready` (`attached.rs:1726-1731`) returns `Ok(())`, allowing recording to start on a session the
  helm already reports ended.
- On upload completion, `upload_input` sees `*status != Waiting` and `*status != Unknown`, sends `[Paste, Text("\r")]`
  via `send_user` into the dead PTY, and never calls `attachments.not_typed(uploaded, cx)` (`attached.rs:1810-1818`),
  leaving the user with no visible landed path in the attachment strip against `R-D30DP`.
- Any future non-live or prompting `SessionStatus` variant will silently fall through
  `*status != SessionStatus::Unknown` and auto-submit `\r` instead of failing closed.

How to verify: In `crates/gui/farhelm-gui/src/terminal/attachments/tests.rs`, start a voice upload with `h.record()`,
push `h.agent_status(SessionStatus::Exited { exit_code: Some(0) })` without sending a `TerminalState` exit on the grid
stream, and answer the upload with `Ok("/state/voice.wav")`: `h.sent()` receives both the paste and `\r`, and
`h.lines()` contains no `/state/voice.wav` landed-path notice.

Fix: In `voice_destination_status`, return `None` when `row.stale` is true or when `row.info.status` is
`SessionStatus::Exited { .. } | SessionStatus::Error { .. } | SessionStatus::Interrupted` (matching `SessionStatus`
exhaustively). In `upload_input`, exhaustively match `status`: allow `\r` only for
`SessionStatus::Running | SessionStatus::Idle`, paste without `\r` for `SessionStatus::Unknown`, and return `None`
(falling back to `attachments.not_typed`) for
`SessionStatus::Waiting | SessionStatus::Exited { .. } | SessionStatus::Error { .. } | SessionStatus::Interrupted`.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-delivery-and-panes/f2` (finding), group `voice-delivery-and-panes`, findings log line 2
