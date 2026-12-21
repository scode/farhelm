# Voice readiness status and elapsed-time label omit aria_value and live-region priority

Reviewed commit: b274c26b8971613993359b0f3e0e96b9b28baa75

## TLDR

In the voice recording indicator, neither the readiness status ("Opening microphone…" / "Listening — speak now") nor the
elapsed-time readout sets an accessible value or live-region priority, so macOS VoiceOver does not announce when the
microphone becomes ready to speak and reads no text value for the elapsed-time label (borderline `high`/`other`).

## Details

Bucket: `high` (borderline `high`/`other`, elevated from the reviewer's `other` under the unattended bucketing rule in
`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). What keeps it in `high`: voice dictation
is macOS-only in v1, `R-EF4P7` explicitly requires exposing both readiness states as an accessible status so users know
when to speak, and this matches existing `Role::Label` missing-`aria_value` accessibility findings bucketed in `high`
(such as `trailing-settings-idle-notes-missing-aria-value.md` and `trailing-launcher-role-label-missing-aria-value.md`).
What would move it down to `other`: triage may weight screen-reader-only omissions on the voice overlay as `other` if
the primary controls remain operable.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `voice-readiness` and `voice-elapsed` omit `.aria_value(...)` and `Live::Polite`

Reviewer record `voice-controls-and-settings/f5` (finding, log line 15); location:
`crates/gui/farhelm-gui/src/voice/overlay.rs:163`.

- Reviewed commit: `b274c26b8971613993359b0f3e0e96b9b28baa75`
- Suggested bucket: `other` (reviewer noted "Could be high if screen-reader usability of voice readiness is weighted as
  a moderate common failure for assistive-tech users")
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

`CONTRACT/voice-dictation.md` (`R-EF4P7`) requires exposing both **Opening microphone…** and **Listening — speak now**
as an accessible status (`Role::Status`) so users know when to speak. In `crates/gui/farhelm-gui/src/voice/overlay.rs`:

1. `voice-readiness` (`overlay.rs:163-168`) sets `.role(Role::Status).aria_label(text.to_owned())` with a plain string
   child (which produces no child AccessKit node), omitting both `.aria_value(text.to_owned())` and
   `.set_live(Live::Polite)`. `accesskit_consumer::Node::live()` defaults to `Live::Off` unless explicitly set on the
   node or an ancestor (`accesskit_consumer-0.38.0/src/node.rs:889-893`), and `accesskit_macos`'s
   `EventGenerator::node_added` / `node_updated` (`accesskit_macos-0.26.3/src/event.rs:35-44, 235-238, 293-301`) only
   post `NSAccessibilityAnnouncementRequestedNotification` when both `node.value().is_some()` and
   `node.live() != Live::Off`, announcing `node.value().unwrap()`. Without both, VoiceOver never announces the
   transition from `"Opening microphone…"` to `"Listening — speak now"` or capture errors (compare
   `crates/gui/farhelm-gui/src/session_pane/trust_band.rs:445-449` and
   `crates/gui/farhelm-gui/src/launcher/view/checkout.rs:1022-1054`).
2. `voice-elapsed` (`overlay.rs:234-240`) sets `.role(Role::Label).aria_label(elapsed.clone())` without
   `.aria_value(elapsed.clone())`. In `accesskit_macos-0.26.3/src/node.rs:44, 323-339`, `Role::Label` maps to
   `NSAccessibilityStaticTextRole` (`AXStaticText`), whose `accessibilityValue` reads `node.value()` (`None` here). As
   `crates/gui/farhelm-gui/src/host_text.rs:492-495`, `crates/gui/farhelm-gui/src/terminal/tunnels.rs:1000-1003`, and
   `crates/gui/farhelm-gui/src/settings/card.rs:112-123` note, macOS reads static-text `Role::Label` content from
   `value` and Linux AT-SPI derives a `Role::Label`'s spoken name from `value`.

How to verify: Inspect the AccessKit node emitted for `voice-readiness` and `voice-elapsed` in a GPUI test (or via
VoiceOver on macOS): `voice-readiness` has `value == None` and `live() == Live::Off`, and `voice-elapsed` has
`value == None`.

Fix: On `voice-readiness`, set `.aria_value(text.to_owned())` and
`.a11y_synthetic_children(|builder| builder.parent_node().set_live(gpui::accesskit::Live::Polite))` (matching
`trust_band.rs:445-449` and `launcher/view/checkout.rs:1024-1054`). On `voice-elapsed`, add
`.aria_value(elapsed.clone())` without `Live::Polite` so the per-second counter does not spam announcements.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-controls-and-settings/f5` (finding), group `voice-controls-and-settings`, findings log line 15
