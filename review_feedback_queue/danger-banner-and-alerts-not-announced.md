# The launcher's danger banner, refusals, progress and upload failures are silent to screen readers

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone using a screen reader is not told when switching agent makes the permission mode more dangerous, when a launch
is refused, when a slow launch is in progress, or when an attachment fails. The text is there if they go looking for it,
but the spec promises it is spoken as it appears. The danger banner matters most: it goes away after about eight
seconds.

## Details

Bucket: `high`. Borderline `high`/`other`. The danger banner warns that switching agent made permissions looser and goes
away after about eight seconds, so a screen reader user can miss it entirely. The queue files similar silent notices as
`high`. The text stays exposed for a user who looks for it, so it is not treated as a security defect.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-4/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Queued neighbors with the same cause on other surfaces:
`trailing-direct-agent-role-label-missing-aria-value.md` (which says other status nodes share the pattern),
`trailing-voice-overlay-readiness-missing-aria-live.md`, `trailing-voice-notice-banner-static-label.md` and
`trailing-tunnel-consent-refusal-missing-aria-value.md`. None names these four surfaces or their rules.
`docs/gpui/parity/launcher.md` calls some of them 'announced'.

Location: `crates/gui/farhelm-gui/src/launcher/view/escalation.rs:218`.

A status or alert role is not announced by itself.

- `accesskit_consumer` 0.38.0 `node.rs:889-893`: live() is the node's own value, else its parent's, else Off.
- `accesskit_macos` 0.26.3 `event.rs`, `node_added` and `node_updated`: an announcement is queued only when the node has
  a value and live is not Off.
- `accesskit_atspi_common` 0.19.1 `adapter.rs:71-78` and `node.rs:575-578`: Announcement is emitted only when live is
  not None. Alert maps to AT-SPI Notification (`node.rs:93`), but the adapter emits no Showing state change when a node
  is added, so nothing else signals it.
- The vendored GPUI and its macOS and Linux platform crates contain no `set_live`. In crates/gui the only calls are
  `session_pane/trust_band.rs:447` and `launcher/view/checkout.rs:1027`.

Rules broken in shipped code, each with a role and no live priority:

1. `CONTRACT/launch-agent-options.md` R-2456G, the danger banner 'is announced to screen readers':
   `launcher/view/escalation.rs:211-219`, `Role::Alert`.
2. `CONTRACT/session-creation.md` R-Q8HQG, the refused-launch alert 'is announced to assistive technology':
   `launcher/view.rs` `refusal_alert` (3393-3398), `Role::Alert`.
3. `CONTRACT/launcher-flow.md` R-E733N, 'one polite announcement when the status appears' and 'Each step is announced
   once': `launcher/pill.rs:232-236`, `Role::Status`.
4. `components/CONTRACT.md` R-2ZY9Q, 'it is a live status, so a screen reader announces a failure as it arrives',
   repeated in `direct_agent/INTERNALS.md` (about line 450): `terminal/attachments.rs:421`, `Role::Status`.

Code comments make the same assumption elsewhere, for example `session_list/quick_switcher.rs:1247-1270` and
`direct_agent/view.rs:9390`. Not every status and alert in the app was checked against a rule. R-SF10P (the hook hint)
and R-1SNM2 (the trust band) are met, because both use `trust_band::copy`.

Tests: the cited tests check the role only, so they pass while nothing is announced: `view_tests.rs:971`
`the_refusal_beside_launch_is_an_alert`, `launch_tests.rs:821` ('announced as a status'), and `header_tests.rs`
`only_the_headers_copy_of_a_wait_line_is_announced` (cited by R-R6TZG). `escalation_tests.rs:77` checks the banner's
words and Undo, not announcement.

Verify: with VoiceOver or Orca on, switch agent so that the banner shows, or press Launch on a refused draft.
Established from source, not run.

Fix: a shared live-status helper in components that sets the priority (assertive for the banner) on a container whose
words are a Label, since macOS announces a node's value, not its name. Keep ticking counts outside it. Have the tests
check the live property.

Confidence: confirmed from source that no live priority is set and that the adapters need one; the silence itself was
not observed with a screen reader.

Possible cover: Queued neighbors with the same cause on other surfaces:
`trailing-direct-agent-role-label-missing-aria-value.md` (which says other status nodes share the pattern),
`trailing-voice-overlay-readiness-missing-aria-live.md`, `trailing-voice-notice-banner-static-label.md` and
`trailing-tunnel-consent-refusal-missing-aria-value.md`. None names these four surfaces or their rules.
`docs/gpui/parity/launcher.md` calls some of them 'announced'.
