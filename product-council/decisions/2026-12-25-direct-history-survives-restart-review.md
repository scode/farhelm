# Follow-ups after making chat history survive restarts

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of direct-history-survives-restart
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes to Farhelm's chat sessions (where you talk to an agent through Farhelm's own chat interface rather than a
raw terminal) fixed sent messages so they accurately show whether they were delivered after a reconnect, kept
conversations when you press Restart during a reload, raised the reconnect wait to 60 seconds so long conversations can
open over slow connections, hardened failed-launch cleanup on Mac, added Restart warnings for unstopped Podman
containers from the previous agent, and stopped keeping ended sessions' conversations in memory once you switch away.
Seven follow-up questions came out of reviewing those changes:

1. **Failed Restart on a Mac when the launch helper dies before Farhelm identifies the new agent:** Farhelm runs each
   agent inside a small background helper process. On Linux, systemd also keeps each agent in a process group that
   Farhelm can clean up reliably. On a Mac, without systemd, Farhelm marks processes it launches (using an environment
   variable) and asks the helper which agent process it started so it can confirm that process ended. If a new chat
   session fails to start on a Mac and the helper dies before reporting which agent process it started, Farhelm warns
   you and treats cleanup as unconfirmed—so an agent that clears its environment variables (removing Farhelm's marker)
   cannot quietly keep running in the background. On a failed Restart on a Mac, however, if the helper holding the new
   agent disappears before reporting which agent process it started, Farhelm still treats cleanup as finished with no
   warning, even though a marker-clearing agent could keep running and clash with a later Restart. Should Farhelm leave
   failed Restart as is, change failed Restart to warn and treat cleanup as unconfirmed in this case (matching failed
   new-session launches), or redesign how the helper records and reports the agent's identity before launch so Farhelm
   cannot lose track if the helper exits early?
2. **Failed new-session launch when the launch helper hangs after answering once:** When a new chat session fails to
   start (on Mac or Linux), Farhelm cleans up the launch helper by first connecting to verify that the helper belongs to
   this session (so Farhelm never signals an unrelated process), then asking which agent process it started. If the
   helper answers that first check—confirming it belongs to this session—and then freezes without answering the
   follow-up question or exiting, Farhelm no longer signals the helper to stop. Before these changes, Farhelm did signal
   it. Today the broken session stays in your list with an unconfirmed-cleanup warning (so Delete can still try to end
   it), but the helper and its agent can keep running in the background until you delete the session. Should Farhelm
   leave this as is, or remember the helper's verified identity from the first check and still signal it to stop if the
   follow-up check freezes, while keeping the session listed with the unconfirmed-cleanup warning?
3. **Warnings from an interrupted or failed reload surviving until a Restart succeeds:** When you restart a chat agent,
   Farhelm draws a Restart divider line in the conversation. When the new agent later reloads the full conversation
   history from its own storage, that fresh copy replaces everything above the divider line while keeping warnings that
   sit below it. Pressing Restart while a conversation is reloading now keeps the earlier conversation and its warnings.
   However, if that Restart fails with cleanup confirmed (restoring the earlier conversation view) and you later press
   Restart again—or even after a single ordinary failed reload followed by pressing Restart to recover—warnings carried
   into or emitted during that interrupted or failed reload do not stay protected across the next Restart: warnings from
   the interrupted reload are lost, and earlier warnings (such as a notice that a message was not delivered or a
   permission answer was cancelled) end up above the Restart divider line where the next full reload quietly wipes them
   out. The conversation text itself survives. Should Farhelm leave this as is, or keep warnings carried into or emitted
   during an interrupted or failed reload below the Restart divider line until a Restart actually succeeds and opens the
   conversation?
4. **Keeping the old-agent-ended line across an unconfirmed failed Restart after a reload exit:** If the old chat agent
   exits while a conversation is reloading, and a subsequent Restart fails without confirming cleanup, a later Restart
   keeps the conversation and all of its warnings, but omits the single line noting that the old agent had ended (along
   with its exit code or signal). Nothing you wrote and no warning is lost. Should Farhelm leave this missing line
   alone, or plan a follow-up to preserve that old-agent-ended line across this failure sequence?
5. **Warning when a failed Restart's new agent started a Podman container that fails to stop:** On Linux, Restart now
   warns you when a Podman container started by the _old_ agent could not be confirmed stopped. However, if a Restart
   fails after the _new_ agent has already started a Podman container during launch, and Podman then fails to stop that
   container during cleanup, that container can keep running with no warning from Farhelm. This affects both chat and
   terminal agents. Should Farhelm leave failed-Restart cleanup as is, or plan a follow-up so failed-Restart cleanup
   warns about unstopped Podman containers started by the new agent as well?
6. **Preserving reload warnings on both failed reload and agent exit during reload:** Pressing Restart during a
   conversation reload now keeps warnings, but warnings issued while a conversation is reloading (such as a notice that
   a message may not have arrived after a brief drop, or that a permission request was cancelled) are still lost if the
   reload fails or if the agent exits during the reload—the earlier conversation is restored, and the warning vanishes.
   Existing planned work on keeping typed and undelivered messages across reloads and restarts already covers keeping
   reload warnings when a reload fails, but does not cover an agent exiting during a reload. Should Farhelm leave the
   agent-exit-during-reload case out, or expand that planned message-preservation work so warnings issued during a
   reload are explicitly preserved and tested in both cases?
7. **Anything else needed beyond items 1–6:** Looking at everything that landed in these history-and-restart changes,
   does anything else need a fix or follow-up? In particular, now that Farhelm waits up to 60 seconds for a long
   conversation to open when reconnecting, the reconnect card still displays an enabled **Reconnect now** button whose
   tooltip promises to try reconnecting right away, even while a reconnect attempt is already underway and clicking it
   does nothing.

## As the user

1. I press Restart on a chat agent on my Mac and the Restart fails. I expect either that nothing was left running or
   that Farhelm tells me something might still be running. If Farhelm says nothing, I fix the problem and press Restart
   again, unaware that a leftover agent from the failed attempt could still be running in the same folder and clashing
   with the new one.
2. I try to start a new chat session and it fails, leaving a broken session in my list saying Farhelm could not confirm
   cleanup finished. I appreciate the warning, but I may not press Delete right away—and meanwhile an agent I thought
   had failed to start could still be running and touching files in my folder even though Farhelm had already verified
   its launch helper and could have tried to stop it.
3. My conversation fails to reload—or looks stuck so I press Restart, that Restart fails, and I press Restart again.
   When the conversation comes back, the warning telling me that a message never arrived or a permission answer was
   cancelled has disappeared. Even if an unsent message is still waiting in my input history, nothing in the
   conversation warns me to check for it, so I sit waiting for work the agent never received.
4. My agent dies while reloading its conversation. I press Restart, that attempt fails without confirming cleanup, and I
   press Restart again. Now I have a working agent, my full conversation, all of its warnings, and a Restart divider
   showing where the new run began. I already knew the old agent had died before I restarted, and an ordinary Restart
   does not add an exit line either; at most I might miss the exit code or signal if I were troubleshooting repeated
   crashes.
5. I press Restart on a Linux host and the Restart fails while starting the new agent. For a container to escape here, a
   brand-new agent that has not even finished launching (for a chat agent, before Farhelm has initialized it or sent it
   a prompt) would have to launch a Podman container right away—for example from a custom startup script—and then both
   the launch and Podman's stop attempt would have to fail. If that happened, I would miss a container-ID warning in
   Farhelm, though Farhelm still tells me the Restart failed and I can find and remove the stray container with ordinary
   Podman commands.
6. While my agent is reloading its conversation, Farhelm warns me that a message I sent may not have arrived. Then the
   reload fails, or the agent exits mid-reload. When the session comes back, my earlier conversation is restored and the
   warning I briefly saw (or missed while looking at another session) is gone. Whether the reload failed on its own or
   because the agent exited makes no difference to me—either way I assume the agent received my message.
7. I reopen a long conversation over a slow connection, or after a brief drop when the host opens the connection and
   goes quiet. The reconnect card says Farhelm is reconnecting and sits there for up to a minute, with an enabled
   **Reconnect now** button underneath whose tooltip promises to try reconnecting right away. I click it, nothing
   happens, I click it again, and I cannot tell whether Farhelm is still working, stuck, or ignoring me.

## Decision

1. **Warn and treat cleanup as unconfirmed on failed Restart when the helper disappears before identifying the new agent
   — confident:** Fix failed Restart on a Mac so that when the launch helper dies before Farhelm identifies the new
   agent, Farhelm warns you and treats cleanup as unconfirmed, matching failed new-session launches. Redesigning how the
   helper launches and records the agent's process identity before starting it was turned down because it adds startup
   latency and requires older running helpers to stay compatible across Farhelm updates, all to narrow a rare race.
   - _Limits:_ If the helper disappears in that window and an agent that clears Farhelm's process marker survives losing
     its helper, Farhelm warns you instead of staying silent, but still cannot stop that agent automatically (and Delete
     may not find it either). Likewise, if the helper has already exited before Farhelm even connects to it during
     cleanup, Farhelm sees no running helper to query and assumes no agent was left behind, so neither new sessions nor
     Restarts warn (a marker-clearing agent could still escape if the helper crashed that early). Recording the agent's
     identity before launch would narrow those gaps (avoidable). Also, whereas a failed Restart with confirmed cleanup
     restores the earlier conversation view, an unconfirmed-cleanup warning instead hides the earlier conversation until
     the next Restart brings it back (avoidable by showing the earlier conversation alongside the warning). Both limits
     are small because hitting a helper crash at that exact moment alongside a marker-clearing agent that survives its
     helper is rare, and the warning prevents a silent clash.
2. **Retain the verified helper identity on failed new-session launch and still signal it if the follow-up check hangs —
   confident:** Fix failed new-session cleanup so that once Farhelm has verified a launch helper belongs to the failed
   launch, it remembers that verified helper and still signals it to stop if the follow-up check freezes, while keeping
   the session listed with its unconfirmed-cleanup warning until cleanup is confirmed. Leaving it to manual Delete was
   turned down because this is an unintended regression, an overloaded host can cause both the launch failure and the
   freeze, and Farhelm should try everything safe to stop the agent before asking you to delete the session.
   - _Limits:_ If the helper freezes before answering Farhelm even once, Farhelm still refuses to signal it rather than
     risking stopping an unrelated process (necessary for safety). Even after Farhelm signals the helper, an agent that
     survives losing its helper—and on a Mac, clears Farhelm's process marker—can keep running until manual cleanup
     because the helper never reported the agent's identity (necessary when the helper never answered; narrowing it
     further would require the pre-launch identity recording turned down in item 1, small).
