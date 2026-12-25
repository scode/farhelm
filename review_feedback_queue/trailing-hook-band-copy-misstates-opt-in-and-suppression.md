# The conversation-tracking hint doesn't say that setup helps only later sessions, and its × promises too much

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Grok or Antigravity session without conversation tracking shows a hint that leads to Settings. A user who turns the
switch on and comes back finds the same hint, because setup helps only sessions started afterwards, and neither the hint
nor the switch says so. The hint's × says "Hide this hint for this session", but the hint returns once Farhelm is
reopened.

## Details

Bucket: `other`. Misleading words that lose nothing.

These two notes are what is left of an earlier finding about the same hint. Its first sentence and the help of "Don't
show again" were corrected by plan `session-pane-cards-offer-help`. The notes were added after that finding had been
triaged, so no decision covers them.

### Setup helps only sessions started afterwards

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds that the hint also leaves out
that setup helps only sessions started afterwards.

The hint's button leads to Settings with the tooltip "Open Settings to enable conversation tracking for this agent"
(`crates/gui/farhelm-gui/src/session_pane/hook_band.rs`, from line 150 on). A user who follows it, turns the switch on
and returns to the running Grok Build or Antigravity session finds the same hint and the same unavailable Restart. The
hint is decided from what was recorded when this session was launched (`hook_band.rs:26-38`), it never reads the switch,
and Farhelm installs the hooks only while preparing a launch (`crates/farhelm-supervisor/src/service/core.rs`,
`setup_vendor_hooks`, near line 16555). The user cannot tell whether the setting failed or whether they must do
something more.

The switch in Settings has the same gap. Its label is "Set up conversation hooks on all hosts", and only its hover help
mentions "when starting a session" (`crates/gui/farhelm-gui/src/settings/hook_settings.rs:8-9`). The explanation of the
unavailable Restart already has the right words: turn on hook setup in Settings and start a new session
(`crates/farhelm-proto/src/lib.rs`, near line 1170).

Fix: also say in the hint that setup applies to sessions started from then on, and say the same visibly beside the
switch. When the switch is already on, the hint could say only that this session was started before setup.

Confidence: confirmed from source, not run. R-DWXAQ and R-SF10P describe the hint and neither accepts leaving this out.

### The × hides the hint only until Farhelm is reopened

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds one more misleading control on
the same band. The × says "Hide this hint for this session", and its accessible name says the same
(`crates/gui/farhelm-gui/src/session_pane/hook_band.rs:176-184`). The choice is kept only in memory of the current UI
session (lines 40-57). Sessions outlive the app, so a user who hides the hint, quits and reopens Farhelm sees it again
on the same session.

Fix: say "Hide until Farhelm is reopened", or remember the choice with the session. R-DWXAQ
(`CONTRACT/agent-integration.md`) says that × "hides once", and `hook_hint_dismissals_start_over_after_a_ui_reset` pins
the reset, so the label is what is wrong. Confidence: confirmed from source, not run. Bucket: `other`, since Don't show
again is beside it and is saved.
