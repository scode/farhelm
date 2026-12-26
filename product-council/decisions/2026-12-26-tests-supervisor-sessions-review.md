# Follow-ups after strengthening host session tests

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of tests-supervisor-sessions
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work repaired ten automated tests and added three new ones covering how Farhelm creates, restarts, stops, and
deletes sessions on a host, transfers files, and carries over a stopped agent's final output on Restart. Nothing changed
in how Farhelm behaves today. Two follow-up questions came out of reviewing these changes:

1. **No automated test checks that a refused Restart for a missing or moved folder leaves a running chat agent alive:**
   Nothing is broken today; this is purely about automated test coverage. This work added a test confirming that when
   you Restart a terminal agent whose working folder was removed or moved, Farhelm refuses the restart without stopping
   the live agent. Chat agents run their own separate copy of those folder checks before stopping the agent on Restart,
   and no automated test currently verifies that a refused Restart leaves a running chat agent alive if a future change
   moved those checks after the stop. Should Farhelm leave test coverage as it is, or add a matching automated test for
   chat agents?
2. **Anything else needed after these host-session test changes:** Beyond item 1, does anything else in these changes
   need a fix, follow-up, or decision?

## As the user

1. I have a chat agent halfway through a job when its working folder gets renamed or removed—say while I tidy up folders
   on that machine. I press **Restart** and confirm that the running agent may be stopped. Farhelm sees that the folder
   is gone or now points to a different folder, refuses the restart, and leaves my running chat agent alive and
   connected so I can restore the folder or finish what it was doing. That already works today, so I would see nothing
   change. I would only care if a future update broke it and clicking **Restart** killed my running agent without
   starting a replacement.
2. I never see automated tests directly, and nothing in how Farhelm behaves changed. When I restart a terminal agent,
   Farhelm waits briefly for the last lines it printed while stopping, then starts the replacement with that history; if
   the old terminal stops answering altogether, Farhelm goes ahead after five seconds so I am not left stuck without an
   agent. Today that all works, and I would only notice a problem if a future change accidentally removed that
   five-second cap or broke one of the other remaining safeguards without a test catching it.

## Decision

1. **No automated test checks that a refused Restart for a missing or moved folder leaves a running chat agent alive —
   confident:** Add an automated test verifying that restarting a running chat agent whose working folder is missing or
   moved refuses the restart and leaves the running agent alive and connected, matching the terminal-agent test. Nothing
   in the app changes. Leaving coverage as it is was turned down because chat agents perform the folder check separately
   from terminal agents, killing an active agent on a refused Restart destroys live work, and existing chat tests
   already have the setup needed to check this cheaply.
   - _Limits:_ None. This protects existing behavior without changing what the user sees.
2. **Anything else needed after these host-session test changes — tentative:** Recommendation (two of three members):
   nothing else needs to happen beyond the chat-agent test in item 1. Adding a dedicated automated test for the
   five-second cap on waiting for a stopped terminal's last output (recommended by the third member) was turned down by
   the majority because a terminal going silent without disconnecting is rare, the cap is a short, explicit time limit,
   and testing its expiry requires either a five-second real-time wait or reworking test timing. Leaving out tests for
   two other minor cases—retrying an interrupted session start when Farhelm's record of the started session is somehow
   missing, and forcing an exact race between clicking **Stop** and the agent exiting on its own so the "Stopped by
   user" note stays—was unanimous because the first cannot happen in normal use and the second would require special
   test-only hooks inside the app while each protection is already tested on its own. Nothing changes for Farhelm users.
   - _Limits:_ None today. A future change could drop the five-second cap on waiting for a stopped terminal's last
     output (or break the unused missing-session retry fallback) without a dedicated test catching it. This gap is
     avoidable with extra test setup or a slower test; the majority considers the remaining risk small because nothing
     is broken today and hitting a silent-but-still-connected terminal is rare, whereas the third member considers
     guarding against an indefinite wait on Restart worth one narrow test as long as it needs no special hooks in the
     app. Even with the five-second cap working, any final output that has not arrived after five seconds can be missing
     from the new terminal; that limit is necessary because Farhelm cannot both bound the wait and guarantee output that
     never arrives.

