# A direct-agent session kept in the background waits out its reconnect delay after its host returns

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You send a prompt to a directly integrated agent and switch to another session. The agent's host drops away and comes
back. The hidden session is not told, so the prompt waits, and when you reopen the session you can watch "reconnecting"
for up to 30 seconds although Hosts says the host is connected.

## Details

Bucket: `other`. It heals by itself within 30 seconds, and Reconnect now ends the wait.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-session-pane-4/f2`, `gui-session-pane-1/l5`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: No rule accepts it. The 'Rare, self-correcting glitches' filter does not fit: submitted
work plus a host outage is not a narrow window.

Location: `crates/gui/farhelm-gui/src/session_pane.rs:633`.

SessionPane::sync calls set.reconnect_now only for the mounted session, when mounted.stale was true and the session is
no longer unavailable (session_pane.rs, 'The host answering again ends every reconnect wait'). It is the only non-button
caller of TerminalSet::reconnect_now (crates/gui/farhelm-gui/src/terminal/set.rs:1366). Sets in self.parked get no such
edge: prune_parked only drops them, and card::Follow reports the open session's changes and a parked session that is
over (gone, retired or in its recovery card), not a parked session whose host came back. On return a parked set is
mounted through Mounted::new, which sets stale:false, so if the host is already back there is no edge then either. The
stream's wait ends only on its timer, ReconnectNow or close (crates/farhelm-helm-client/src/terminal.rs, idle()); the
default ladder is 0.5, 1, 2, 4, 8, 15 s and then a probe every 30 s (crates/farhelm-helm-client/src/reconnect.rs:71-79),
so an outage of more than about half a minute reaches the 30 s wait. R-58N4A: 'When the host returns, retained terminals
retry promptly and automatically'. The tested path differs: crates/gui/farhelm-gui/src/terminal/set/tests.rs:6360
reopens the session while its host is still away, so the edge is seen, and never detaches the stream.

Fix: keep a stale reading per parked set and nudge on its recovery, or nudge when a parked set is remounted on a
reachable host.

Direct-agent side: a set is parked only while its main surface is a direct agent holding submitted work or a note
(R-CZFGC), so this always concerns DirectAgentView. Its reconnect_now
(crates/gui/farhelm-gui/src/direct_agent/view.rs:2574) acts only while reconnecting and passes the request to its
stream; nothing was found in the view that reads the row's stale flag and calls it by itself. Direct-agent streams use
the same ladder (R-FCWQN).

How to verify: by source, or extend
`a_parked_surface_waits_behind_the_unavailable_card_and_returns_when_the_host_answers`
(crates/gui/farhelm-gui/src/terminal/set/tests.rs:6360) so the row goes stale and fresh again before the session is
reopened, with the stream in a backoff wait.

The parked half of the fix could extend the store watch that `card::Follow` now keeps for parked sessions
(`SessionPane::parks_in_vain`).

Confidence: confirmed by source; not executed.
