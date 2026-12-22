# Voice readiness is not announced when the microphone becomes ready

Reviewed commit: b274c26b8971613993359b0f3e0e96b9b28baa75

## TLDR

In the voice recording indicator, the readiness status ("Opening microphone…" / "Listening — speak now") has no
accessible value and no live setting, so macOS VoiceOver does not announce when the microphone becomes ready to speak
(borderline `high`/`other`).

## Details

Bucket: `high` (borderline `high`/`other`, elevated from the reviewer's `other` under the unattended bucketing rule in
`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). What keeps it in `high`: voice dictation
is macOS-only in v1, and `R-EF4P7` explicitly requires exposing both readiness states as an accessible status so users
know when to speak. What would move it down to `other`: triage may weight screen-reader-only omissions on the voice
overlay as `other` if the primary controls remain operable.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

The review also found the elapsed time beside it silent. That part is fixed: a plain label now exposes its name as the
text a screen reader reads.

What remains is `voice-readiness` in `crates/gui/farhelm-gui/src/voice/overlay.rs`, which sets `Role::Status` and an
accessible name with a plain string child (which produces no child AccessKit node), and neither an accessible value nor
`Live::Polite`. `accesskit_consumer::Node::live()` defaults to `Live::Off` unless set on the node or an ancestor
(`accesskit_consumer-0.38.0/src/node.rs:889-893`), and `accesskit_macos` posts an announcement only when
`node.value().is_some()` and `node.live() != Live::Off`, announcing the value
(`accesskit_macos-0.26.3/src/event.rs:35-44, 235-238, 293-301`). Without both, VoiceOver never announces the change from
"Opening microphone…" to "Listening — speak now", or a capture error.

How to verify: the AccessKit node for `voice-readiness` has `value == None` and `live() == Live::Off`, in a GPUI test or
with VoiceOver on macOS.

Fix: on `voice-readiness`, set the announcement as `aria_value` too, and
`.a11y_synthetic_children(|builder| builder.parent_node().set_live(gpui::accesskit::Live::Polite))`, as
`session_pane/trust_band.rs` and `launcher/view/checkout.rs` do. Keep the elapsed time out of the live region, so the
per-second counter announces nothing.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-controls-and-settings/f5` (finding), group `voice-controls-and-settings`, findings log line 15
