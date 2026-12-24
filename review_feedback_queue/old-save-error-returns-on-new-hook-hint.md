# The conversation-tracking hint can return with an error about an earlier Don't show again press

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If saving "Don't show again" on the conversation-tracking hint fails once, the message "Couldn't save your preference.
Try again." stays attached to that session. When the hint goes away and comes back for a later run, it shows that old
error although the user has pressed nothing.

## Details

Bucket: `other`. A stale, harmless message after a rare failure; no action or data is affected.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-goldens-4/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `FILTER.md`, "Rare, self-correcting glitches and imprecise diagnostics", is close, but a
refused or busy save is not one of its rare triggers, and the message does not correct itself.

Location: `crates/gui/farhelm-gui/src/session_pane/hook_band.rs:79`

Known.error is written on a refused save or a busy key (hook_band.rs, dismiss) and cleared only at the start of the next
dismiss press and by a UI reset (PerSession). follow retires the local x (known.hidden) as soon as the session's run no
longer qualifies, but leaves error alone, also when the shared dismissal becomes true. draw filters error by session key
only, so the next eligible hint for that session draws the old alert, role Alert included. The sibling trust hint clears
its line when the question ends, the hint is dismissed or the session closes (trust_band.rs follow, hide_settled;
R-0G3BT).

What is not a defect: showing the error when the user comes back to the same hint. R-0GZCQ (CONTRACT/global.md) says
"Every failed operation surfaces a concrete, actionable error in the client", and its exception for a failure after the
session left the screen names only trust hints (R-CJ2QS).

Route: open a live Grok or Antigravity (TUI) session showing the hint; press Don't show again while another preference
save is out, or have the helm refuse it; let the hint end (the conversation is captured, or the run ends); start a run
of the same session that again has no setup.

How to verify: a test in hook_band.rs that refuses PUT /api/preferences, pushes a row that no longer qualifies and then
one that does, and looks for hook-setup-band-error. No existing hook band test covers a refused save. Conclusion is from
source; not executed.

Fix: in follow, drop error where known.hidden is retired for the same (session, agent), and when that agent's shared
dismissal becomes true. Do not drop it merely because the session was left, unless the failure is logged and a rule
accepts that.

Confidence: confirmed from source.

Possible cover: none known; R-0G3BT covers the trust hints only.
