# Lone-modifier chords in shell tabs or refused surfaces leave an 8-second voice error pill

Reviewed commit: 2c9ee46870f3ab5e86884c91f4acd230e51c1e0b

## TLDR

On macOS with the default Right Option voice shortcut (or any lone-modifier voice shortcut), typing a chord such as
Right Option+Backspace, Right Option+Arrow, Right Option+key for international characters, or Option-dragging to select
text in a plain shell tab pops up an error pill ("Voice dictation works only in the main tab of an agent session.") and
leaves it stuck on screen for 8 seconds. The same 8-second error pill stays on screen after any lone-modifier chord in
an agent tab whenever dictation is refused synchronously (such as a disconnected pinned microphone, disconnected agent,
or full direct-agent attachment slots) (borderline `high`/`other`).

## Details

Bucket: `high` (borderline `high`/`other`, kept in `high` under the unattended bucketing rule in
`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). What keeps it in `high`: every Right
Option chord or AltGr symbol in a plain shell tab triggers a persistent 8-second error pill over the terminal on the
default macOS shortcut. What would move it down to `other`: the chord itself still reaches the terminal and the pill
clears after 8 seconds, so triage may treat it as a cosmetic annoyance rather than material UX degradation.

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `actions::voice_modifiers` clears `LonePress::Started` on synchronous refusal messages

Reviewer record `voice-controller-and-wire/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/actions.rs:846`.

- Reviewed commit: `2c9ee46870f3ab5e86884c91f4acd230e51c1e0b`
- Suggested bucket: `high` (borderline `high`/`other`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/gui/farhelm-gui/src/actions.rs:834-849` (`voice_modifiers`), pressing the configured lone modifier invokes
`controller::press(window, cx)` on key-down and then filters `keys.lone` with `controller::active(cx)`:

```rust
let press = if controller::active(cx) {
    Some(LonePress::StopOnRelease)
} else {
    controller::press(window, cx).then_some(LonePress::Started)
};
...
let pending = press.filter(|_| controller::active(cx));
let keys = cx.default_global::<VoiceKeys>();
keys.chord = None;
keys.lone = pending;
```

In `crates/gui/farhelm-gui/src/voice/controller.rs`, `press` (lines 293-391) and `open`/`failed` (lines 612-625,
653-685) handle synchronous refusals — plain shell tab (`agent` is `None`, lines 337-346), `surface.ready(...)` errors
(lines 347-350), suspended/stale host (lines 357-363), or synchronous microphone enumeration/open failure (lines
613-616) — by storing an 8-second error pill in `state.message` while leaving `state.capture` as `None`, and returning
`true`.

Because `state.capture` is `None`, `controller::active(cx)` (lines 281-286) is `false`, so
`press.filter(|_| controller::active(cx))` drops `LonePress::Started` and stores `keys.lone = None`. When the user
immediately presses the second key of their chord or starts an Option-drag, `cancel_modifier_combo` (`actions.rs:714`)
calls `discard_lone_press` (`actions.rs:723-727`), which sees `keys.lone == None` and never calls
`controller::cancel(cx)`. `state.message` (which `discard` clears at `controller.rs:473-475`) therefore remains on
screen for the full 8 seconds even though the user never made a lone-modifier dictation gesture, against `R-6VHWT`'s
rule that chords and Option-drags cancel a lone-modifier gesture cleanly.

The comment on `let pending = press.filter(|_| controller::active(cx))` shows it was intended only so a press arriving
while `Intent::Send` is draining does not let a subsequent chord cancel the draining send; filtering on
`controller::active(cx)` unintentionally stripped refusal messages too.

How to verify: In a GPUI test with `SessionPane` on a plain shell tab and shortcut `right-option`, send
`ModifiersChangedEvent` for Right Option down, `KeyDownEvent` for `alt-backspace`, then `ModifiersChangedEvent` for
Right Option up. `controller::status(cx)` stays `Some(Status { phase: Phase::Error(..), .. })` for 8 seconds instead of
`None`.

Fix: Defer synchronous refusal messages for lone-modifier gestures until clean release (only opening hardware on
press-down when the target is an eligible live agent surface, and reporting shell-tab or readiness refusals on
`ModifierEdge::Released` when no chord joined), or track a distinct `LonePress::Refused` state that `discard_lone_press`
clears without touching a draining `Intent::Send` capture. Deferring refusal display to release also avoids a
single-frame flash on `Right Option + Backspace` in shell tabs.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-controller-and-wire/f1` (finding), group `voice-controller-and-wire`, findings log line 1