## Why

1. **Missing chat-agent folder-refusal test:** Killing a live agent on a refused Restart destroys active work, and
   `restart_direct_session` in `crates/farhelm-supervisor/src/service/core/direct_agents.rs` (lines 3786–3795) calls
   `ensure_cwd_usable` and `ensure_cwd_identity` independently of the terminal-agent path. Because the two paths are
   separate, the new terminal test (`a_missing_or_repointed_folder_refuses_the_restart_and_leaves_the_agent_alone`)
   would keep passing if a refactor moved the chat-agent checks after teardown. Adding the test in
   `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs` needs no production hooks: neighboring tests such
   as `a_restart_never_carries_one_conversation_into_another` already start a live direct agent, refuse a Restart, and
   confirm no scope was signaled and the running runtime stays connected. That fits the 2026-12-24 test-coverage ruling.
2. **Nothing else beyond Q1:** All nine commits (`#6468`–`#6476`) are test-only repairs (plus `enforced_by` updates and
   a small alignment in `R-E956A`'s summary), verified by deliberate fault injections. All three members agreed that the
   missing-row fallback in `validate_retry` (`#6469`, unreachable because reservation and session row commit together),
   forcing the exact Stop-note overlap (`#6470`, covered individually by
   `transition_policy_covers_every_state_and_transition`), and the four-second stall margin on the last-output test
   (`#6476`, which prints elapsed time on failure and has no recorded flake) do not earn follow-up work. On the
   five-second `SEED_SETTLE` cap in `restart_seed` (`host_restart.rs:480`),
   `a_restart_waits_for_the_stopped_programs_last_output` runs under `flavor = "multi_thread"` with a real child process
   and `spawn_blocking` gate, where Tokio paused time is not available. Members A and C judged that a five-second
   real-time test or reworking timing around a six-line `tokio::time::timeout` wrapper is disproportionate for a failure
   requiring a terminal that neither reports exit nor disconnects; Member B argued a narrower single-thread unit test
   calling `Supervisor::restart_seed` with `host_with_history` and paused time could guard against an indefinite hang
   cheaply without production hooks.

## Where the members differed

- **Q1 (confident, settled in round 1):** All three members agreed unanimously and confidently on Option B from round 1;
  no debate round was needed. (The best argument against it is that `restart_direct_session` is well commented and
  seldom reordered, so the test may never trip.)
- **Q2 (tentative, 2–1 favoring Option A):** In round 1, A and C chose Option A (confident: nothing beyond Q1) while B
  chose Option B (confident: add a test for the five-second exit-wait cap, assuming the existing Restart test could
  advance Tokio's clock). After the chair noted for round 2 that `a_restart_waits_for_the_stopped_programs_last_output`
  uses `flavor = "multi_thread"` (which disallows Tokio paused time), B adjusted its proposal to a narrower
  single-thread test of `Supervisor::restart_seed` using `host_with_history` and held Option B confidently (still
  caveating that it would drop the test if a production hook turned out to be needed). A conceded no production hook is
  required (the existing fixture could wait five real seconds) and C pointed out no supervisor core tests currently use
  paused time; both A and C held Option A confidently. The best argument against Option A is that removing the
  five-second deadline completely would still pass the landed last-output test and could leave Restart hanging
  indefinitely after stopping the old agent.

## Members' answers

### Q1: A, first answer

#### As the user

I'm in a chat session with an agent that is halfway through a job. Its folder has been renamed or removed, perhaps
because I tidied up my checkouts. I press Restart and accept that the running agent will be stopped. Farhelm says the
folder is gone or has moved, and the agent keeps working. That is what I want. If an update broke this, my agent would
be stopped mid-job and nothing would start in its place, and I'd be angry.

#### Decision

Plan a small automated test. It should show that a Restart refused because the folder is missing or has moved leaves a
running chat agent working and its open chat connected. Nothing in the app changes.

#### Why

The harm would be interrupted work, and the situation is ordinary enough. I checked the code: the folder is checked
before anything is stopped, so nothing is broken today. The check itself is shared with terminal agents, but its place
in the chat Restart sequence is separate, so the terminal test can't protect it. I found no chat test that covers this.

The test is cheap. Neighboring tests already start a live chat agent, have a Restart refused for another reason, and
confirm that the agent stays connected and nothing was stopped. This one mostly needs a real folder that is then removed
or repointed. That fits the maintainer's ruling: add obvious tests that guard real behavior, and skip those that need
new machinery.

#### What the user would still run into

None.

#### Doubts

The Restart sequence is heavily commented and seldom reordered by accident, so the test may never catch anything. It's
still worth its small cost.

Option: B Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

I renamed a project folder while its chat agent was running. Later I press Restart and Farhelm tells me it can't find
the folder. I'd expect the chat to stay open and the agent to keep running. I could put the folder back and try again.

If the agent had already stopped, I'd have lost the very thing I was trying to restart, with no replacement.

#### Decision

Add an automated test that a refused Restart leaves a running chat agent alive, both when its folder disappears and when
its path leads somewhere else.

#### Why

Permission to stop an agent as part of a Restart shouldn't cost me the agent when Farhelm already knows it cannot
restart it.

The terminal and chat implementations call the same folder checks independently. The new terminal test could keep
passing if someone moved the chat checks after teardown.

The existing chat test for a Restart refused because of an earlier host already demonstrates how to check that the same
agent remains connected, its viewer still accepts input and no new run was started. Reuse that setup with a real
temporary folder and its recorded identity. Give permission to stop, so the test can distinguish the folder refusal from
a refusal about consent.

This fits the maintainer's decision to add straightforward tests protecting real work.

#### What the user would still run into

None. This protects existing behavior.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q1: C, first answer

#### As the user

I have a chat agent running in Farhelm when its working folder gets moved or deleted—for example, I renamed a checkout
or cleaned up a temporary folder—and I click Restart. I expect Farhelm to notice the folder problem first, refuse the
restart, and leave my running chat agent alive so I do not lose its live work. Today that already works, so I would not
notice anything missing right now. I would only care later if a future change broke it and clicking Restart killed my
running chat agent before failing to start a new one.

#### Decision

Plan a small follow-up adding an automated test confirming that restarting a running chat agent whose working folder is
missing or moved refuses the restart and leaves the agent running, matching the test already added for terminal agents.

#### Why

Killing a live agent on a refused Restart destroys active user work (Principles 1 and 9), and the 2026-12-24
test-coverage ruling is to add straightforward tests that guard real user-impacting behavior without needing new
production machinery. Directly integrated chat agents run their own separate copy of `ensure_cwd_usable` and
`ensure_cwd_identity` inside `restart_direct_session` (`crates/farhelm-supervisor/src/service/core/direct_agents.rs`), a
path edited frequently by recent restart work, and `tests/direct_agents.rs` currently has no test covering missing or
repointed folders at all.

Adding the test is cheap and needs zero production hooks: `tests/direct_agents.rs` already has
`stored_direct_session_shaped` and refusal-liveness patterns like
`a_restart_never_carries_one_conversation_into_another` that verify no scope was signalled and the running runtime and
generation stay unchanged.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: A, first answer

#### As the user

Nothing I see changed. I'd care only if one of the remaining untested details broke later. Examples are the last lines
an agent printed while being stopped, or a retry after an interrupted create. I can't come up with a realistic situation
where today's app lets me down here.

#### Decision

Nothing beyond the test in Q1.

#### Why

The report names four other leftovers, and none earns work:

- **Retry when the stored session is missing.** The host stores the session and the request together, so this shouldn't
  happen. It is a backstop.
- **The five-second limit on waiting for last output.** If it is reached, Restart goes ahead and a few final lines may
  be missing from the history. That is a small loss in a rare case.
- **The "Stopped by user" test makes the overlap likely, not certain.** Forcing it would need a new hook in the app. The
  report says it fails for the way the note used to get lost, and another test checks each protection alone.
- **The last-output test can fail if the machine stalls for about four seconds.** Its failure message gives the elapsed
  time, so the cause is easy to see. I found no recorded flake for it. If it starts failing, the existing flake process
  covers it.

#### What the user would still run into

None today. A later change could break one of these backstops unnoticed. Nothing fundamental requires that, but a
typical user is very unlikely to meet any of them.

#### Doubts

I read the reports and selected changes, and ran nothing. On a heavily loaded machine the last-output test might prove
flakier than expected.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I restart an agent whose terminal has got stuck and will never report that its program ended. After a few seconds I want
the new agent to start, even if a last line or two is missing. Farhelm does that today. I'd be affected only if an
update removed the time limit and I also hit such a stuck terminal.

#### Decision

Nothing beyond the test in Q1.

#### Why

The harm would be real: the old agent is already stopped, so a Restart that waited forever would leave me with nothing
running. But it takes two unlikely things together. A terminal has to stop reporting without its connection being lost,
since a lost one already ends the wait. And someone has to remove a deliberate, named and documented limit.

A test would also cost at least five real seconds per run, or need its clock setup reworked.

#### What the user would still run into

None today. A later change could remove the limit unnoticed by tests. Nothing fundamental requires that gap. It is small
because a typical user would almost never have a terminal stuck this way.

#### Doubts

Member B is right that this needs no new hook in the app. The landed test's setup could withhold the exit and simply
wait. If someone is already editing that test, adding the case is reasonable.

#### What changed

My choice hasn't. The best argument against it is that removing the limit would pass the landed test, which is true. I
also concede that the technical obstacle is smaller than Member C suggests. What decides it for me is how unlikely the
failure is.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I restart a terminal agent. It prints something important while stopping, perhaps the location of a file it just wrote.
I want to see that in the restarted terminal.

If the old terminal stops responding altogether, I still want the replacement to start. Waiting indefinitely for the
last few lines would leave me with neither a working agent nor a way to make progress.

#### Decision

Add one automated test that Restart goes ahead after five seconds when the old terminal never reports its exit, carrying
forward the history already available. Leave the other reported gaps alone.

#### Why

The landed test establishes that Restart waits for late output and proceeds promptly when it arrives. Removing the time
limit entirely would still pass that test. An indefinite wait after the agent has stopped is a distinct failure worth
guarding.

The new stand-in already lets a test withhold the exit record. The wait uses Tokio's clock, which the supervisor tests
can advance. This looks practical without another production hook or a narrowly timed real-world assertion.

The missing-session retry case is different. A normal create commits its reservation and session together. I see no
ordinary interruption that produces the missing row. The Stop test also has separate coverage of the individual storage
protections. Forcing a particular overlap adds little.

#### What the user would still run into

Output that hasn't arrived when the wait ends can be absent from the new terminal. Farhelm cannot both wait a bounded
time and guarantee receipt of information that may never arrive.

#### Doubts

The five-second test is worth doing only while it can reuse the existing machinery. I wouldn't add a new production hook
for it.

Option: B Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

I restart a terminal agent. I want to see what it printed while stopping, especially if it just told me where it saved
something. But if the old terminal stops responding altogether, I still want the replacement to start.

An indefinite wait after the old agent has stopped would leave me unable to get on with my work.

#### Decision

Add an automated test that Restart proceeds with the available history when the five-second wait expires. Leave the
other reported gaps alone.

#### Why

The existing test could pass if someone removed the deadline entirely. That regression would have a more serious
consequence than missing a few lines of output.

The existing end-to-end Restart test needs multiple threads. A separate test can exercise `Supervisor::restart_seed`
directly on a single-thread runtime. The neighboring `host_with_history` helper already provides a running terminal with
known history on that runtime. An existing supervisor test also demonstrates pausing the clock after setup.

Withhold the exit record, advance the clock past five seconds and require the history request to complete. This needs no
new production deadline hook.

The missing-session retry fallback and exact Stop interleaving still don't warrant additional machinery.

#### What the user would still run into

Output that hasn't arrived when the deadline expires can be missing. Farhelm cannot guarantee receipt of information
that may never arrive while also bounding the wait.

#### Doubts

I haven't executed the proposed test. If it requires new production machinery after all, I'd drop it.

#### What changed

The chair established that my original suggestion couldn't use the existing Restart test's runtime directly. The
neighboring single-thread history test provides a narrower way to check the deadline, so I still favor adding it.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I never see automated tests directly. Once this batch of host-session tests has landed, everything they guard—checkout
records, interrupted create retries, exit-code status, "Stopped by user" notes, refused restarts, cancelled downloads,
upload limits, unreadable delete records, and carrying over an agent's last output on Restart—works today and is guarded
against future regressions.

#### Decision

Nothing else needs to happen beyond Q1.

#### Why

Inspecting all nine commits (`#6468`–`#6476`), the plan, and its report shows test-only changes (plus `enforced_by`
updates and one small alignment in `R-E956A`'s summary), all verified by deliberate breaks and passing across Linux and
Mac suites. The other report leftovers do not justify follow-ups under the 2026-12-24 test-coverage ruling:

- The missing-row fallback in `validate_retry` (`#6469`) is for a state the product does not create, since the
  reservation and session row are committed together.
- The "Stopped by user" overlap test (`#6470`) cannot force the exact interleaving without a new production hook, and
  `transition_policy_covers_every_state_and_transition` already tests each store rule individually.
- Testing the five-second timeout cap on waiting for an agent's last output (`#6476`) would require either a five-second
  sleep or a new test deadline hook, and the test's four-second observation bound already prints elapsed time if a
  heavily stalled machine triggers a false failure.

#### What the user would still run into

Nothing today. A later change could break the five-second cap on waiting for last output or the unreachable missing-row
retry fallback without a dedicated test catching it. Closing those gaps is avoidable with extra test machinery or a slow
test, and small because nothing is broken and a typical user is unlikely to be affected.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I never see automated tests directly. When I restart a terminal agent, Farhelm waits briefly for its last lines of
output and then starts the new agent, carrying that history forward. If the old terminal stops answering altogether,
Farhelm still goes ahead after five seconds so I am not stuck waiting forever. Nothing is broken today; I would only
notice if a future change accidentally dropped that five-second bound.

#### Decision

Nothing else needs to happen beyond Q1.

#### Why

All nine commits (`#6468`–`#6476`) are test-only repairs verified by deliberate breaks, and none of the remaining
coverage gaps earns a new follow-up under the 2026-12-24 ruling. Member B's concern—that dropping the five-second
timeout in `restart_seed` could hang Restart indefinitely—is a real failure mode, but `restart_seed`
(`host_restart.rs:480`) is a six-line `tokio::time::timeout(SEED_SETTLE, ...)` wrapper, and testing its expiry is not
free here. Unlike Member B's assumption, `a_restart_waits_for_the_stopped_programs_last_output` runs on
`flavor = "multi_thread"` with a real OS child process and `spawn_blocking` gate, and no test under
`crates/farhelm-supervisor/src/service/core/tests/` uses Tokio paused time (which requires `current_thread`). Testing
the five-second cap therefore requires a real five-second sleep, reworking the fixture onto paused time, or adding a new
production deadline knob—which Member B's own doubts rule out. The unreachable missing-row retry fallback and forced
Stop interleaving similarly do not justify new machinery.

#### What the user would still run into

Nothing today. A later change could break the five-second cap on waiting for last output or the unreachable missing-row
retry fallback unnoticed. Closing those gaps is avoidable with extra test machinery or a slow test, and small because
nothing is broken and a typical user is unlikely to be hit.

#### Doubts

None.

#### What changed

Held Option A. Member B's strongest argument—guarding against an indefinite Restart wait—rested on assuming
`host_terminals.rs` can already advance Tokio's clock, which the chair's fact refutes (`flavor = "multi_thread"`, zero
`start_paused` tests in supervisor core tests).

Option: A Confidence: confident Limits: small
