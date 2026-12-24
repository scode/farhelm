# With confirmations skipped, Replace on the recovery card ends shell tabs that the card hides

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A session's agent terminal is gone but a shell tab is still running. The session opens on the recovery card, which hides
all tabs. If you have Skip session confirmations on and press Replace on that card, the running shell and everything in
it is killed, and nothing on screen told you a tab was open.

## Details

Bucket: `highest`. Programs running in a shell tab are ended by one click with nothing on screen saying a tab is open.
Uncertain because R-CR7XB lists the card's Replace among the skipped questions.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-session-pane-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover: R-CR7XB (CONTRACT/destructive-consent.md) lists interrupted-card Replace
among what the switch skips, 'with consent from the state shown by that render'. The render shows no tab here, so it
does not accept this. The queued `trailing-bulk-replace-skipped-confirm-closes-tabs.md` is the marked bar's Replace; it
asks to check a single row's Replace but not the card, which hides the tabs.

Location: `crates/gui/farhelm-gui/src/session_pane/card.rs:622`.

The card replaces the whole terminal set, tab strip included (card.rs module docs, 'When'; session_pane.rs sync sets
mounted.set = None while card::shows). Tabs outlive the agent's terminal:
crates/farhelm-supervisor/src/service/terminals.rs:239-240, status.rs:685 lists host tabs whatever the agent terminal
is, and card_tests.rs missing_terminal() is exactly such a row (exited, terminal_missing, tabs 1), whose test asserts
'the still-listed shell tab is hidden'. The card's text (card.rs text()) never mentions tabs, and Replace's hover help
is only 'swap this session for a fresh conversation with the same settings'
(crates/gui/farhelm-gui/src/session_list/replace.rs menu_help). Nothing else in the GUI draws a session's open tabs:
outside tests info.tabs is read only by the terminal set, the guards and the question wordings.
SessionPane::replace_from_card passes target.skips_questions to replace::begin, which when skipped calls send(key,
delete::guard(row)) with no question; Replace has no counterpart of delete::asks_despite_skipping. For a row that lists
a tab the guard does not set refuse_if_tabs_open, so the supervisor closes the tab. R-MSEN9: 'When Skip session
confirmations skips a prompt, the click authorizes only the state the screen showed'; R-CR7XB: 'with consent from the
state shown by that render'; R-T55JR asks a destructive prompt to say what it stops. The screen showed no tab. Route to
the state in shipped code: the agent's terminal host ends while its tab hosts, separate processes, live on; and R-KZ016
states that an unconfirmed failed Restart 'leaves the session with no terminal' while R-RS0C3 keeps its tabs running.
The test for skipping on the card (card_tests.rs skipped_confirmations_replace_from_the_card_at_once) uses only an
interrupted row with the NothingAlive guard, so it does not cover a live tab.

Fix: ask on the card despite the switch when the row lists tabs (as Delete does), or show the open tabs on the card.

Verify: with skipping on, open missing_terminal("a") and click session-card-replace; one Replace is sent with a guard
that permits closing tabs and no question is drawn.

Exact guard: DeleteGuard::for_session (crates/farhelm-proto/src/lib.rs:3519) gives AgentEnded for an ended agent with
tabs, and Unconditional when the last status still reads live; neither refuses open tabs. The header's Replace
(crates/gui/farhelm-gui/src/session_pane/header.rs act_from_header) passes the same skipped flag to replace::begin while
the card shows, so it has the same gap. The header's Stop differs: its hover help says it closes the terminal tabs.
Route evidence: crates/farhelm-supervisor/src/service/core/host_restart.rs module docs, A replacement that fails: after
an unconfirmed failure the session then holds no terminal.

Confidence: confirmed from source; not run.

Possible cover: R-CR7XB lists interrupted-card Replace among the skipped questions, and a row's Replace is also skipped
although a row does not show tabs. The difference here is that the open session's own view hides the tabs. See also
R-3VXG8 and R-S4T8H (CONTRACT/session-view.md), and
`review_feedback_queue/trailing-bulk-replace-skipped-confirm-closes-tabs.md` for the same question about the marked bar.
