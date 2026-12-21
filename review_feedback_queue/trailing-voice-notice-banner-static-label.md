# VoiceInputFailed banner uses static Role::Label instead of live Role::Status or Role::Alert

Reviewed commit: 8553a8695acb6c54546512a3e09dcd321c1e54e0

## TLDR

When a voice recording times out after ten minutes, is discarded because its host suspended or disconnected, or warns
that macOS could not confirm the microphone stopped, screen readers do not announce the error banner automatically when
it appears; assistive-technology users only discover it if they manually navigate to the Notices region (borderline
`high`/`other`).

## Details

Bucket: `high` (borderline `high`/`other`, elevated from the reviewer's `other` under the unattended bucketing rule in
`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). What keeps it in `high`: voice dictation
is macOS-only in v1, `Notice::VoiceInputFailed` carries both async recording-discard explanations and the macOS
microphone-shutdown-unconfirmed warning (`voice/mod.rs:141-144`), and once the `Role::Status` recording pill disappears,
screen-reader users get no live announcement of why capture stopped or whether the microphone might still be open. What
would move it down to `other`: unlike missing-`aria_value` bugs where `Role::Label` is completely silent,
`gpui::Text::new` sets AccessKit `value` so the text remains readable when navigating to the `Notices` region, and
pre-existing sibling window banners in `main_view.rs` (`ConnectionLost`, `Launch*`, `InterruptedUpload`,
`UpgradeHighlightsOptOutFailed`) also sit inside `Role::Region` without live roles.

From the trailing review of `2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282..877308969e816e5997d2d477b59a18ad4520edbd` (run
`5f75567d-0222-4546-b2a6-bf090a6d6d40`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `Notice::VoiceInputFailed` renders as static `Role::Label` inside a `Role::Region`

Reviewer record `voice-icon-and-suspend-cap/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/main_view.rs:598`.

- Reviewed commit: `8553a8695acb6c54546512a3e09dcd321c1e54e0`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Pre-existing banners in `main_view.rs` (`ConnectionLost`, `Launch*`, `UpgradeHighlightsOptOutFailed`) pass
  bare `SharedString` (`Text::new_inaccessible`), and `InterruptedUpload` uses `HostSentence` (`Role::Label`), so the
  top notice region has not yet standardized on live roles. Commit `8553a869` specifically added accessibility handling
  for `Notice::VoiceInputFailed` in `main_view.rs:598-601` and pinned `Role::Label` in
  `session_pane/tests.rs:2740-2742`, leaving async voice failures and mic-shutdown warnings unannounced unless the user
  navigates to the Notices region.

At `crates/gui/farhelm-gui/src/main_view.rs:598-601`, `Notice::VoiceInputFailed(message)` renders as:

```rust
Notice::VoiceInputFailed(message) => Banner::new(gpui::Text::new(
    SharedString::from(format!("voice-notice-{message}")).into(),
    message.clone(),
)),
```

In `vendor/gpui-pre/src/elements/text.rs:191-196`, `gpui::Text::new` emits `accesskit::Role::Label` (static text with
`set_value`, no live-region priority), and its enclosing container `window-notice-banners` (`main_view.rs:545-546`) has
`Role::Region`. Elsewhere in the GUI, asynchronous failure and status surfaces that must be announced on arrival use
`Role::Status` or `Role::Alert` (for example, `approvals/region.rs:594` for `Notice::LateAnswer`, `voice/overlay.rs:167`
for the recording pill, and `terminal/attachments.rs:324` per `components/CONTRACT.md` `R-2ZY9Q`: "it is a live status,
so a screen reader announces a failure as it arrives (R-R6TZG, R-EDBS2), and as a region it would be read only when the
user went to it"). When a ten-minute wait timeout expires, a host suspends or disconnects, or macOS fails to confirm
microphone shutdown, the `Role::Status` recording pill disappears and is replaced by a passive `Role::Label` inside a
`Role::Region`.

How to verify: Inspect `crates/gui/farhelm-gui/src/main_view.rs:598-601`,
`vendor/gpui-pre/src/elements/text.rs:191-196`, and `crates/gui/farhelm-gui/src/session_pane/tests.rs:2740-2742` (which
asserts `node.role == Some(gpui::Role::Label)`).

Fix: Render `Notice::VoiceInputFailed(message)` inside `Banner::new` with a live accessibility role (`Role::Alert` or
`Role::Status` with `.aria_value(message.clone())` and `Live::Polite` / `Live::Assertive` matching `trust_band.rs` and
`approvals/region.rs` so macOS VoiceOver actually announces the node on arrival), and update the role assertion in
`crates/gui/farhelm-gui/src/session_pane/tests.rs:2740-2742`.

### Provenance

Trailing code review of `2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282..877308969e816e5997d2d477b59a18ad4520edbd` (run
`5f75567d-0222-4546-b2a6-bf090a6d6d40`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-icon-and-suspend-cap/f1` (finding), group `voice-icon-and-suspend-cap`, findings log line 1
