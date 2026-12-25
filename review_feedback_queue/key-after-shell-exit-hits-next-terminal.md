# A second Ctrl+D or Enter just after a shell exits acts on the terminal that took its place

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses Ctrl+D to close a shell in a terminal tab. The tab takes a moment to go, so they press Ctrl+D again. By
then the tab has vanished, and the terminal to its left is shown and has the keyboard. The second Ctrl+D ends that shell
too, together with anything it was running in the background. A repeated Enter goes the same way: if the agent is what
appears, it can submit a half-written prompt or confirm a "Yes" that the agent has already selected in a permission
question.

## Details

When the list no longer has the shown tab, `follow_tabs` (`crates/gui/farhelm-gui/src/terminal/set.rs:1551-1580`) picks
the nearest tab to its left, or the main terminal, and shows it. Focus moves with it if the closed terminal had it. No
question or pause follows, and nothing says that the terminal changed. Repeats of a held key are stopped; a new press is
ordinary input for the terminal that is now shown.

What the second press can cost: Ctrl+D at an empty prompt ends the next shell, and its exit ends its background jobs
without a word (`exit-in-tab-kills-detached-jobs.md`). For the agent, the captured permission screens of Claude Code and
Codex open with "Yes" selected, and Codex's says "Press enter to confirm"
(`crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/waiting-permission.txt:38-42`).

Verify in a GUI test: open two shell tabs, take the right one out of the list as an exit does, then press Ctrl+D and
check which terminal receives it.

Fix: after a terminal has taken another's place by itself, hold back Ctrl+D and Enter for a short pause, as approval
cards do for their answers, or show the change and wait for a click or another key first.

Suggested bucket: `highest`, uncertain. The key route is confirmed from source, and it can end a shell with running jobs
or approve an agent's request. The uncertainty is the timing: the second press has to come just after the switch. How
long an exit takes to remove the tab was not measured. If triage counts this as input the user aimed badly, `high` or
`other` fits.

Confidence: confirmed from source for the switch, the focus and the missing pause. How often people press twice is a
judgment.

Possible cover: R-5NHH8 (`CONTRACT/helm-connection.md`) accepts an action "in the sub-second window before the screen
updates". A press before the switch is on screen falls under it, a press after it does not. R-TJPYT covers held keys.
R-F9MX6 and R-GWJA3 (`CONTRACT/terminal-tabs.md`) specify which terminal follows and that it takes focus, without a
reason. R-X6VMT explains why the tab goes silently: "a tab's shell exiting is the user being done with the tab". That is
about the tab that went and not about the one that gets the key. The filter for races inside a sub-second window
excludes the loss of processes.

This came from the whole-product user-experience review at the reviewed commit. It was read from source, and nothing was
run.
