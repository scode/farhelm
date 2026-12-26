# An interrupt while disconnected, and what waits after a stop, go unexplained

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

If the connection to the host has dropped, pressing Escape or Ctrl+C to stop the agent is thrown away without a word and
the agent works on. Enter in the same state does say that nothing was sent.

After a stop that the agent is slow to honor, a correction the user sends shows as queued with no reason given, although
this agent normally takes prompts while it works. Pressing Escape once more then takes that correction back out of the
queue. Nothing shows that a take-back is under way while the host has not confirmed it.

## Details

Bucket: `high`, from the whole finding. Its main part is fixed: the activity line now says that the agent is stopping,
and after ten seconds that it still runs and what ends it (`R-ATSYP`, `R-P2FZ3`). What is left is rarer.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

When the view is not live, or covered, neither key finds anything it may stop, and nothing says so
(`crates/gui/farhelm-gui/src/direct_agent/view.rs`, `escape` and `interrupt`).

After a cancel no prompt goes out until the agent ends the turn (`mid_turn_open`,
`crates/farhelm-supervisor/src/direct_agent/acp.rs:3455-3464`), and nothing limits that wait. Taking back a queued
prompt is silent while the host's confirmation is outstanding (`retract`, `view.rs:4267-4290`).

Verify by dropping the connection during a turn and pressing Escape, and with an agent stub that ignores
`session/cancel`: press Escape, then send a prompt.

Fix: while disconnected, refuse the press with the same kind of note as Enter. While a stopped turn runs on, let the
queued row say that it waits for that turn to end.

Confidence: confirmed from source. Possible cover: `R-DBDAA` (what the keys do) and `R-7SXR6` (a prompt waits after a
cancel) describe the behavior; none accepts showing nothing.