3. **Keep warnings from an interrupted or failed reload below the Restart divider until a Restart succeeds —
   confident:** Fold into the existing planned work on keeping typed and undelivered messages across reloads and
   restarts (alongside item 6) that warnings carried into or emitted during an interrupted or failed reload stay below
   the Restart divider line across subsequent Restarts until a Restart actually succeeds and opens the conversation,
   with each warning shown once. Leaving this as is was turned down because it happens on an ordinary failed reload
   followed by Restart—not only a double-Restart—and silently dropping delivery or cancellation warnings right when you
   recover leaves you unaware an instruction never arrived.
   - _Limits:_ When Farhelm cannot establish whether an agent received a message, the preserved warning can only state
     that uncertainty (necessary). Very long conversations hitting Farhelm's transcript size limit can still trim older
     messages and notices, and an abrupt host crash before saving can still lose unsaved notices (both necessary
     bounds).
4. **Leave the missing old-agent-ended line alone — confident:** Do not plan a separate follow-up to preserve the
   old-agent-ended line when an agent exits during a reload and a following Restart fails without confirming cleanup. If
   the warning-preservation work (items 3 and 6) ends up preserving the exit line naturally as a side effect, that is
   welcome, but it is not required. Planning a dedicated follow-up was turned down because nothing you wrote and no
   actionable warning is lost, reaching this requires an unusual chain of failures (exit mid-reload, then a Restart that
   fails without confirming cleanup, then another Restart), and a full reload replaces older exit lines above the
   divider anyway.
   - _Limits:_ In that failure sequence, the transcript omits the line showing that the earlier agent exited and with
     which exit code or signal (avoidable by carrying the exit line alongside the recovered conversation and warnings;
     small, because the sequence is rare, you already saw the exit before restarting, and only a historical diagnostic
     line is missing).
5. **Leave failed-Restart cleanup without new-agent Podman container warnings — confident:** Leave failed-Restart
   cleanup as it is without adding Podman failure warnings for containers started by the new agent before launch
   finished, keeping the existing warning for containers started by the previously running agent. Adding new-agent
   Podman warnings for both chat and terminal agents was turned down because hitting this gap requires starting a
   container before the agent finishes launching plus two separate failures, the consequence is a mild, recoverable
   stray container with no lost work, and reporting unstopped Podman containers from a failed Restart's new agent for
   both chat and terminal sessions is disproportionate work.
   - _Limits:_ If a custom startup script or fast-starting terminal agent launches a Podman container during a Restart
     that fails mid-launch, and Podman fails to stop it, Farhelm does not warn you with that container's ID (avoidable
     by adding new-agent Podman failure warnings to failed Restarts for both chat and terminal sessions; small, because
     this combination is unlikely to affect a typical user and no work is lost).
6. **Preserve reload warnings on both failed reload and agent exit during reload — confident:** Expand the planned
   message-preservation work so warnings issued during a conversation reload are explicitly preserved and tested both
   when the reload fails and when the agent exits during the reload (making sure each warning appears once without
   repeating conversation text from the incomplete reload), paired with item 3. Leaving the agent-exit case out was
   turned down because both outcomes look identical to the user and covering the exit case explicitly adds almost no
   extra work.
   - _Limits:_ None for the failed-reload or exit-during-reload step itself once the planned work lands (carrying those
     warnings across a subsequent Restart is handled by item 3; when Farhelm cannot know whether an agent received a
     message, the preserved warning continues to reflect that uncertainty, which is necessary).
7. **Keep the 60-second wait and make Reconnect now visibly unavailable while an attempt is underway — confident:** Keep
   the 60-second wait so long conversations can open over slow connections, and add a small follow-up making **Reconnect
   now** visibly unavailable (explaining why, without losing keyboard focus or flickering awkwardly on quick attempts)
   while a reconnect attempt is already underway, enabling it again during scheduled retry waits, across both chat and
   terminal sessions. Nothing else beyond items 1–6 needs a follow-up. Letting **Reconnect now** cancel and restart an
   in-flight attempt was turned down because an impatient click on a slow connection would discard a conversation that
   was nearly loaded; having the helm report loading progress to the app was turned down as disproportionate for now.
   - _Limits:_ If a host opens a connection and then sends nothing, Farhelm still waits up to 60 seconds before retrying
     automatically, and a maximum-length conversation (about 1 MB) still times out on connections slower than roughly 17
     KB/s (avoidable by having the helm report loading progress or adding a separate way to abandon an active attempt;
     small, because connections that open and then stop sending data are uncommon, Farhelm retries automatically, and 17
     KB/s is far below the connection speeds Farhelm aims to serve).

## Why

1. A false "all clear" is worse than a rare extra warning, and the maintainer's 2026-12-24 triage favored fixing silent
   failures with meaningful consequences. In `crates/farhelm-supervisor/src/service/core/direct_agents.rs`,
   `end_agent_host_rooted` already returns `child: Err(why)` when the helper dies before `pin_child` completes. Failed
   new sessions of both kinds and failed Restarts of terminal agents already pass that error into `sweep_failed_start`
   (honoring `R-TMNM3`), whereas failed Restart for Farhelm-interface agents currently drops it with
   `child.ok().flatten()`, creating the asymmetric exception documented in `R-KQHJK`. Passing the error through and
   reconciling `R-KQHJK` is a small, localized fix (~15–20 lines plus tests). Redesigning the helper to synchronize and
   persist the child's PID before launch (Option C) would add startup latency and a new contract with helpers that
   outlive Farhelm updates for a race nobody has hit in practice.
