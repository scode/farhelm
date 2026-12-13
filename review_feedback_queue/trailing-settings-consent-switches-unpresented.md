# Settings consent and billing opt-out switches lack presentation guards on Space

Reviewed commit: 3106c856425c8c083853388ae1b413468e1f7f01

## TLDR

In Settings, pressing Space on "Create Tensorlake sandboxes without asking", "Skip session confirmations", "Set up new
hosts without asking", "Remove hosts without asking", "Update remote hosts automatically", "Keep a checkout ready for
faster launches", or "Allow tunnels from remote sessions" right as the switch flips before redraw reaches the screen
sends the opposite toggle from what you see — re-enabling billing/destructive/provisioning opt-outs or closing every
open tunnel.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Settings consent and billing opt-out switches lack presentation guard on Space

Reviewer record `visible-ctrl/f1` (finding, log line 6); location: `crates/gui/farhelm-gui/src/settings/choices.rs:687`.

Reviewed commit: 3106c856425c8c083853388ae1b413468e1f7f01 Suggested bucket: highest Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: In Settings, pressing Space on "Create Tensorlake sandboxes without asking", "Skip
session confirmations", "Set up new hosts without asking", "Remove hosts without asking", "Update remote hosts
automatically", "Keep a checkout ready for faster launches", or "Allow tunnels from remote sessions" right as the
switch's underlying state flips before the redraw reaches the screen can send the opposite action from what the user
sees — re-enabling billing/destructive/provisioning opt-outs or closing every open tunnel. Details: Commit
3106c856425c8c083853388ae1b413468e1f7f01 extracted `Configured::consent_switch`
(`crates/gui/farhelm-gui/src/settings/configured.rs:123-147`) to gate agent trust and hook-setup switches behind
`ActionFrame` (`prompt::when_shown`), because GPUI redraws a dirty window before dispatching a keystroke and
`Checkbox::render` (`crates/gui/farhelm-gui/src/components/checkbox.rs:241-245,361-375`) computes `next = !self.checked`
from the redrawn-but-unpresented frame. Four other consequential switch paths in `settings/` still wire
`Checkbox::on_toggle` directly with no `ActionFrame` presentation guard (source-verified, not executed):

1. `crates/gui/farhelm-gui/src/settings/tensorlake.rs:229-245` ("Create Tensorlake sandboxes without asking",
   authorizing billed cloud sandboxes without confirmation): because this switch intentionally keeps showing the stored
   value while its save is in flight (R-TCJM8), turning it OFF leaves it visually ON until the helm acknowledges `false`
   (`account.acknowledged(body)` at line 188). The moment that OFF save finishes, `stored` flips
   `Some(true) -> Some(false)`; a Space press before presentation (e.g. a user pressing again while the switch still
   looks ON) triggers a pre-dispatch redraw with `checked = false` and passes `next = true` to `Tensorlake::toggle`,
   immediately re-enabling billed sandbox creation without asking. The same happens if an API-key save or retry flips
   `stored` from `true` to `false` or from `None` to `Some(false)` before presentation.
2. `crates/gui/farhelm-gui/src/settings/choices.rs:687-707` (wired by `SettingsDialog::switch` at
   `settings.rs:1499-1516`, covering `SkipSessionConfirmations` focused on opening per R-7GS15,
   `SkipHostSetupConfirmation`, `SkipHostRemoveConfirmation`, and `AutoUpdateRemoteHosts`): while an ON save is in
   flight, `Switch::shown` (`settings/choices.rs:480-486`) draws ON; if the helm refuses the save (reverting `shown` to
   `false`) or a CLI/agent pushes `false` (R-A39SS), pressing Space before presentation intending to turn the visible ON
   switch OFF causes GPUI to redraw `checked = false` and send `next = true`, enabling the opt-out.
3. `crates/gui/farhelm-gui/src/settings/checkouts.rs:77-95` ("Keep a checkout ready for faster launches", enabling
   promptless login-shell clones/Git hooks): uses `Configured` but builds `Checkbox::new` directly instead of
   `Configured::consent_switch`, exposing the same refusal/push Space inversion.
4. `crates/gui/farhelm-gui/src/settings/terminal.rs:240-257` ("Allow tunnels from remote sessions", wired at
   `settings.rs:1456-1496`): turning OFF immediately sends `PUT /api/preferences {"tunnel_consent": false}` without
   confirmation and closes every open tunnel. While an OFF save is in flight, `TunnelConsent::shown`
   (`terminal.rs:219-222`) draws OFF; if that save fails (snapping `shown` back to ON) or another surface pushes
   `tunnel_consent: true` while the user sees OFF, pressing Space before presentation intending to turn tunnels ON
   redraws `checked = true` and sends `next = false`, immediately closing every open tunnel. Violates R-DT3YT and
   R-TS3VJ (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`) and leaves the exact vulnerability fixed by `3106c85642`
   open across the rest of Settings. Verification: mirror
   `a_trust_switch_saves_through_its_route_and_a_refusal_restores_it`
   (`crates/gui/farhelm-gui/src/settings/tests.rs:3179`) for `tensorlake-create-without-asking`,
   `SkipSessionConfirmations`, `checkouts::spare`, and `tunnel-consent` using raw `cx.simulate_keystrokes("space")`
   after a state flip without calling `show_next_frame`. Fix: gate these switches behind `ActionFrame` keyed on the
   switch id (reusing `Configured::consent_switch` for `checkouts::spare` and applying the same `ActionFrame` pattern in
   `tensorlake.rs`, `choices.rs`, and `terminal.rs`), capturing the shown value and availability so Space/click only
   sends the transition that was presented on screen.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `visible-ctrl/f1` (finding), group `visible-ctrl`, findings log line 6
