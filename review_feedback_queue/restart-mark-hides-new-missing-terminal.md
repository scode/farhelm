# After restarting an interrupted session, losing its new terminal shows endless reconnecting instead of the recovery card

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You restart a session that a reboot interrupted. If its new terminal is lost almost at once, the pane keeps saying
"Session unavailable — reconnecting" and never shows the card that explains that the terminal is gone and offers Restart
and Replace. The header's Restart and Replace stay usable.

## Details

Bucket: `other`. The user sees the wrong card with no cause, but nothing is lost and the header's Restart and Replace
still work.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-session-pane-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Not dropped under 'Rare, self-correcting glitches': the trigger is a narrow window, but
the wrong card stays until the host goes stale, the row leaves the list or another Restart succeeds. R-BQP53
(session_pane/CONTRACT.md) allows dismissing the card early for a stale absence, not hiding a new one.

Location: `crates/gui/farhelm-gui/src/session_pane/card.rs:206`.

restart_finished (card.rs:206) marks the session key only; the mark does not remember which reason (Interrupted) it
answers. shown_reason (card.rs:135-137 region) hides every reason while the mark stands, and forget_settled drops the
mark only when reason(row) is None or the row is gone. An interrupted row stays Interrupted after the Restart reply
because the helm keeps the old status over the reply's provisional Unknown. If the next listing then reports
terminal_missing, reason() goes straight from Interrupted to MissingTerminal without passing None, so the mark survives
and hides the new, true reason until the host goes stale, the row leaves the listing or a later Restart succeeds. What
the pane shows meanwhile: the supervisor refuses the agent attach as NotFound
(crates/farhelm-supervisor/src/service/terminals.rs:262-315) or ends the live stream with 'session terminal ended'
(crates/farhelm-supervisor/src/service/connection.rs, ForwarderEnd::TerminalEnded); the helm relays a main-terminal
refusal as code other (crates/farhelm-helm/src/terminal.rs, refused_attach_notice; the refused_as_missing_tab doc says
the client keeps retrying and the account reaches only its log); detach_stops
(crates/farhelm-helm-client/src/terminal.rs:604) returns false for other, so the stream stays Reconnecting, and
chrome::status_line (crates/gui/farhelm-gui/src/terminal/chrome.rs:161) gives no red band. The user therefore gets the
reconnect card with no cause. This contradicts R-ZW3YM ('When a reachable host reports a session has no agent terminal,
the pane shows its metadata and a recovery card explaining the missing terminal') and R-48MNQ's exception ('the recovery
card (R-ZW3YM) takes over when a reachable host reports no agent terminal').

Fix: store the reason (or the row's run/evidence) with the mark and drop the mark when the row gives a different reason.

Verify with a card test: Interrupted row, restart_finished(key,false), then push the row as non-Interrupted with
terminal_missing=true and expect the card.

If the supervisor still holds the dead terminal's handle, the attach is accepted, the last screen is replayed and the
stream is dropped again on every retry, so the reconnect card alternates with that old screen. If it holds no handle,
the attach is refused and the reconnect card stays. Neither case shows a cause or an exit line.

Confidence: likely. Unverified premise: how often a new terminal host dies before the first listing after the reply; the
state logic itself is read from source, not run.

Possible cover: R-BQP53 and the card.rs module docs ('an exited row whose terminal is still listed as missing retains
the mark until terminal presence is refreshed'), which describe stale absence, not a new one.
