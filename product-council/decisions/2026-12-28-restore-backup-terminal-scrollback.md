# Should restarting a terminal session after restoring an older backup recover scrollback from a still-running earlier terminal?

- Outcome: confident
- Reserved: yes, restarting a terminal session can permanently lose recoverable scrollback from a still-running earlier
  terminal
- Asked by: triage of trailing-restart-discard-recoverable-scrollback-restored.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-28

## The question

Suppose an earlier restart of a terminal-based agent session was interrupted so both the first terminal and the newer
second terminal are still running on the host. You then restore an older backup of the supervisor's saved state taken
before that restart (so the backup still records the first terminal). When the supervisor starts on that restored
backup, it scans for live terminals, finds the newer terminal temporarily unresponsive, and waits to reconnect to it —
and then that newer terminal dies. Before restarting the supervisor, you open the session and click Restart.

Today, when the dead newer terminal drops off, the supervisor leaves the session with no attached terminal instead of
scanning again to attach the still-running earlier terminal (even though restarting the supervisor would scan and attach
it). When you click Restart, Farhelm checks the earlier terminal recorded in the restored state to confirm it belongs to
the session before launching a fresh one, yet skips copying its scrollback because the session had no attached terminal.
The restarted session starts with empty scrollback (with no warning in the supervisor log), and the next supervisor
restart shuts down the earlier terminal. No files, credentials, or running work are lost, and the agent still resumes
its conversation.

The choices were:

- keep today's behavior and explicitly document in Farhelm's written rules that a session with no attached terminal
  restarts with empty scrollback even if an earlier terminal is still running;
- fall back to scanning for and attaching any still-running earlier terminal when the dead newer one drops off, so both
  viewing and Restart keep its scrollback;
- change nothing.

## As the user

I restore an older backup of the supervisor's saved state on a host where an interrupted restart happened to leave two
copies of a session's terminal alive; the newer terminal hangs and dies while the supervisor waits for it, and I click
Restart before the supervisor restarts again. My agent resumes its conversation and no files or work are lost, though
older scrollback above the screen from that earlier terminal is gone — even though restarting the supervisor first would
have found it.

## Decision

Keep today's behavior — when a terminal session has no attached terminal, Restart starts with empty scrollback — and
explicitly state in Farhelm's written rules that this holds even if an earlier unattached terminal is still alive after
a dead newer terminal drops off.

What remains:

- Earlier terminal scrollback is permanently lost on Restart with no warning in the supervisor log, even though
  restarting the supervisor first would have recovered it. This is avoidable by repeating startup's terminal scan when
  the dead newer terminal drops off, and it is small because hitting it requires stacking four unlikely coincidences at
  once (an interrupted earlier restart, restoring an older backup while both terminals still run, the newer terminal
  hanging and dying before reconnecting, and clicking Restart before the supervisor restarts), and only older scrollback
  from a superseded run is lost while the conversation still resumes.

Falling back to scanning for and attaching an earlier terminal when the dead newer terminal drops off was turned down
because it adds delicate reconnection logic to a sensitive part of Farhelm for a four-coincidence scenario that no
ordinary workflow hits.

## Why

No realistic workflow stacks an interrupted earlier restart, a live restore of an older supervisor database, a
transiently unresponsive newer terminal that then dies, and a Restart before the next supervisor restart, and the only
loss is older scrollback from a superseded run while the agent still resumes its conversation. Expanding
`probe_placeholder` and `install_readopted` (`crates/farhelm-supervisor/src/service/core/host_handover.rs`) beyond their
single-socket scope to rescan and adopt earlier hosts (~60–120 lines) adds delicate lock and handover complexity while
concurrent session operations remain possible.

