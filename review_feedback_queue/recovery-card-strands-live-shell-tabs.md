# When a session's agent terminal is gone, its running shell tabs can no longer be reached

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You have a shell tab running next to your agent. The agent's terminal is lost. The session now shows only a card, and
the tab, although still running, cannot be opened, watched or typed into. If the session cannot resume, the card offers
only Replace, which kills the tab.

## Details

Bucket: `high`. A severe but rare loss of access to running work. The work itself ends only on a later action, which
names the tabs when confirmations are on. It could be argued highest because every remaining way forward ends the tab
when the session cannot resume.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-session-pane-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-S4T8H (CONTRACT/session-view.md) requires the hiding: 'While the recovery card shows,
the pane makes no attach attempt and hides the terminal tab strip.' Its detail section gives no reason and accepts no
loss of live tabs, so it only describes the behavior.

Location: `crates/gui/farhelm-gui/src/session_pane.rs:581`.

SessionPane::sync drops the whole TerminalSet while card::shows (session_pane.rs, the branch that sets mounted.set =
None when card), so live tab streams are closed and the strip is not drawn. The supervisor keeps the tabs and lists
them: crates/farhelm-supervisor/src/service/terminals.rs:239-240 ('a tab outlives its agent's terminal'),
crates/farhelm-supervisor/src/service/status.rs:685. card_tests.rs
missing_terminal_opens_on_recovery_until_the_host_reports_one pins the hiding. A Restart brings the tabs back (R-RS0C3),
but where restart::offered is false the card offers only Replace or Replace with, and Stop, Replace and Delete all close
tabs (R-CBH9A). No command-line way to attach to a tab was found (crates/farhelm/src/main.rs has no attach command).
Spec soundness: R-S4T8H ('While the recovery card shows, the pane makes no attach attempt and hides the terminal tab
strip') gives no reason and does not consider live tabs, while R-CBH9A and R-RS0C3 promise that tabs keep running; for
an interrupted session after a reboot the tabs are gone too (R-W8CDF), so the hiding is only harmless there.

Route: the agent's terminal host ends on a host that stays reachable, or an unconfirmed failed Restart leaves no
terminal (R-KZ016).

Fix: keep the strip and the shell tabs while tabs are listed, and draw the card in the main tab's place only; or say on
the card that N tabs are still running.

Route evidence: crates/farhelm-supervisor/src/service/core/host_restart.rs module docs, A replacement that fails: after
an unconfirmed failure the session then holds no terminal, while crates/farhelm-supervisor/src/service/core.rs
(held.tabs, restarting_tabs) keeps its tabs running across the Restart. The farhelm command line was checked: its
commands can stop or delete a session with its tabs but not attach to one.

Confidence: confirmed from source and the existing test's assertion; not run.

Possible cover: R-S4T8H, whose rule text requires the hiding without saying why, which is not an acceptance.
