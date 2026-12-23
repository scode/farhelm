# With confirmations skipped, Delete ends a possibly running agent whose row shows no status

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

If the user has turned on Skip session confirmations, Delete on such a session ends an agent that may still be working,
on the first click. The row gives no hint of that: after reading 'Exited' it goes blank. With confirmations on, the
question does say the status is unknown and the agent may still be running.

## Details

Bucket: `other`. The user opted out of the question, and `R-CR7XB` specifies the skip. What no rule covers is that the
row does not say the agent may still run. Related: `trailing-refused-host-unknown-product-spec-conflict.md`.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `gui-consent/f3`

With confirmations skipped, Delete ends a possibly running direct agent whose host was refused for good while its row
shows no status: the skip is specified, but no rule covers the row not saying so

Location: `crates/gui/farhelm-gui/src/session_list/delete.rs:282` (findings log line 12).

Details, supported by source: asks_row (delete.rs:282) asks despite skipping only for environment sessions and open
tabs. A tabless Unknown row is neither, so Delete is sent at once with DeleteGuard::for_session's NoTabs guard
(crates/farhelm-proto/src/lib.rs:3519), which permits ending the agent. status::live and status::ended_words both return
None for Unknown (session_list/status.rs:324, :417), so the row draws nothing.

What the rules say. The skip itself is specified: R-CR7XB (CONTRACT/destructive-consent.md:213) skips 'session row and
bulk Delete' and header Delete, and its exceptions list only environment sessions, open tabs and R-HXPNJ's questions; an
unknown or running agent is not among them. A plainly Running agent is ended the same way. The rules do not, however,
discuss this state or accept it with a reason. R-MSEN9 says a skipped prompt 'authorizes only the state the screen
showed', and here the screen shows no state. R-9BG71's exception for an 'unknown agent' is about Restart, not Delete.
R-A2A3P's 'shows no status' known gap covers only a session nothing has classified yet after a supervisor restart, not a
permanent, authoritative Unknown. Row consent is otherwise sound: a press on a frame that still showed Exited carries
the ended-agent guard and is refused. How to verify: read the functions named. Fix: show a status for an authoritative
Unknown (for example 'Status unknown, may still be running') and say in R-CR7XB or R-MSEN9 that the skip covers it; or
add it to the states that always ask.

Suggested bucket: other. The user opted out of the question, and the switch already ends agents known to be running;
what is missing is the display. Confidence: confirmed from source, not from execution.

possible_cover: R-CR7XB for the skip; none for the blank row.

proposed_drop: only for the 'ends the agent without asking' half, on R-CR7XB: 'The off-by-default Skip session
confirmations switch in Settings skips: session row, header and bulk Stop; session row and bulk Delete; ... header
Restart, Replace and Delete'. That text states the behaviour but gives no reason and does not call it accepted. The
missing status is not covered and should be judged on its own.
