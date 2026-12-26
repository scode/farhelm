# Refused Restarts give advice meant for a program, such as "refresh the session"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a Restart is refused, the red line on the session tells the user to do things the app cannot do. A user whose agent
started working a moment before the click reads "confirm stopping it and send the restart again with that consent",
although no question is open. Pressing Restart again would ask it. A user whose saved Codex conversation is gone reads
"the exact Codex transcript is missing or inconsistent; nothing was relaunched - refresh the session". A Pi or OMP user
is told to "refresh the session and re-present the offer". Sessions have no refresh. The user looks for one and finds
none, and is not told what does help: Replace, or Restart with and a conversation ID.

## Details

The helm passes the host's words through and the app draws them behind "Restart: "
(`crates/gui/farhelm-gui/src/session_list/outcome.rs:77-83`). The app has refresh controls only for containers and
sandboxes. Sessions update by themselves. The texts, all in `crates/farhelm-supervisor/src/`:

- `service/core.rs:4114-4128`: "send the restart again with that consent", when the agent started working and the click
  asked nothing. `farhelm agent restart` without `--stop-if-running` gets the same sentence, which does not name the
  flag.
- `service/core.rs:4166-4172`, `13604-13610` and `13637-13643`, and `service/core/direct_agents.rs:3398-3402`: "Refresh
  the session rather than retrying". For an agent that has not reported its conversation yet, trying again a little
  later is what works.
- `service/core.rs:8458-8463` (Pi and OMP) and `14119-14131`: "refresh the session and re-present the offer".
- `service/core/vendor/codex.rs:56-57`: the Codex sentence above. An ordinary click reaches it, because the app still
  offers Restart when the file has gone. `service/core/direct_agents.rs:3673-3678` ends in similar advice.
- `agent_kind/mod.rs:2841`: "this Codex conversation has no verified foreground resume target: its legacy identity is
  unattributed, or its exact record is unavailable". It is returned before the ordinary reason, which does name Replace.

A fix ends each refusal with the user's next step. For example: "The agent started working, so it was not restarted.
Press Restart again to confirm stopping it." Or: "Codex's saved record of this conversation is missing or has changed,
so it can't be resumed. Nothing was stopped. Replace starts the session over, or use Restart with to name another
conversation." Drop the refresh advice everywhere. The Restart with branch at `service/core.rs:13670-13673` already
omits it. The words have to suit both the app and the command line, where `farhelm agent` has no replace. Several tests
pin parts of the texts, among them `a_never_prompted_codex_restart_says_when_restart_becomes_available` and
`crates/farhelm/tests/e2e/codex_identity.rs:1630-1633`.

A related gap on the same path: R-816JY says that a missing conversation file withdraws Resume and records a
notification. Codex does so. The Pi and OMP path (`service/core.rs:8441-8464`) records none, so the line above is the
only place that mentions the file.

Confidence: confirmed from source for every text, the display and the missing control. Not observed running. Suggested
bucket: other, because these are wrong directions on uncommon refusals and nothing is lost by them.

R-0GZCQ asks for a concrete, actionable error. R-2AHS7 specifies the refusal for a working agent without its words.
R-ATR1C says that a stale request is rejected "so the user can refresh", which assumes a control that does not exist and
should be corrected with the fix. Related: `failed-restart-hides-stopped-agent.md` and
`old-session-refusals-say-launch-kinds.md`. This came from the whole-product user-experience review.

For the missing Codex conversation, the refusal should name the file and say that putting it back also helps. The
refusal after a read error says neither which file nor why. The file is checked only when the user presses Restart
(`crates/farhelm-supervisor/src/service/core.rs:13750-13754`). The notification raised beside a missing file
(`crates/farhelm-supervisor/src/service/notifications.rs:315-320`) says what happened and names no next step, although
R-S25PS asks notifications to say what the user can do. To verify, delete the conversation file of an ended Codex test
session and press Restart.