The council recommended a ~5–10 line spec clarification (Option A) rather than dropping without changes (Option C)
because `CONTRACT/sessions-restart.md` `R-8Y3CF` mentions only gone or unreadable terminals, and
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` `R-KTME5` and `R-NKQG2` justify starting empty only
for a dead host or an ambiguous in-process restart — leaving a wording gap that caused reviews to keep flagging this
case.

## Where the members differed

All three agreed in Round 1 not to change code (rejecting Option B). B and C chose Option A (clarify the specification),
while A chose Option C (drop without spec changes, thinking `R-KTME5` and `R-NKQG2` already covered it). In Round 2, A
moved to Option A after the chair verified that `R-8Y3CF` and `R-KTME5`'s rationale assume a missing, dead, or
unreadable terminal rather than a surviving earlier terminal after backup restore. The best argument against Option A is
that adding spec text for an unsupported backup-restore edge case is wasted effort.

## Members' answers

### A, first answer

#### As the user

I can't come up with a realistic situation. I'd have to restore an old copy of Farhelm's database on a host where an
earlier restart had been interrupted and left two copies of a session's terminal running. The newer one would then have
to hang and die, and I'd have to press Restart before anything else restarted.

If it did happen, I'd have just restored a backup and would expect some rough edges. The agent would resume its
conversation and I'd be missing old scrollback. I'd shrug.

#### Decision

Do nothing. When a session has no terminal attached, Restart gives it a fresh, empty one.

#### Why

This needs several unlikely things at once, and the loss is only old terminal output. No files, running work or
conversations are lost. The maintainer has also said that a resumed agent is responsible for showing its conversation
again.

The choice between A and C barely matters to a user. I chose C because the rule is already written down. The spec for
launching terminals says that a session with no old terminal attached to read "restarts with an empty terminal". It also
accepts starting empty after an ambiguous failed restart, even while the old terminal still runs. A third statement for
this one route would add text without adding information.

B adds another way to attach terminals to a delicate part of the product, for a case nobody is likely to meet.

#### What the user would still run into

Old scrollback is missing after that Restart. Nothing fundamental requires it. Removing it means looking for earlier
terminals again when a newer one dies, about 60–120 lines. A typical user would never meet it.

#### Doubts

The product-level rule mentions only a terminal that is gone or unreadable, so someone may report this again. If that
matters, one sentence there (A) is harmless.

Option: C Confidence: confident Limits: small

### A, final answer

#### As the user

I can't come up with a realistic situation. I'd have to restore an old copy of Farhelm's database on a host where an
interrupted restart had left two copies of a session's terminal running. The newer one would then have to hang and die,
and I'd have to press Restart before Farhelm's service on that host restarted.

If it did happen, my agent would resume its conversation and I'd be missing old scrollback. Having just restored a
backup, I'd expect some rough edges.

#### Decision

Keep today's behavior: a session with no terminal attached restarts with an empty one. Say plainly in the specification
that this holds even if an earlier terminal is still running, and that this is accepted.

#### Why

It takes several unlikely things at once, and only old terminal output is lost. Searching again for earlier terminals
would add another way to attach them, in a delicate part of the product, for a case nobody is likely to meet.

The sentence is worth adding because the product-level rule currently suggests the opposite. It lists when Restart
starts empty: the old terminal is gone, or its scrollback can't be read or copied. Here the old terminal is running and
readable, so a reader would conclude that its scrollback is carried over.

#### What the user would still run into

Old scrollback is missing after that Restart, with no warning, although restarting Farhelm's service on the host first
would have found it. Nothing fundamental requires this. Removing it takes about 60–120 lines. A typical user would never
meet it.

#### Doubts

None.

#### What changed

I moved from C to A. I had said the rule was already written down. The detailed rule does say that a session with no old
terminal attached restarts empty, but its stated reason covers only a terminal that died. The product-level rule leaves
this case out and so implies a promise Farhelm doesn't keep. That's a real mismatch, and one sentence fixes it.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

After restoring a backup, I open a session that Farhelm couldn't reconnect to and choose Restart. I'd want any surviving
output back, particularly an error or command result that isn't in the conversation.

I would be surprised to learn that restarting the supervisor first could have recovered more history. I can't picture
routinely encountering the particular sequence that makes that difference.

#### Decision

Allow Restart to start with empty scrollback when Farhelm has no terminal attached to the session. Explicitly document
that this can happen even when an earlier terminal survives.

#### Why

The earlier terminal really can contain recoverable output. The existing test establishes that a subsequent supervisor
startup can find it. The maintainer's decision about discarding the last screen on Restart doesn't settle this question
about older history.

Nevertheless, this requires restoring an older database, surviving overlapping terminal launches, the newer terminal
being temporarily unreachable and then dying, and restarting the session before another supervisor startup.

The reconnect path deliberately contacts only the terminal it was waiting for. Expanding that into another search
requires deciding which earlier launch is safe to adopt and keeping that decision consistent with concurrent lifecycle
operations. I wouldn't add that complexity for this combination of failures.

#### What the user would still run into

Earlier output can disappear permanently, without a failed-copy warning, even though restarting the supervisor first
could have recovered it. Repeating startup's search when the newer terminal is confirmed gone would avoid this. The loss
could matter, but the combination of prerequisites makes it exceptionally unlikely.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

After restoring a backup, I open a session that Farhelm couldn't reconnect to and choose Restart. I'd want any surviving
output back, particularly an error or command result that isn't in the conversation.

I'd be surprised to discover that restarting the supervisor first could have recovered more history. I can't picture
routinely encountering the sequence that makes that difference.

#### Decision

Allow Restart to start with empty scrollback when Farhelm has no terminal attached to the session. Explicitly cover the
case where an earlier terminal survives after restoring a backup.

#### Why

The earlier terminal can contain recoverable output. The existing test establishes that a subsequent supervisor startup
can find it.

Nevertheless, this requires an interrupted restart leaving two terminals, restoration of an older database, the newer
terminal becoming unreachable and dying, and a session Restart before another supervisor startup.

Expanding reconnection beyond the terminal it was waiting for requires deciding which earlier terminal is safe to adopt
while other session operations remain possible. That complexity outweighs the benefit here.

#### What the user would still run into

Earlier output can disappear permanently without a failed-copy warning. Repeating startup's search when the newer
terminal is confirmed gone would avoid this. The loss could matter, but the combination of prerequisites makes it
exceptionally unlikely.

#### Doubts

None.

#### What changed

A correctly points out that the implementation-level rule already describes starting empty without an attached terminal.
Its rationale assumes a dead terminal, though, and the product promise covers missing or unreadable history. Neither
explains deliberately passing over readable history in this case. One clarification resolves that discrepancy.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

To hit this, an earlier restart of a terminal session would have to be interrupted so both run 1's and run 2's terminals
are still alive; I would then restore an older backup of the supervisor database taken before that restart while both
terminals still run; on startup, run 2 would happen to be briefly unresponsive and then die before reconnecting; and
before restarting the supervisor, I would click Restart. Even in that four-step pileup, my agent still resumes its
conversation and no files, credentials, or running work are lost—only older scrollback above the screen from run 1 is
absent.

#### Decision

Keep today's behavior—starting with an empty scrollback when a terminal session has no currently attached terminal—and
document this explicitly in Farhelm's specification.

#### Why

No realistic workflow routinely stacks an interrupted earlier restart, a live restore of an older supervisor database, a
transiently wedged newer terminal that then dies, and a Restart before the next supervisor restart. The loss is small
(only older scrollback above the screen from a superseded run, while the conversation itself still resumes). Today
`probe_placeholder` and `install_readopted` (`host_handover.rs`) deliberately inspect only the single socket the
placeholder owns so background readoption stays simple and cannot accidentally claim another runtime's host; adding
multi-record fallback scanning there (~60–120 lines) adds delicate lock and state-machine complexity for a
four-coincidence edge case. This also matches the already-accepted rules (`R-KTME5`, `R-NKQG2`) that a terminal session
without an attached runtime restarts empty.

#### What the user would still run into

- **Older scrollback lost on Restart after a dead placeholder drops off:** In that four-coincidence sequence, viewing
  the session before restarting shows no attached terminal and Restart starts with empty scrollback instead of carrying
  over run 1's scrollback. Avoidable via Option B (rescanning for an earlier live host when the dead newer launch drops
  off); small, because a typical user would not plausibly hit all four coincidences together.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

To hit this, an earlier restart of a terminal session would have to be interrupted so both run 1's and run 2's terminals
stay alive; I would then restore an older backup of the supervisor database taken before that restart while both
terminals still run; on startup, run 2 would happen to be briefly unresponsive and then die before reconnecting; and
before restarting the supervisor, I would click Restart. Even in that four-step pileup, my agent still resumes its
conversation and no files, credentials, or running work are lost—only older scrollback above the screen from run 1 is
absent.

#### Decision

Keep today's behavior—starting with an empty scrollback when a terminal session has no currently attached terminal—and
add a brief clarification in Farhelm's specification that this applies even if an earlier unattached terminal is still
alive after a dead newer launch drops off.

#### Why

No realistic workflow stacks an interrupted restart, a live restore of an older supervisor database, a transiently
unresponsive newer terminal that then dies, and a Restart before the next supervisor restart. The loss is only older
scrollback from a superseded run while the conversation still resumes. Expanding `probe_placeholder` /
`install_readopted` (`host_handover.rs`) beyond its single-socket scope adds ~60–120 lines of delicate handover and
locking complexity for a four-coincidence leftover. Clarifying `R-8Y3CF` / `R-KTME5` in ~5–10 lines (Option A) costs
almost nothing and closes the exact wording gap that caused this finding to be raised.

#### What the user would still run into

- **Older scrollback lost on Restart after a dead placeholder drops off:** In that four-coincidence sequence, viewing
  the session before restarting shows no attached terminal and Restart starts empty instead of carrying over run 1's
  scrollback. Avoidable via Option B (rescanning for an earlier live host when the dead newer launch drops off); small,
  because a typical user would never plausibly hit all four coincidences together.

#### Doubts

None.

#### What changed

Held Option A. All three of us agree not to change code. Member A's strongest argument for dropping (Option C) is that
`R-KTME5` and `R-NKQG2` already cover starting empty; however, the chair verified that `R-8Y3CF` mentions only gone or
unreadable terminals and `R-KTME5`/`R-NKQG2` only justify dead hosts and ambiguous in-process restarts. Even Member A
noted one sentence is harmless to stop repeat reports, making Option A clearly better than C.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer disagreed with adding a specification note for this case. They left the council rating pill unselected
and wrote in the council feedback box: "Restoring a supervised database is a completely unsupported random act of
violence against Farhelm. This is not even worth wasting specs time on. Agents should ignore stuff like this because
this falls into the category of the user doing crazy things that are not supported. And we do not add a bunch of
complexity for that." In triage they chose "Drop without changes", leaving out the council's recommended specification
clarification (Option A).