2. This is an unintended regression from commit `8b4059722` (#6273), not a deliberate tradeoff, and a struggling host
   that fails to start a session can also hang on the follow-up check. In
   `crates/farhelm-supervisor/src/service/core/direct_agents.rs`, `start_direct_create` calls `end_agent_host_rooted`,
   which connects via `session_agent_host` (verifying the session tag and obtaining `connection.peer()`), then calls
   `pin_child(&mut connection)`. When `pin_child` fails, `connection` and its verified `HostProcess` are dropped, and
   the fallback `end_agent_host` calls `end_agent_host_adopted(..., adopted: None, signal_found: false)`, which refuses
   to signal on `NotReached::NoAnswer`. Retaining that verified `HostProcess` across the failed `pin_child` call and
   passing it to `end_agent_host_adopted` (which re-checks process identity and `--socket` arguments before signaling,
   matching `shut_down_agent_host` and failed terminal starts) restores the pre-plan cleanup with negligible complexity
   and no new signaling risk, and fits in the same small follow-up as Q1. Failed Restart deliberately keeps a hung
   helper connected to the session rather than signaling it here, and this change should not alter that behavior.
3. Keeping undelivered messages in input history (`plans/queue/keep-typed-messages.md`) does not cover warnings about
   other events (such as cancelled permission answers) and does not tell the user to look for a missed message if the
   conversation's warning vanishes. Silently losing that warning conflicts with the maintainer's 2026-12-24 ruling
   (`2026-12-24-chat-messages-survive-restarts.md`) and Principle 5. In
   `crates/farhelm-supervisor/src/direct_agent/runtime.rs` and `driver.rs`, this is not restricted to two consecutive
   Restarts: once `Rehydrate::Failed` clears `set_aside` (whether after a cleanly failed Restart stops the old agent or
   after a single ordinary failed reload), `Core::carried_run` stops extracting `current_run_warnings` into
   `CarriedRun::warnings`, so pressing Restart puts those warnings above the new separator where the next `session/load`
   drops them. Fixing this needs zero new persistent state or checkpoint fields because `Core` already persists
   `DriverPhase` (`NotStarted`, `Starting`, `Failed` vs `Ready`) and marks the run's warnings in `current_run_warnings`:
   having `Core::carried_run` extract `current_run_warnings` whenever
   `!matches!(self.driver.phase(), DriverPhase::Ready)` closes both single-failed-reload-then-Restart and double-Restart
   cleanly alongside Q6 in `plans/queue/keep-typed-messages.md`.
4. Nothing user-authored and no actionable warning is lost, reaching this requires three failures in a row (agent exits
   mid-reload, Restart fails with unconfirmed cleanup, then another Restart), and if the later Restart reloads via
   `session/load`, the agent's replay overwrites old exit lines above the separator anyway. In
   `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `read_host_run` snapshots `interrupted_load` before applying
   `AgentEvent::Exited` to protect warnings and avoid duplicating `drop_queued` warnings before
   `plans/queue/keep-typed-messages.md` replaces `held_at_exit`. Adding separate bookkeeping solely to carry the exit
   line across that triple-failure chain is not justified under Principle 8, though `keep-typed-messages` may drop
   `interrupted_load` cleanly as a side effect once Q3 and Q6 settle warning handling.
5. The common case—Podman containers started by the agent that had been running—already notifies after commit
   `d11837547` (#6274). For the new agent on a failed Restart, an ordinary Farhelm-interface agent has not even been
   initialized or sent a prompt yet; even with a custom startup command that launches a container immediately, hitting
   this still takes two simultaneous failures (a post-spawn launch failure and a `podman stop` failure), and the result
   is a recoverable stray container visible in `podman ps -a` with no lost work. In the code, `sweep_failed_start` in
   `crates/farhelm-supervisor/src/service/core.rs` discards `Reaped` and is shared with failed new-session creates
   (which may have no session left to notify); plumbing `Reaped` out through `unwind_failed_host_relaunch` and
   `direct_agents.rs`, attaching generation-scoped warnings across restored versus ambiguous outcomes, and adding
   end-to-end Podman tests for both direct and terminal agents is real maintenance surface for a near-unreachable case
   under Principle 8.
6. Dropping a warning right when something goes wrong conflicts with Principle 5 and the maintainer's 2026-12-24 ruling
   (`2026-12-24-chat-messages-survive-restarts.md`). In `crates/farhelm-supervisor/src/direct_agent/acp.rs` and
   `runtime.rs`, `acp::on_end` calls `abandon_load`, which emits `Rehydrate::Failed`—the exact same branch a failed
   `session/load` takes. Because `plans/queue/keep-typed-messages.md` already plans to preserve warnings emitted since
   replay began inside `Rehydrate::Failed`, explicitly adding the agent-exit-during-reload case and its tests (including
   returning to the session and restarting again, checking that warnings appear once and partial replay text is not
   duplicated) costs almost nothing and prevents accidentally narrowing the fix.
7. Raising the attach wait from 5 seconds to 60 seconds fixes slow-link loading without inventing a new helm progress
   protocol, and canceling an active transfer on click would risk throwing away a conversation that was nearly loaded.
   However, keeping **Reconnect now** visibly enabled with a "Try reconnecting right away" tooltip while the connection
   code deliberately ignores clicks for up to a minute conflicts with Principles 4 and 5 and the maintainer's 2026-12-24
   no-silent-failures ruling. In `crates/gui/farhelm-gui/src/terminal/chrome.rs` and `components/button.rs`,
   `reconnect_card` is shared by Farhelm-interface and terminal sessions, already knows whether an attempt is underway
   (`recovery.status.next_attempt_in.is_none()`), and Farhelm's button component already has the focus-preserving
   busy/unavailable mode (preserving Tab focus, card scrolling, hover help, and accessible name), so the fix is tiny and
   leaves reconnect mechanics untouched. The remaining items in commits `6966b52e9` (#6258), `081adca6c` (#6259),
   `8749584a1` (#6268), `8b4059722` (#6273), `d11837547` (#6274), and `81467c649` (#6277) need no follow-up: the
   timing-sensitive slow-snapshot test (`a_snapshot_that_takes_long_to_arrive_still_attaches` in
   `crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs`) passed on landing with a 500 ms watchdog looser than
   an existing 200 ms test in the same file, and the two small size-gate overruns are harmless bookkeeping.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option B from round 1 (with no avoidable limit that
  matters). Member B noted covering both the mid-identification disconnect and an already-gone helper where a launch
  could have left an agent running, and Member A cited the rule excusing coinciding rare faults (`R-XJFA6`) as the best
  argument for doing nothing.
- **Q2:** All three members agreed unanimously and confidently on Option B from round 1 (with no avoidable limit that
  matters). The strongest argument against changing it is that hitting both a launch failure and a post-connect hang is
  rare and the broken session stays visible for manual Delete, which all three outweighed because this is a cheap fix
  for a direct regression.
- **Q3:** In round 1, B and C chose Option B (confident), while A chose Option A (confident), thinking the loss needed
  two consecutive Restarts plus a full reload and would require new persistent state across failed Restarts. In round 2,
  A moved from A to B (confident) after C showed both that a single ordinary failed reload followed by Restart triggers
  the same loss and that `DriverPhase` already records whether a run reached `Ready`, so no extra persistent state is
  needed. The strongest argument against changing it was relying on `keep-typed-messages` to keep undelivered text in
  input history, which does not warn the user to look for it or cover non-message warnings like cancelled permission
  answers.
- **Q4:** In round 1, A and C chose Option A (confident), while B chose Option B (unsure), noting that the exit line can
  carry an exit code or signal useful when investigating crashes and might be cheap to keep alongside Q6. In round 2, B
  moved from B to A (confident), agreeing that restoring the line naturally if warning-preservation simplifications
  allow is welcome, but it does not merit its own requirement or separate recovery rule. The strongest argument against
  leaving it is losing a diagnostic exit code or signal in that rare triple-failure sequence.
- **Q5:** In round 1, A and C chose Option A (confident), while B chose Option B (confident), arguing that startup
  commands can launch containers immediately and Farhelm already receives Podman's cleanup report. In round 2, B moved
  from B to A (confident) after C noted that a Farhelm-interface agent has not even been initialized at launch failure
  and A showed that plumbing the discarded report and attaching generation-scoped warnings across both rollback paths is
  more than exposing an existing report. The strongest argument against leaving it is that a user with a Podman startup
  wrapper could hit a port conflict on retry without a warning naming the container.
- **Q6:** All three members agreed unanimously and confidently on Option B from round 1 (with no avoidable limit that
  matters), all noting that `plans/queue/keep-typed-messages.md` already changes the shared `Rehydrate::Failed` handler
  so making the exit case an explicit requirement and test costs almost nothing.
- **Q7:** In round 1, A and C chose Option A (confident), treating the ignored **Reconnect now** button during the
  60-second wait as an acceptable tradeoff against canceling an in-flight slow transfer, while B chose Option B
  (confident) to keep the 60-second wait and make **Reconnect now** visibly unavailable while an attempt is underway and
  enabled during scheduled retry waits across both session types. In round 2, both A and C moved from A to B
  (confident), agreeing that the longer wait justifies not canceling an active attempt but not an enabled button that
  silently ignores clicks, and confirming `reconnect_card` and `button.rs` already have the state and focus-preserving
  unavailable mode needed. The strongest argument against changing the button is that the behavior existed at 5 seconds
  and brief attempts must avoid flicker or losing keyboard focus; the strongest argument for going further is letting
  users abandon a stalled 60-second hang, which all three agreed is not worth risking discarded slow transfers.

## Members' answers

### Q1: A, first answer

#### As the user

I press Restart on my Mac and it fails. I expect one of two things: nothing was left behind, or Farhelm tells me
something may still run. If it says nothing, I press Restart again, and two agents could edit the same folder. I would
probably never meet this. If I did, silence would be the worst outcome.

#### Decision

A failed Restart should say it couldn't confirm that the new agent stopped, as a failed new session already does.

#### Why

A wrong "all clear" is worse than a rare extra warning. In the code, the odd one out is Restart of a Farhelm-interface
agent. Failed new sessions of both kinds, and failed Restarts of terminal agents, already treat an unidentified agent as
unconfirmed. They share one cleanup function that this Restart doesn't use, so the fix is small and removes an exception
from the rules.

C would track the agent's identity more robustly, but that is real new machinery for a problem nobody has reported.

#### What the user would still run into

- If the helper is gone before Farhelm first reaches it, there is still no warning, for new sessions too. C would remove
  this. It needs a crash at one moment plus an agent that hides its marker and survives losing its helper, so a typical
  user won't meet it.
- After the warning, the session shows no conversation until the next Restart brings it back. Avoidable by showing the
  old one meanwhile, but equally rare.

#### Doubts

The rule accepting coinciding rare faults could justify leaving this. On Linux the warning may appear although cleanup
worked.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I restart an agent on my Mac. Farhelm says the restart failed, so I fix what went wrong and try again. I would be
alarmed to discover that the first attempt had left another agent running in the same folder. Even if Farhelm can't stop
it, I want to know before I try again.

#### Decision

Warn when Farhelm cannot establish that the new agent stopped after a failed Restart. Apply the same standard to
starting a new session.

#### Why

A failed launch is exactly when I need an accurate account of what might still be running. The maintainer has
consistently favored fixing silent failures with meaningful consequences.

There are actually two cases. When the helper answers and then disappears during identification, Restart discards the
identification error that a new session preserves. When the helper is already gone at the first check, both paths can
treat that as having no agent to identify. Cover both where the launch could have left an agent running.

Changing how helpers start and record processes would provide stronger protection, but introduces a new agreement
between components that can outlive Farhelm updates. I would take the warning first.

#### What the user would still run into

An agent could still survive, and Delete might not find it either. Preventing that would require something like C. It
takes a failed launch, the helper disappearing at the wrong moment and an agent that ordinary cleanup cannot find. The
remaining risk is small with an explicit warning.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

On a Mac, I hit Restart on an agent in the Farhelm interface and the Restart fails. Behind the scenes, the new agent
started briefly, and Farhelm's helper process died before Farhelm could identify it. Farhelm restores the previous state
with no cleanup warning, so I assume nothing was left running—even though a stubborn agent could still be running in the
background and could clash with the session if I hit Restart again. On a failed new session in the exact same situation,
Farhelm warns me.

#### Decision

Fix failed Restart on a Mac so that when the helper process dies before Farhelm identifies the new agent, Farhelm treats
cleanup as unconfirmed and warns the user, matching failed new-session launches.

#### Why

Not failing silently is a core principle, and a user shouldn't see honest unconfirmed-cleanup warnings on a failed new
session while a failed Restart silently claims cleanup succeeded in the same fault. In
`crates/farhelm-supervisor/src/service/core/direct_agents.rs`, `end_agent_host_rooted` already returns `child: Err(why)`
when the helper dies before `pin_child` finishes; failed create passes that error into `sweep_failed_start` (honoring
`R-TMNM3`), whereas failed Restart currently discards it with `child.ok().flatten()`. Passing it through is a small,
localized fix (~15–20 lines plus a test and reconciling `R-KQHJK`).

Option C—having the helper synchronize to persist the child's identity before letting it run—would add startup latency
and crash/deadlock complexity to every launch to narrow a tiny race on macOS, which isn't worth its cost.

#### What the user would still run into

If the helper dies in that window and a marker-hiding agent ignores hangup, Farhelm warns the user instead of hiding it,
but still cannot stop that agent automatically. Recording the child's identity before launch (Option C) would shrink
that window, so it is avoidable, but hitting this exact combination of failures is rare enough that a typical user won't
be bothered.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I start a session and it fails with an error saying something may still be running. The session stays in my list. I
might not delete it straight away, and meanwhile an agent I thought had failed could still be working in my folder. I
would want Farhelm to have tried to stop it.

#### Decision

Farhelm should again stop the hung helper itself. It should still keep the session and say that it couldn't confirm the
agent ended.

#### Why

This is rare, and the error is honest, so leaving it would be defensible. But the plan made this case worse, and the
repair is small. Farhelm has already checked that the helper belongs to this session, and it knows which process it was
talking to. It then throws that away before the second attempt.

Failed starts of terminal agents already signal the helper in exactly this situation, so the pattern exists. It belongs
in the same small change as Q1, with its own test.

A failed Restart deliberately leaves such a helper running and keeps the session connected to it. This change shouldn't
alter that.

#### What the user would still run into

- Stopping the helper usually ends the agent, but an agent that ignores losing its helper can run on. The session stays
  with its error, and Delete tries again. If the agent also hides its marker, Delete can't find it. Recording the
  agent's identity earlier (Q1's option C) would remove this. It takes several unusual things at once, so a typical user
  won't meet it.

#### Doubts

The change affects which process Farhelm may signal, so it needs a careful review. The existing check of the process's
identity before each signal should stay.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I try to start an agent. It fails, but Farhelm leaves a session in my list saying it couldn't finish cleaning up. I
appreciate the warning. I would still expect Farhelm to have tried everything reasonable to stop the agent before asking
me to delete the session.

#### Decision

Keep the ability to stop the helper Farhelm already identified, even if it subsequently stops answering. Keep the
warning and the session whenever Farhelm still cannot confirm cleanup.

#### Why

The failed start and the unresponsive helper needn't be independent accidents. A machine struggling to start a session
can also struggle to answer the next request.

Farhelm already has a way to signal a helper it previously identified, checking its process identity and socket again
before doing so. The initial connection also checked that this helper belonged to the session. Preserve that information
across the failed check.

The important distinction is between that helper and whatever happens to answer at the same address later. Retain the
existing refusal to signal an unverified replacement.

#### What the user would still run into

Stopping the helper doesn't establish that its agent stopped. An agent that survives the helper and cannot be identified
may still require manual cleanup. Removing that gap would take the stronger launch arrangements discussed in Q1.

Farhelm must also leave a process alone when it cannot safely establish that it is the intended target.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I start a new agent session in the Farhelm interface and the launch fails. Farhelm's helper process answered Farhelm
once and then froze. Instead of stopping that frozen helper as Farhelm used to, Farhelm leaves both the helper and its
agent running in the background and leaves a broken session sitting in my list for me to manually Delete.

#### Decision

Fix failed new-session cleanup so that once Farhelm has verified a helper process belongs to the failed launch, it
remembers that process and still signals it to stop if a follow-up check hangs.

#### Why

This is an unintended regression from commit `8b4059722` (#6273), not a deliberate tradeoff. Even though it takes two
faults together (a failed launch and a helper hanging after answering once), leaving a live agent running when Farhelm
already proved ownership violates reliability and makes the user clean up manually.

The fix is tiny and safe: `end_agent_host_rooted` connects via `session_agent_host`, which verifies the session tag and
already obtains `connection.peer()`. Retaining that verified `HostProcess` instead of dropping it on `pin_child`
failure—and passing it to `end_agent_host_adopted` (which re-checks process identity and `--socket` arguments before
signaling, matching `shut_down_agent_host`)—restores the pre-plan cleanup with no new signaling risk and negligible
complexity.

#### What the user would still run into

If the helper hangs before answering Farhelm even once, Farhelm still cannot verify that the process belongs to this
session and leaves the session for manual Delete rather than risking signaling the wrong process (necessary for safety).
If the helper hangs before reporting the agent's identity, cleanup of an unmarked agent still remains unconfirmed
(necessary because the helper never answered).

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

I restart while the conversation is still reloading, the new agent fails to start, and I restart again. My conversation
is there. I might not notice a missing warning, unless it was the one saying a message of mine never arrived. Then I
would want to know, and to have the message back.

#### Decision

Plan nothing separate. The pending work on undelivered messages already fixes the part that matters.

#### Why

That pending plan (`keep-typed-messages`) keeps warnings given during a reload when the reload is cut short. The old
agent's end after a failed Restart goes through that same step, so those warnings would survive. The plan also keeps
each undelivered message on the host, available with Up, through failed and repeated Restarts.

What remains is where older warnings stand. They sit above the Restart line, so another full reload can drop them.
Fixing that means remembering, across a failed Restart, which warnings belong to an interrupted reload. That is extra
state for little gain.

I would add this double-Restart sequence to that plan's tests.

#### What the user would still run into

- An older warning can disappear if the second Restart also reloads the whole conversation. Nothing fundamental requires
  it. It takes a Restart during a brief reload, a failed start, another reload and an earlier warning, and the message
  itself stays available. Removing it would take the extra state above.

#### Doubts

Until the pending plan lands, a "not delivered" warning can still be lost this way. I couldn't confirm how often
Antigravity uses the full reload rather than a plain resume.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

A reload fails and I press Restart, which is what anyone would do. My conversation comes back, but the warning that a
message or an answer never reached the agent is gone. I wait for work the agent doesn't know about.

#### Decision

Keep warnings from a reload that never finished through every further Restart, until one succeeds and shows them. Do
this as part of the pending `keep-typed-messages` work, together with Q6.

#### Why

Q6 alone isn't enough. It puts the warnings back into the restored conversation. The next Restart then places them above
its line, and a successful reload replaces everything above that line. The warning survives the failure, then disappears
when I recover from it.

The cost is lower than I said. Farhelm already saves that a run failed before it opened its conversation. The step that
separates warnings from the conversation also exists, but it only runs while a reload is under way. Using it for a run
whose reload never finished needs a condition and tests, not a new record kept across Restarts.

#### What the user would still run into

- Farhelm can't always know whether the agent received something, so a warning may only say "may not have". That is
  fundamental.

#### Doubts

I couldn't confirm how often Antigravity uses the full reload rather than a plain resume. The tests should check that
each warning appears only once.

#### What changed

C pointed out that one failed reload followed by an ordinary Restart is enough, and the code confirms it. I had treated
this as a rare double failure and overestimated the extra state. The pending plan does bring back undelivered messages,
but it doesn't cover warnings about other input, such as a permission answer.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

My conversation is taking a long time to come back. I restart the agent, the restart fails, and I try again after fixing
the problem. I see the conversation, but the warning that an instruction never arrived has disappeared. I might wait for
work the agent doesn't know about.

Trying again after a failed restart seems entirely ordinary.

#### Decision

Keep the interrupted reload's warnings through failed Restart attempts. Show them once each with the successful restart,
where reloading the conversation will preserve them.

#### Why

Keeping the text of an instruction without its delivery warning can leave me with the wrong understanding of the
conversation. Whether Farhelm successfully cleaned up a failed attempt has no bearing on whether the agent received my
instruction.

The two failure paths currently recover the earlier conversation differently. One preserves the distinction between the
conversation and the interrupted reload's warnings. The other can restore the conversation with that distinction lost.

Make preserving those warnings part of restoring the previous run. Coordinate this with the pending work on undelivered
messages and Q6, so they agree about which warnings belong together.

#### What the user would still run into

Farhelm may genuinely be unable to tell whether an agent received a message. In that case the warning should continue to
describe the uncertainty. Another Restart cannot resolve it.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I restart an agent whose conversation won't finish loading. The restart fails, so I try again. When the conversation
comes back, I need to know which instructions the agent missed. Having them available under Up helps only if I know to
look.

#### Decision

Keep warnings from an interrupted or failed reload below the Restart separator until the conversation successfully
opens. Include this in the pending message-preservation work.

#### Why

There's a difference between recovering a message and knowing it needs attention. The pending plan addresses the first,
but the second still depends on where the warning appears.

C identified a simpler way to encounter this problem. An ordinary failed reload restores the earlier conversation and
clears `set_aside`. The next Restart then treats its warnings as historical, so another full reload can erase them.

Preserve the distinction between a run that successfully opened its conversation and one that never finished opening it.
That requires some additional state, but it avoids carrying arbitrary old warnings forward indefinitely.

#### What the user would still run into

Farhelm may remain unable to establish whether an agent received a particular instruction. The warning should preserve
that uncertainty.

#### Doubts

None.

#### What changed

C's observation strengthens my recommendation. The problem doesn't require two consecutive Restarts. A correctly points
out that the pending plan preserves the messages themselves, but users still need a reason to retrieve them.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

My agent is reloading its conversation after a Restart, and I press Restart again—say, because the reload looks stuck.
That Restart fails cleanly, so I press Restart once more. My conversation survives, but any warnings from the
interrupted reload disappear, and earlier warnings (such as a notice that a message wasn't delivered) end up above the
Restart line where the next reload quietly wipes them out. The same thing happens even after a single failed reload
followed by pressing Restart to retry.

#### Decision

Plan a small follow-up (or fold it into the pending message-tracking plan) so warnings carried into or emitted during an
interrupted or failed reload stay below the Restart separator until a Restart actually succeeds and opens the
conversation.

#### Why

Losing an "undelivered message" warning silently violates both the maintainer's 2026-12-24 ruling and Principle 5. More
importantly, checking `crates/farhelm-supervisor/src/direct_agent/runtime.rs` shows this isn't just a double-Restart
edge case: once `Rehydrate::Failed` clears `set_aside` (whether after a cleanly failed Restart stops the old agent, or
after a single ordinary failed reload), `Core::carried_run` stops extracting `current_run_warnings` into
`CarriedRun::warnings`. Pressing Restart to recover then puts those warnings above the new separator, where the next
`session/load` drops them.

The complexity is low, not high: preserving reload warnings in `Rehydrate::Failed` is already planned in
`plans/queue/keep-typed-messages.md`, and having `Core::carried_run` also carry out `current_run_warnings` whenever a
run's reload never completed adds only a small condition and tests.

#### What the user would still run into

If a very long conversation hits Farhelm's transcript size limit, older items can still be trimmed, and an abrupt host
crash before a checkpoint is saved can still lose unsaved notices. Both are fundamental bounds.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, final answer

#### As the user

My agent is reloading its conversation after a Restart, and I press Restart again because the reload seems stuck. That
Restart fails cleanly, so I press Restart once more. My conversation is still there, but any warnings from the
interrupted reload disappear, and earlier warnings (such as a notice that a message wasn't delivered) end up above the
Restart line where the next reload silently wipes them out. The same thing happens after a single failed reload followed
by pressing Restart to try again.

#### Decision

Plan a small follow-up—or fold it into the pending message-tracking plan—so warnings carried into or emitted during an
interrupted or failed reload stay below the Restart separator until a Restart actually succeeds and opens the
conversation.

#### Why

Even once `keep-typed-messages` preserves undelivered messages under Up, silently losing the warning in the conversation
can leave the user unaware that a message wasn't delivered or that a permission request was cancelled.

Checking `crates/farhelm-supervisor/src/direct_agent/runtime.rs` and `driver.rs` shows Member A's concern about extra
state doesn't hold: `Core` already persists `DriverPhase` (`NotStarted`, `Starting`, `Failed`, vs `Ready`), and
`current_run_warnings` already marks this run's warnings. Having `Core::carried_run` extract `current_run_warnings`
whenever `!matches!(self.driver.phase(), DriverPhase::Ready)` adds zero new state or checkpoint fields, and fixes both
the double-Restart path and the more ordinary single-failed-reload-then-Restart path together with Q6's
`Rehydrate::Failed` fix.

#### What the user would still run into

Very long conversations hitting Farhelm's transcript size limit can still trim old rows, and an abrupt host crash before
a checkpoint is saved can still lose unsaved notices. Both are fundamental bounds.

#### Doubts

None.

#### What changed

Held Option B. Member A's strongest objection—that keeping older warnings below the separator requires extra state
across failed Restarts—is avoided because `DriverPhase` already records whether the run ever reached `Ready`, and
leaving warnings to vanish silently even when undelivered text stays under Up still misleads the user.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

My agent died while its conversation was reloading. I pressed Restart, which failed with an error, and I pressed it
again. Now I have a working agent, my conversation, and a line showing where the new run began. I wouldn't miss a line
saying that the old agent had ended. I pressed Restart because I already knew something was wrong.

#### Decision

Leave it as it is.

#### Why

Nothing I wrote is lost, and no warning I need to act on is missing. The Restart line already tells me the earlier run
is over. An ordinary Restart of a running agent doesn't add such a line either, so the conversation doesn't look odd.

The line was dropped so that the interrupted run's warnings could be kept, which is the better trade. Adding it back
means treating the exit separately from the other warnings, for something hardly anyone would notice.

#### What the user would still run into

- The conversation doesn't say that the old agent ended by itself before the Restart. Nothing fundamental requires this.
  A small change could carry the line along. A typical user won't run into it, because it needs an agent that dies
  during a reload and then a failed Restart with unconfirmed cleanup. Someone who did would lose only a detail of the
  history.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

My agent died during a reload, a Restart failed, and the next one worked. I have my conversation and my warnings. I
might be curious how the old agent died, but by then I'm working again. I wouldn't go looking for that line.

#### Decision

Leave it as it is, with no follow-up of its own. If the work on Q3 and Q6 makes the line come back by itself, that's
welcome.

#### Why

The line is a detail of history, and nothing I need to act on is missing. It takes an agent dying during a reload, then
a failed Restart whose cleanup couldn't be confirmed.

The line goes missing because Farhelm reads the old run as it stood just before the exit, to protect the warnings. Once
the exit itself keeps the warnings, that workaround may become unnecessary. Whoever does that work should be free to
remove it, but shouldn't be required to restore the line.

#### What the user would still run into

- In this sequence, the conversation doesn't say that the old agent ended, or with which exit code or signal. Nothing
  fundamental requires that. Removing the workaround would probably fix it. A typical user won't meet it or be bothered.

#### Doubts

None.

#### What changed

My decision didn't change. B is right that the line can show an exit code or signal, which I hadn't mentioned. That
helps when an agent keeps crashing, but then the ordinary cases show it too. B also accepts leaving it if it needs
separate bookkeeping, so we differ mainly on whether to make it a requirement.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

An agent dies while bringing back my conversation. Restart fails too. When I eventually get back in, I look at the end
of the previous run to work out what happened.

I'd find the old agent's exit code or signal useful, especially if this keeps happening. Missing it wouldn't prevent me
continuing the conversation.

#### Decision

Keep the old agent's recorded exit line with its conversation when recovering from the failed Restart. Include this in
the warning-preservation work.

#### Why

The line contains more information than the question suggests. Farhelm can show the exit code or the signal that ended
the agent. That can help distinguish an ordinary exit from a crash or a forced stop.

The omission comes from taking the conversation immediately before processing the exit to avoid losing warnings. Once Q6
preserves those warnings through the exit, there's much less reason for that special treatment. Alternatively, the
recorded exit can accompany the earlier conversation directly.

I wouldn't build a separate history of process exits for this. Keeping information Farhelm already has while fixing the
adjacent problem seems worthwhile.

#### What the user would still run into

When the agent supplies a fresh copy of the whole conversation, that copy normally replaces old Farhelm-specific
details, including exit lines. Keeping those indefinitely would require maintaining a separate history or merging them
into the agent's account. Few users would need that after successfully recovering the conversation.

#### Doubts

I could reasonably accept A if keeping this line turns out to require separate persistent bookkeeping after the warning
fix.

Option: B Confidence: unsure Limits: small

### Q4: B, final answer

#### As the user

My agent dies while reloading its conversation. Restart fails too. Eventually I get the conversation back and can
continue working.

If I were investigating repeated crashes, I might look for the earlier agent's exit code. Otherwise, I probably wouldn't
notice that the line was missing.

#### Decision

Leave the missing exit line alone. Restore it if that comes naturally from simplifying the warning-preservation work.

#### Why

The exit code or signal can be useful diagnostic information. But this omission requires an exit during a reload, a
failed Restart whose cleanup cannot be confirmed, and another Restart that recovers the earlier conversation.

The conversation and actionable warnings survive. The separator already tells me where the new run began.

The current code takes a copy of the conversation before processing the exit to preserve warnings. Q3, Q6 and the
pending message work may remove the need for that special treatment. If they do, retaining the recorded exit is
sensible. I wouldn't add another recovery rule solely to preserve it.

#### What the user would still run into

Someone investigating this particular sequence could miss the old agent's exit code or signal. Carrying the exit record
separately would prevent that. The combination of failures and the limited diagnostic value make this a small omission.

#### Doubts

None.

#### What changed

A and C persuaded me that I was giving too much weight to information someone might want while debugging. Preserving it
through simpler recovery is worthwhile, but it doesn't merit its own requirement.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

My conversation is reloading after a Restart. During the reload, the old agent exits. I press Restart, that Restart
fails without being able to confirm cleanup, and then I press Restart a second time. When the session comes back, my
entire conversation and all of its warnings are still there; the only thing missing is the single line noting that the
earlier agent had exited before the failed Restart. I wouldn't miss it—I already know that old agent is gone because I
restarted past it twice, and a normal Restart doesn't show an exit line there either.

#### Decision

Leave this as it is and accept the missing old-agent-exited line in this rare double-failure sequence.

#### Why

Nothing the user wrote and no warning is lost, and reaching this requires an agent exiting mid-reload followed by an
unconfirmed failed Restart followed by another Restart. Per Principle 8, spending a dedicated follow-up on a trivial
missing status line in a triple-fault chain isn't justified.

In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `read_host_run` takes `interrupted_load` before applying
`AgentEvent::Exited` to protect warnings and avoid duplicating `drop_queued` warnings before `keep-typed-messages.md`
replaces `held_at_exit`. If fixing Q3, Q6, and `keep-typed-messages.md` later lets `read_host_run` drop that workaround
cleanly as a simplification, that's a nice bonus, but it doesn't warrant a follow-up of its own.

#### What the user would still run into

In that specific triple-failure sequence, the transcript omits the line stating the earlier agent exited. Fixing it is
avoidable (removing the pre-exit snapshot once Q3, Q6, and `keep-typed-messages.md` settle warning handling), but a
typical user would almost never encounter it and wouldn't be bothered if they did.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

My conversation is reloading after a Restart. During the reload, the old agent exits. I press Restart, that Restart
fails without confirming cleanup, and I press Restart a second time. When the session comes back, my entire conversation
and all of its warnings are still there; only the single line saying the earlier agent exited is missing. I already saw
the agent end before I pressed Restart, and a normal Restart doesn't show an exit line there either.

#### Decision

Leave this as it is and accept the missing old-agent-ended line in this rare double-failure sequence.

#### Why

Nothing the user wrote and no warning is lost. Reaching this requires three failures in a row (agent exits mid-reload,
Restart fails with unconfirmed cleanup, then another Restart), and if the next Restart reloads the conversation via
`session/load`, the agent's replay replaces the exit line above the separator anyway.

In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `read_host_run` takes `interrupted_load` before applying
`AgentEvent::Exited`. Removing that snapshot before `keep-typed-messages` replaces `held_at_exit` and `drop_queued`
would risk duplicating queued-prompt warnings. If `keep-typed-messages` naturally deletes `interrupted_load` while
rewriting `read_host_run` alongside Q3 and Q6, that's a welcome cleanup, not a separate follow-up worth planning.

#### What the user would still run into

In that triple-failure sequence, the transcript omits the earlier agent's exit line (including exit code or signal).
Removing the pre-exit snapshot once `keep-typed-messages`, Q3, and Q6 land would avoid it, but a typical user will
almost never encounter it and wouldn't be bothered.

#### Doubts

None.

#### What changed

Held Option A. Member B's best point—that the exit code or signal can help diagnose a crash and becomes easier to keep
once Q6 preserves reload warnings—didn't justify a dedicated follow-up: the user already saw the agent exit before
restarting, a successful reload replaces the line anyway, and removing `interrupted_load` prematurely interacts with
`held_at_exit`.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

My agent uses Podman on a Linux host. I press Restart, the new agent fails to start, and a container it had just
launched keeps running. I might find it later in Podman's list, or when a port is taken. I would be mildly annoyed. I
struggle to picture it happening, because the agent has only moments to start a container and Podman must then fail to
stop it.

#### Decision

Leave it as it is.

#### Why

It takes a failed start, a container launched in that short time, and a Podman failure, all together. The result is a
stray container that I can see and remove with ordinary Podman commands. Nothing I made is lost.

The fix isn't just one more call. The cleanup shared by failed starts drops Podman's report, and the warning must be
attached to the right run while the failed Restart is being undone. That is modest work, but not the "extremely simple"
kind that would justify fixing something this rare and mild.

The common case, a container from the agent that had been running for hours, now warns.

#### What the user would still run into

- A container from a failed Restart's new agent can keep running with no warning. Nothing fundamental requires that.
  Removing it means passing Podman's report through the failed-start cleanup for both kinds of agent. A typical user
  won't run into it.

#### Doubts

An agent set up to run its tools in Podman could start a container right at launch, which makes one of the three
conditions ordinary. The other two are still failures. If this code is changed for another reason, adding the warning
then would be sensible.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

A Restart fails, and later a port is taken by a container I didn't know was still running. I'd have liked a warning, but
I'd find the container in Podman's list and remove it. I still find it hard to picture all of this happening together.

#### Decision

Leave it as it is.

#### Why

Three things must coincide: the start fails after the agent is already running, the agent has started a container in
those moments, and Podman can't stop it. The harm is a stray container that ordinary Podman commands can find and
remove. I lose no work.

The report does exist, as B says, but getting it to the user isn't trivial. The cleanup shared by failed starts throws
it away. It also serves failed new sessions, which may have no session left to carry a notification. For a Restart, the
warning must be attached to the right run while the previous one is being restored, and it needs tests for both kinds of
agent.

#### What the user would still run into

- A container from a failed Restart's new agent can keep running without a warning. Nothing fundamental requires this.
  Removing it means passing Podman's report through both failed-Restart paths. A typical user won't run into it.

#### Doubts

An agent that starts its tools in Podman at launch makes one of the three conditions ordinary. If failed-start cleanup
is reworked for another reason, the warning should be added then.

#### What changed

Nothing. B's best argument is that startup commands can start containers at once. I accept that, but the other two
conditions are still separate failures, and the result is mild and easy to repair.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

My agent starts a development container automatically. Restart fails, and on my next attempt I get a complaint that a
port or container name is already in use. I want Farhelm to tell me when it knows a container might still be running,
whichever attempt started it.

#### Decision

Warn about containers Podman couldn't confirm stopped during cleanup of a failed Restart, for both terminal and
Farhelm-interface agents. Identify the affected containers and explain how to check them.

#### Why

A failed Restart doesn't tell me I might need to clean up a container. I could spend considerable time investigating the
wrong problem.

The circumstances are narrow, but startup commands can launch containers immediately. Farhelm already attempts this
cleanup and receives a report about what Podman couldn't stop. The missing part is getting that report to the user.

Preserve the report even when ordinary process cleanup succeeds or produces a separate error. Make sure the warning
belongs to the failed launch and remains available if the previous run is restored. A failure to confirm a container
stopped should retain its existing advisory meaning.

#### What the user would still run into

Podman may be unavailable or unable to confirm the container's state. Farhelm cannot promise it stopped, and the user
may have to check manually.

The warning covers containers Farhelm can associate with the launch. Existing limits on identifying containers outside
the managed Linux process groups remain. Extending that coverage would require broader container tracking, which seems
disproportionate to this particular failure.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

My agent starts a Podman container automatically. Restart fails, and trying again reports that a port is already
occupied. I'd appreciate a warning identifying the container that might still be running.

I can picture this with a custom startup command. I have difficulty picturing it with an ordinary agent that hasn't
received any work yet.

#### Decision

Leave failed-Restart cleanup as it is for now. Keep the existing warning for containers belonging to the previous run.

#### Why

An automatic startup command makes launching a container immediately plausible. It still requires the launch to fail
after the command started running, followed by Podman failing to confirm the container stopped. Farhelm also attempts
ordinary process cleanup.

The implementation cost matters more than I initially allowed. The terminal agent's failed-start cleanup discards the
container report and also serves new sessions. Both kinds of Restart would need to preserve the report and deliver the
warning against the appropriate launch while undoing it.

Given the narrow opportunity for this to happen, I wouldn't commission that work separately.

#### What the user would still run into

A container could remain running without a warning, consuming resources or occupying a port. Passing the cleanup report
through both failed-Restart paths would prevent the silence. The combination of startup behavior and failures makes this
unlikely to affect a typical user.

#### Doubts

If launching agents through Podman wrappers is common among Farhelm users, I'd give the warning higher priority.

#### What changed

C's observation that the Farhelm-interface agent hasn't even been initialized yet narrowed the realistic situation
considerably. A also made a convincing case that delivering the warning correctly involves more than exposing an
existing report.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I restart an agent on Linux and the Restart fails while trying to launch the new agent. I can barely picture a realistic
way for a brand-new agent that hasn't even finished starting to have already launched a Podman container during those
moments—for a Farhelm-interface agent, Farhelm hasn't even initialized the agent or sent it a single message yet—and
then for Podman to also fail to stop that container during rollback. Even if a custom startup wrapper managed to trigger
all three at once, Farhelm still tells me the Restart failed and runs process cleanup; I would only miss the advisory
notification naming the container ID.

#### Decision

Leave failed-Restart cleanup as it is without adding Podman failure notifications for containers started by the new
agent before launch finished.

#### Why

This requires three unlikely events coinciding: a host launch failing after spawning its child, that uninitialized child
(or a custom wrapper) already having started a Podman container before startup completed, and `podman stop` then failing
during rollback. That fits Principle 8 ("don't invest in rare problems with small consequences unless the fix is
extremely simple").

Wiring this for both direct and terminal agents isn't a one-liner: `sweep_failed_start` in `core.rs` discards `Reaped`
and is shared with failed creates (which may have no session to notify), so threading `Reaped` out through
`unwind_failed_host_relaunch` and `direct_agents.rs` plus adding Podman end-to-end tests for both paths adds real
maintenance surface for a near-unreachable scenario.

#### What the user would still run into

If a custom launch wrapper or fast-starting terminal agent launches a Podman container during a Restart that fails
mid-launch, and Podman fails to stop it, Farhelm won't show the Podman container-ID warning. Wiring the cleanup report
out of both failed-Restart rollback paths would avoid this, but practically no typical user will hit it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I restart an agent on Linux and the Restart fails while trying to launch the new agent. Even if I configured a startup
command that launches a Podman container immediately, hitting this gap requires the Restart's launch to fail right after
starting that process and Podman to also fail to stop the container during rollback. Farhelm still tells me the Restart
failed and runs process cleanup; I would only miss the advisory notification naming that container ID.

#### Decision

Leave failed-Restart cleanup as it is without adding Podman failure notifications for containers started by the new
agent before launch finished.

#### Why

The common case—a Podman container started by the agent that had been running—already notifies. Even with a custom
startup command that launches a container immediately (an ordinary Farhelm-interface agent hasn't even been initialized
yet at this point), hitting this still takes two simultaneous failures: a post-spawn host launch failure and a
`podman stop` failure. The consequence is a recoverable stray container visible in `podman ps -a`, with no lost work.

The fix isn't trivial: `sweep_failed_start` in `core.rs` discards `Reaped` and is shared with failed creates, so wiring
Podman notices out through `unwind_failed_host_relaunch` and `direct_agents.rs`, attaching them to the right generation
across restored versus ambiguous outcomes, and adding end-to-end Podman tests for both agent types isn't justified under
Principle 8.

#### What the user would still run into

If a startup command or fast-starting terminal agent launches a Podman container during a Restart that fails mid-launch,
and Podman fails to stop it, Farhelm won't show the Podman warning naming that container. Wiring the cleanup report out
of both failed-Restart rollback paths would avoid this, but practically no typical user will hit it.

#### Doubts

None.

#### What changed

Held Option A. Member B's best argument—that startup commands can launch containers right away and the sweep already
produces a `Reaped` report—still requires two simultaneous failures with a mild, recoverable consequence, while
threading that report and generation-scoped notifications through both rollback paths isn't simple enough to outweigh
Principle 8.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I send a message as the connection drops, while the agent's old conversation is reloading. Farhelm warns that the
message may not have arrived. Then the reload fails, or the agent dies, and the warning vanishes. I assume the agent got
my message and wait for work that will never happen. Whether the reload failed or the agent died makes no difference to
me.

#### Decision

Keep the warnings in both cases, by making the agent's exit an explicit part of the pending plan.

#### Why

The maintainer already decided that dropped input must be reported and that failed reloads must keep these warnings.
Treating an agent's exit differently would be a distinction no user could guess.

It should cost almost nothing. In the code, a failed reload and an agent's exit during a reload take the same step,
which restores the old conversation and drops the newer warnings. The pending plan, `keep-typed-messages`, changes that
step to keep all of those warnings, not only the ones about lost input. The exit case should therefore be fixed with it,
contrary to what the brief suggests.

What is missing is a sentence in the plan and a test for the exit, so that nobody narrows the fix by accident. No
separate follow-up is needed.

#### What the user would still run into

None, once the pending plan lands.

#### Doubts

I read the code and the plan but ran nothing. The plan waits for another one that is still in progress, so the gap stays
open until then.

Option: B Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

I reconnect to a conversation and briefly see a warning about a message that may have gone missing. The agent then dies
while loading the conversation. When I return, the conversation is back and the warning is gone.

I need that warning most when something has gone wrong. I might never have seen it if I was looking at another session.

#### Decision

Preserve warnings issued during a reload whenever Farhelm restores the previous conversation, including when the agent
exits. Make both outcomes explicit checks in the pending message-preservation work.

#### Why

The pending plan already goes further than the brief suggests. It calls for taking warnings from the discarded replay
and adding them to the restored conversation. The agent's exit during a reload already invokes that same failed-reload
handling.

That makes this a particularly inexpensive opportunity to settle the general behavior. Check both an ordinary failed
reload and an exit, including returning to the session and restarting it again. Check that warnings appear once and that
partially replayed conversation text doesn't get appended a second time.

Q3 still needs attention because restoring a warning and keeping it through the next Restart are separate
responsibilities.

#### What the user would still run into

A restored warning cannot establish whether an agent actually read an instruction when no confirmation exists. Farhelm
should preserve that uncertainty and let the user decide whether to repeat the instruction.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

My Farhelm-interface agent is reloading its conversation after a Restart. While it reloads, Farhelm shows a warning—for
example, that a message I just sent may not have arrived after a brief drop, or that a permission request during replay
was cancelled. Then the reload fails, or the agent exits mid-reload. Farhelm brings back my earlier conversation, and
the warning I was just shown vanishes without a trace, leaving me unaware that my message may not have arrived or why an
action was cancelled.

#### Decision

Expand the pending message-tracking plan so warnings issued during a conversation reload are preserved both when the
reload fails and when the agent exits during the reload.

#### Why

Dropping a warning right when something goes wrong violates Principle 5 and the maintainer's 2026-12-24 decision to stop
silent drops. Checking `crates/farhelm-supervisor/src/direct_agent/acp.rs` and `runtime.rs` reveals why covering both
cases together is essentially free: `acp::on_end` calls `abandon_load`, which emits `Rehydrate::Failed`—the exact same
branch a failed `session/load` takes.

`plans/queue/keep-typed-messages.md` already plans to preserve warnings emitted since replay began inside that
`Rehydrate::Failed` handler. Adding the agent-exit-during-reload case to its requirements and tests costs almost
nothing, puts the warnings cleanly before the agent's exit line, and avoids leaving half of the same bug untested.

#### What the user would still run into

None for the failed reload or exit during reload itself (keeping those warnings across a subsequent Restart's reload is
handled by Q3).

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q7: A, first answer

#### As the user

I restart agents, open long conversations over a slow connection, and switch between sessions. All of that should now
work better. The one new thing I might notice is a reconnect card that sits there for up to a minute when a host accepts
the connection and then goes quiet. Pressing **Reconnect now** during that attempt does nothing.

#### Decision

Nothing else needs to happen beyond Q1, Q2 and the addition to the pending plan in Q6.

#### Why

I looked for problems beyond the listed ones, and the dead button was the strongest candidate. It was dead during an
attempt before this plan too, but only for about five seconds.

Making it start over has its own cost. On a slow connection, an impatient press would throw away a conversation that was
nearly loaded. On a stalled connection, a new attempt would probably stall as well. The longer wait is what lets long
conversations open at all.

The report also names a new test that could fail on a very busy machine. It passed when this landed, and a failure would
affect only maintainers. It can be dealt with if it happens.

#### What the user would still run into

- Up to a minute on the reconnect card when a host accepts and then sends nothing. Avoidable by having Farhelm report
  loading progress, which needs a new message between its parts. Few users would meet it.
- A full-length conversation still won't open below about 17 KB/s. The same progress reports would remove this. It is
  far below the slowest connection Farhelm aims to serve.

#### Doubts

Nothing here was tried on a real Mac or a real slow connection. If people do get stuck on that card, the button is the
first thing to revisit.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I'm on a slow connection and my session is coming back. The card offers **Reconnect now**, and its help says "Try
reconnecting right away". I press it and nothing happens. I press again. I can't tell whether Farhelm is working, stuck
or ignoring me.

#### Decision

Show **Reconnect now** as unavailable, with the reason, while Farhelm is already trying to reconnect. Offer it when
there is a wait to skip. Do this for both Farhelm-interface and terminal sessions. Nothing else is needed.

#### Why

An enabled button that silently does nothing breaks a basic promise. It mattered little when an attempt gave up after
five seconds. Now one can last up to a minute, and slow connections are exactly what this plan set out to serve.

The fix is small. Both kinds of session draw the same card, which already knows whether an attempt is under way or a
wait is running. Buttons can already be shown as unavailable. Nothing about connecting changes, so a press can't throw
away a conversation that is nearly loaded.

#### What the user would still run into

- A silent connection can still take up to a minute to retry. Avoidable by reporting loading progress, which needs a new
  message between Farhelm's parts. Few users would meet it.
- A full-length conversation still won't open below about 17 KB/s, far below the speed Farhelm aims for. The same
  progress reports would fix that.

#### Doubts

Many attempts end quickly, so the button mustn't flicker, and it must not lose keyboard focus when it becomes
unavailable.

#### What changed

I had only considered letting the button restart the attempt, which could waste a slow transfer. B's version avoids
that. A and C's point that the longer wait was deliberate still holds, but it justifies the wait, not a button that
misleads.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I'm waiting for a long conversation to reopen over a slow connection. The reconnect card offers **Reconnect now**. I
press it, nothing changes, and I wonder whether the button worked. I could spend nearly a minute trying it again.

I'd like to know when Farhelm is already trying and when I can make it try sooner.

#### Decision

Keep the longer wait for conversations. Make **Reconnect now** available when it can advance a retry, and visibly
unavailable while an attempt is already underway. Use the same behavior for terminal sessions.

#### Why

The longer wait fixes a real problem. Interrupting an active transfer on every click could easily recreate it.

The reconnect card already distinguishes an attempt underway from a scheduled retry. It nevertheless offers an enabled
button with help promising an immediate attempt in both states. The connection code ignores that request during an
active attempt. The longer timeout makes this discrepancy much more noticeable.

I found no other product change warranted beyond Q1–Q6. In particular, the pending message work already moves submitted
text out of the background conversation view. The reported timing sensitivity of one new test is worth watching, but
there's no observed failure to investigate yet.

#### What the user would still run into

A responsive connection that delivers no conversation can still take a minute to retry. Earlier detection would require
progress information or a separate way to abandon an attempt. An unusually slow transfer can still exceed the limit. The
generous allowance at Farhelm's intended connection speeds makes both acceptable for now.

#### Doubts

A working manual retry that abandons the current attempt is also defensible, provided users understand that it starts
the transfer over.

Option: B Confidence: confident Limits: small

### Q7: B, final answer

#### As the user

I'm waiting for a long conversation to reopen. The reconnect card offers **Reconnect now**, with help saying it will try
reconnecting right away. I press it and nothing changes. After thirty seconds, I wonder whether Farhelm registered my
click.

#### Decision

Keep the longer wait. Make **Reconnect now** visibly unavailable while an attempt is underway and available during a
scheduled retry delay, consistently across chat and terminal sessions.

#### Why

An enabled button should offer an action the user can take. The card already knows whether Farhelm is waiting or
actively reconnecting, and the connection code deliberately ignores the button during an active attempt.

Reflecting that distinction in the button requires neither progress reports nor changes to how Farhelm reconnects. It
also protects a nearly completed transfer from an impatient click.

This matters on a healthy slow connection too. A long conversation can take several seconds to arrive even at the
connection speed Farhelm aims to support.

I found no other follow-up warranted beyond Q1–Q6.

#### What the user would still run into

An accepted connection that stops delivering conversation data can still take a minute to retry. Exceptionally slow
connections can still time out. Reporting actual transfer progress could improve both situations, but the current
allowance is generous for the intended connection speeds.

#### Doubts

None.

#### What changed

A and C make a good case against interrupting a slow transfer. I agree with that tradeoff. Their argument doesn't
explain why the button should look usable throughout a period when Farhelm deliberately ignores it. The existing
distinction between waiting and trying gives us a cheap way to address that.

Option: B Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

With all six fixes from this plan now in Farhelm, my Farhelm-interface sessions settle messages accurately after
reconnects, keep conversations when restarted mid-reload, open long conversations over slow links, clean up failed Mac
launches, warn about old Podman containers on Restart, and drop hidden views once their sessions end. Beyond the
specific follow-ups in Q1–Q6, nothing else in how these six changes behave leaves me stuck or surprised.

#### Decision

Nothing else needs to happen beyond Q1–Q6.

#### Why

Reviewing all six commits (`6966b52e9`, `081adca6c`, `8749584a1`, `8b4059722`, `d11837547`, `81467c649`), the plan, and
the report shows the remaining items do not need follow-ups:

- The landing report's unasked leftover—a timing-sensitive slow-snapshot test
  (`a_snapshot_that_takes_long_to_arrive_still_attaches` in
  `crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs`)—uses a 500 ms watchdog, which is actually more
  generous than an existing 200 ms watchdog test in the same file (`direct_agent.rs:588`). It passed in landing and
  doesn't warrant preemptive churn unless it actually flakes.
- The 60-second wait for a silent accepted attach (and "Reconnect now" doing nothing while an attempt is already in
  flight) was a deliberate tradeoff over adding a new helm progress protocol, and matches pre-existing terminal
  reconnect behavior.
- The two small size-gate overruns (105 and 109 lines, mostly tests) are harmless bookkeeping, and unscoped Linux tests
  exercise the same non-scope cleanup code path that macOS uses.

#### What the user would still run into

If a host accepts a Farhelm-interface attach and then sends nothing, Farhelm waits up to 60 seconds before retrying, and
clicking "Reconnect now" does nothing in the meantime. Adding helm progress updates or letting "Reconnect now" cancel an
in-flight attach would avoid that, but silent-after-accept hangs are uncommon and Farhelm retries automatically, so it
is small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I open a Farhelm-interface agent over a slow connection, or after a drop when the host accepts the connection and goes
quiet. The reconnect card now waits up to a minute for the conversation to arrive, and right underneath "Reconnecting
(attempt 1 of 6)…" sits an enabled **Reconnect now** button whose tooltip promises to try reconnecting right away. I
click it, nothing happens, and I'm left wondering whether the button is broken for up to a full minute.

#### Decision

Keep the 60-second wait for long conversations, and add a small follow-up making **Reconnect now** visibly unavailable
while a reconnect attempt is already underway (explaining why, and enabled again during scheduled waits), for both
Farhelm-interface and terminal sessions. Nothing else beyond Q1–Q6 needs to happen.

#### Why

The longer wait is the right tradeoff over adding helm progress messages, and interrupting an active transfer on click
would risk restarting a nearly finished load. However, extending the wait from 5 seconds to 60 makes an enabled button
that silently ignores clicks much more noticeable, conflicting with Principles 4 and 5 and the maintainer's 2026-12-24
no-silent-failures decision.

Checking `crates/gui/farhelm-gui/src/terminal/chrome.rs` and `components/button.rs` confirms the fix is tiny and safe:
`reconnect_card` already knows whether an attempt is in flight (`recovery.status.next_attempt_in.is_none()`), and
Farhelm's button component already has the focus-preserving busy/unavailable mode (keeping Tab focus, card scrolling,
hover help, and an accessible name). The remaining items—including the timing-sensitive 500 ms-watchdog test, which is
looser than an existing 200 ms test in the same file—need no follow-up.

#### What the user would still run into

A host that accepts an attach and sends nothing still takes up to 60 seconds to retry automatically, and a full-length
conversation still won't open below about 17 KB/s. Adding helm progress updates or an explicit cancel-and-retry action
would avoid that, but silent-after-accept hangs and sub-17 KB/s links are uncommon, so it is small.

#### Doubts

None.

#### What changed

Changed from Option A to Option B, adopting Member B's **Reconnect now** button-state fix. In Round 1 I treated the
ignored click as a minor pre-existing quirk, but Member B showed that the 60-second timeout makes an enabled no-op
button genuinely confusing, and inspecting `button.rs` confirmed Farhelm already has the focus-preserving unavailable
button style needed for a clean, low-cost fix in `chrome::reconnect_card`.

Option: B Confidence: confident Limits: small
