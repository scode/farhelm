# DirectAgentView /clear does not disarm in-flight voice uploads

Reviewed commit: 2c9ee46870f3ab5e86884c91f4acd230e51c1e0b

## TLDR

In a directly integrated agent session, if you stop a voice recording and then run `/clear` before the audio finishes
uploading, Farhelm can automatically submit the pre-`/clear` voice prompt into the brand-new conversation (or into the
queue `/clear` just emptied) instead of leaving it in the draft for you to review.

## Details

Bucket: `other`. Race between WAV upload and `/clear` completion (or mid-turn `/clear` queue discard); sends a
user-dictated prompt into the freshly cleared conversation or queue instead of holding it in the draft, without
established security or work-loss harm.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Sending `DirectAgentInput::NewConversation` does not bump `voice_generation`

Reviewer record `voice-delivery-and-panes/f3` (finding, log line 10); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:4238-4269,4488-4559`.

- Reviewed commit: `2c9ee46870f3ab5e86884c91f4acd230e51c1e0b` (still present at
  `2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282`, `view.rs:4248-4279`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

`crates/gui/farhelm-gui/src/direct_agent/view.rs:4238-4269` dispatches `DirectAgentInput::NewConversation` (`/clear`),
marks `self.in_flight` prompts `before_clear = true`, and empties the editor (`state.set_text("", window, cx)` at line
4258), without incrementing `self.voice_generation` or cancelling an in-flight `Intent::Send` drain.

Per `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-BWGME`), two cases follow after `/clear` is sent:

1. **Idle agent**: the supervisor enters `Phase::Clearing` and requests a fresh conversation; any prompt sent before the
   viewer is detached is held by the supervisor and delivered into the new conversation. Only once `session/new`
   completes does the supervisor detach viewers (triggering `stream_changed` -> `cancel_voice` ->
   `voice_generation += 1`).
2. **Mid-turn agent**: `/clear` discards the host prompt queue without opening a new conversation or detaching the
   viewer, so `stream_changed` never runs.

If the pre-`/clear` voice upload finishes during `Phase::Clearing` (before viewer detach) or after a mid-turn `/clear`,
`DirectAgentView::uploaded` (`view.rs:4488-4495`) sees `uploaded.direct_guard() == Some(self.voice_generation)` as
`true`, and `DirectAgentView::voice_prompt` (`view.rs:4538-4558`) sees `draft.is_empty() == true` (because `/clear`
emptied the editor), `chips.len() == 1`, `outstanding() == 0`, and `ask().is_none()`, and calls `self.send_prompt(...)`
automatically. By contrast, if `session/new` detaches the viewer before the HTTP upload finishes, `stream_changed` bumps
`voice_generation` and the upload stays safely in the draft (consistent with `R-51AQN`).

How to verify: In `crates/gui/farhelm-gui/src/direct_agent/tests.rs`, attach a ready direct agent (idle or mid-turn),
start a voice upload with `let upload = h.voice_upload("Listen");`, type `/clear` and press Enter, then resolve
`upload.answer(Ok("/srv/one.wav".into()))` before any viewer detach: `h.sent()` receives `SendPrompt` with `"Listen"`
and `["/srv/one.wav"]` automatically.

Fix: Increment `self.voice_generation = self.voice_generation.wrapping_add(1)` (and optionally disarm any `Intent::Send`
handoff) in `DirectAgentView` when dispatching `DirectAgentInput::NewConversation` (`view.rs:4238-4250`), so
pre-`/clear` voice uploads land as draft chips rather than auto-submitting after `/clear`.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-delivery-and-panes/f3` (finding), group `voice-delivery-and-panes`, findings log line 10
