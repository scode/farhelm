# Hook setup band copy sounds like a runtime failure and hides that "Don't show again" suppresses the launcher prompt

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

When a Grok or Antigravity session runs without opt-in conversation tracking enabled, the session-pane banner says
Farhelm "couldn't" track the conversation (reading like a failure rather than an unenabled opt-in), and the "Don't show
again" tooltip only mentions hiding "this reminder", omitting that it also suppresses the launcher's setup prompt for
that agent.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Hook setup band copy misstates missing opt-in as a failure and hides that 'Don't show again' also suppresses the launcher prompt

Reviewer record `copy-sessions-terminal-and-smoke/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/session_pane/hook_band.rs:163`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (reversible in Settings; no data loss or severe UX degradation).
- Confidence: confirmed.
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/session_pane/hook_band.rs`:

- Lines 26–34 (`agent()`) show `HookBand` specifically when `row.info.persistent_hook_setup.is_not_requested()` — i.e.,
  opt-in setup was not enabled/requested (failed hook installs have their own notification, as lines 23–25 note). Commit
  `6add9ae0fa3031f713300ec3e064f2615a818e5d` changed lines 206–207 from
  `"Farhelm didn’t set up conversation hooks for this session."` to
  `"Farhelm couldn't track this session's conversation automatically."`, which reads as an unexpected failure rather
  than an unenabled opt-in setting.
- Lines 163–168 changed the `Don't show again` tooltip from `"Hide the hook setup prompt and hint for this agent"` to
  `"Don't show this reminder again for this agent"`. However, `HookBand::dismiss` (lines 84–113) writes the shared helm
  preference (`settings::dismiss_hook_setup_command(agent)`) that suppresses BOTH the launcher's setup offer (`R-XCQ5R`,
  `R-3D40R`) and this session-pane hint (`R-DWXAQ` in `CONTRACT/agent-integration.md`). A user clicking "Don't show
  again" based on the tooltip will not know they also disabled the launcher setup prompt.
- Verification: Read `hook_band.rs:26-34`, `84-113`, `163-168`, `205-209` and `CONTRACT/agent-integration.md`
  (`R-SF10P`, `R-DWXAQ`, `R-3D40R`).
- Fix: Reword lines 206–207 to state that automatic conversation tracking wasn't enabled for this session (rather than
  "couldn't"), and reword line 166 so the tooltip states it hides both the launch prompt and this reminder for the
  agent.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-sessions-terminal-and-smoke/f1` (finding), group `copy-sessions-terminal-and-smoke`, findings log line 1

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

Fix: when the two sentences are reworded, also say in the hint that setup applies to sessions started from then on, and
say the same visibly beside the switch. When the switch is already on, the hint could say only that this session was
started before setup.

Confidence: confirmed from source, not run. Bucket stays `other`. R-DWXAQ and R-SF10P describe the hint and neither
accepts leaving this out.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds one more misleading control on
the same band. The × says "Hide this hint for this session", and its accessible name says the same
(`crates/gui/farhelm-gui/src/session_pane/hook_band.rs:176-184`). The choice is kept only in memory of the current UI
session (lines 40-57). Sessions outlive the app, so a user who hides the hint, quits and reopens Farhelm sees it again
on the same session.

Fix it with the other wording on this band: say "Hide until Farhelm is reopened", or remember the choice with the
session. R-DWXAQ (`CONTRACT/agent-integration.md`) says that × "hides once", and
`hook_hint_dismissals_start_over_after_a_ui_reset` pins the reset, so the label is what is wrong. Confidence: confirmed
from source, not run. Bucket: `other`, since Don't show again is beside it and is saved.
