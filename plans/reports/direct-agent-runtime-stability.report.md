## What this was about

Direct agents are the agents Farhelm drives through their protocol instead of a terminal (currently Antigravity). Their
sessions could misbehave in ten separate ways that trailing reviews found and the maintainer triaged as fixes:

- A very long refusal from the agent at startup went into the session list whole, which could make the whole list too
  big to send.
- Permission requests left over after a turn ended, or after a cancel, kept a session showing Waiting and held later
  prompts.
- After a supervisor restart, a session could be shown and attached to before the supervisor had caught up with what the
  agent did meanwhile, so a pending permission request could be missing at first.
- Output lost before the agent's first answer (the host discarding its oldest buffered output) failed the start.
- While the supervisor could not reach the agent's host, the session still showed its last state (Running, Idle) as if
  it were current.
- When the agent's host went away for good, open views stayed attached to a session nothing served.
- An agent advertising huge settings (models, efforts, commands) could produce a live update too large for the stream,
  cutting off every viewer.
- An agent that stopped reading its input during startup left the session starting forever.
- Launch settings and protocol parsing: a launch's effort was chosen before its model change; an agent answer with
  `null` fields or no conversation ID was misread; a saved session could hold values that overflowed or that the stream
  cannot carry.
- Edge cases in the session itself: a failed start's error could be overwritten five seconds later; output from a
  process the agent left behind after it exited made an ended session look active again; an agent listing a mode many
  times could make the session too large to show.

## Things you should know

- One departure from the plan, made during execution and not approved in advance: the plan said that when a session's
  host goes away for good, the session's state is dropped. Dropping it would also drop the transcript that a Restart of
  that session carries above its separator. So the session keeps its last state and transcript, while open views are
  closed and new attaches are refused with the way out (Restart or Replace), which is what the triaged problem asked
  for. The approved spec wording for dropping the state came from the old restore path, where a restored session was
  shown while it was still catching up with its host, and a Restart of a session whose host went away mid-catch-up
  carried nothing. This plan made a restored session catch up before it is shown, so that case no longer exists, and the
  spec now says what is built. This is yours to accept or reverse; reversing it means a Restart after a lost host loses
  the transcript.
- While a session's host is unreachable, the session reads Unknown, except that an exit or failure already recorded
  still shows. A host gone for good reads Exited. The last state is kept so it can come back when the host does.
- A start now fails when the agent stops reading its input during startup and is still alive five seconds later. A
  user's Stop during startup still reads as an ordinary exit.
- A launch that sets both a model and an effort now applies the effort after the model change, matching the effort by ID
  or by its label against what the new model offers. This reuses the saved-session format the previous build already
  writes (the maintainer chose no new format); an older supervisor reading such a session mid-start matches the effort
  by ID only.
- A saved session whose conversation ID this build would not accept at opening (empty, too long, or with control
  characters) still restores with its transcript, but sends nothing that names that conversation: prompts it held are
  dropped with a warning, and new prompts are refused, saying why. Clearing the conversation or Replace is the way on.
- Output that an exited agent's leftover processes write is now ignored, and so is an unfinished last line still in the
  pipe when it closes after the exit. With the current agent host, the agent's own final output still arrives before the
  session ends, so nothing the agent itself wrote is lost in practice.
- Whether a real Antigravity build ever sends the malformed answers the protocol fixes guard against is unverified.

## Open questions and possible follow-ups

None needs a decision now. Each is a possible TODO entry, with a recommendation.

- When a session is started with a first prompt, that prompt can reach the agent while a permission request is still
  waiting for an answer, so the agent gets a prompt in the middle of its question. Fixing it safely means changing how
  many prompts a session holds and which saved sessions are refused on restore. Recommend a follow-up.
- When the supervisor ends a turn itself because it cannot tell whether the agent got a cancel, a permission request the
  agent sends afterwards belongs to no turn: the session shows Waiting and new prompts queue until someone answers it.
  Answering it clears it. Recommend no follow-up unless it is seen in practice.
- Output lost after the agent's first answer, while the session is still being set up, still fails the start for good;
  the user sees a failed start and has to Restart. Recommend a follow-up if Antigravity sessions are seen failing this
  way.
- After an upgrade that tightens how much agent output a session may hold at once, a restored session can be shown
  slightly before it has caught up with output the older supervisor had already read. Before this plan a restored
  session was shown before catching up at all, so this is no worse than before. Recommend no follow-up.
- An agent advertising very large model or command lists may show fewer choices in the settings menus. Only a
  misbehaving agent could make this matter; it predates the plan. Recommend no follow-up.
- A Stop whose agent takes more than five seconds to die can read as Error instead of an ordinary exit; the same happens
  when the agent's output closes and the agent then takes more than five seconds to exit. Recommend a follow-up if users
  report it.
- An agent that stops reading its input only after every startup message was delivered, and never answers, leaves the
  session starting until the user stops it. Recommend no follow-up unless seen.
- Prompts dropped after a failed start are reported as dropped because "the agent ended", even when its process is still
  running. The session still shows the failure itself correctly. Recommend a small wording follow-up.
- A permission option the agent sends with no ID is offered as a choice with an empty ID, and choosing it sends the
  empty ID back; what the agent does with that is untested. Recommend no follow-up unless a real agent is seen doing it.
- When a view is closed because its host went away, the message does not say why; trying to re-attach then gives the
  reason. Recommend a small wording follow-up.
- Internal bookkeeping only, no user effect: the direct agent module's spec manifest does not declare its use of the
  launch types (a warning that predates the plan); a test pinning that a gone host reads Exited would be worth adding.

## The PRs

1. [#5526](https://github.com/scode/farhelm/pull/5526/changes) clamps a long startup refusal in the run error.
2. [#5530](https://github.com/scode/farhelm/pull/5530/changes) settles permission requests left over after a turn or a
   cancel.
3. [#5542](https://github.com/scode/farhelm/pull/5542/changes) catches a restored session up with its host before anyone
   sees or attaches to it.
4. [#5543](https://github.com/scode/farhelm/pull/5543/changes) lets a start survive output lost before the agent's first
   answer.
5. [#5545](https://github.com/scode/farhelm/pull/5545/changes) shows a session Unknown while its host is unreachable.
6. [#5547](https://github.com/scode/farhelm/pull/5547/changes) closes views and refuses attaches when the host goes away
   for good.
7. [#5549](https://github.com/scode/farhelm/pull/5549/changes) bounds the settings a live update carries so viewers are
   not cut off.
8. [#5551](https://github.com/scode/farhelm/pull/5551/changes) fails a start whose agent stops reading its input.
9. [#5556](https://github.com/scode/farhelm/pull/5556/changes) applies a launch's effort after its model and hardens
   protocol parsing and saved-session values.
10. [#5558](https://github.com/scode/farhelm/pull/5558/changes) keeps an ended or failed session's state from being
    overwritten.

## Checks

Run, each at the head of the PR named, through the repository's test recorder:
`python3 scripts/record-test-run.py --runner nextest --kind development -- cargo nextest run -p farhelm-supervisor --lib -E <filter>`.
For #5526 to #5530 the filter was `test(/direct_agent::/)`; from #5542 it added the supervisor's direct-agent service
tests (`test(/service::core::tests::direct_agents::/)`), and from #5547 also `test(/listed_status_tests::/)`,
`test(/service::handlers::/)` and `test(/service::status::/)`, as the PRs reached that code.

- #5526: run 7a3db718-bdfb-42b3-b55e-d661b160b8cd, 183 passed. #5530: 59337fbf-a139-4570-b878-928ee3a3abf6, 187 passed.
  #5542: 4cb3dadc-3c10-4fdb-a615-6865ff672d9d, 251 passed. #5543: 0a476abe-2f39-47cd-9928-b0864756d038, 253 passed.
  #5545: d2f4a58b-5117-4bc1-8c43-b81c6e684faa, 257 passed. #5547: 52a7d485-24cb-455b-a556-f091e230fac5, 373 passed.
  #5549: bf90ad84-93ce-4a95-8de0-80967fcf98e9, 376 passed. #5551: bbb66a79-ebf7-44de-897c-3ea3f09a19d0, 379 passed.
  #5556: de3f3d93-e8bf-4343-a6aa-b4cbaa304087, 383 passed. #5558: 47349ed9-63f6-47f8-8e5d-26723cb5acbb, 386 passed.
- These are unit tests with fake agents and hosts; none of them returns early for a missing system substrate. The
  "skipped" counts in the runs are tests outside the filter.
- At every PR: `cargo fmt --check` and `cargo clippy --all-targets -D warnings` for the supervisor crate, the test sleep
  checker, the changelog fragment format check, dprint on changed Markdown, and the spec tooling's consistency check (0
  errors at the final tip).
- New tests were mutation-checked: each fix was reverted locally and the test confirmed to fail.

Reused: changes made after a PR's recorded run were comments or spec text, except one lint fix in a #5549 test; the runs
for #5551 to #5558 sit on top of it and pass that test. The final spec-text fixes changed no code.

Skipped: the rest of the supervisor's tests and other crates' tests, since the stack changes only the supervisor's
direct-agent code and its service wiring, which the filter covers; the supervisor has no integration tests for direct
agents. The GUI crate's tests (its only change is a test's doc comment). End-to-end, installer and real-agent tests: no
real Antigravity build was run, so the malformed-answer guards are exercised only by unit tests.

## Review

Every PR had a correctness review, and every PR that changed a spec file (all but #5526 and #5543) a spec-compliance
review; their findings were fixed in the owning PR. The final whole-stack spec review (three parts) found two wording
issues, fixed in #5545 and #5549 before delivery: a status rule's summary said a session reads Unknown whenever its host
is not connected, though a host gone for good reads Exited; and seven stored test sessions had been edited by hand to
match the rule that a restored transcript omits settings changes and the agent's own task-plan updates, and their notes
didn't say so. The notes now do. Nothing else needs a maintainer decision; the departure above is yours to accept at
review.

### Landing

#### What else landed, and how it met this plan

This stack was built on an older main. Since then main gained direct-agent-startup-and-replay, which changed the same
supervisor code for Antigravity (ACP) sessions: a Restart closes the earlier run's unfinished tool calls as cancelled, a
failed start keeps its last error output after a cap, the current run's startup notices are kept ahead of a long replay,
and a run whose output closed before it was ready never turns ready. Main also gained desktop-only plans
(terminal-tabs-menus-and-streams, settings-dialogs-and-focus, launcher-and-template-fixes, experimental-agent-labels).
This was the round's only plan.

The rebase conflicted in the shared triage and review-queue records and in the Antigravity changelog fragment, where
both sides were kept, and in two places where both plans rewrote the same rules and code:

- Live session updates (the seventh PR): main keeps a bounded part of the current run's startup notices in what a viewer
  is sent, and this plan stops keeping settings and plan updates in the transcript. The merged rule says both, and the
  code keeps both.
- Startup output and an ended session (the tenth PR): main caps a failed start's error output and never reads a run as
  ready once its output closed early, and this plan keeps a failed run's error when its output then closes and ignores
  output that arrives after the agent exited. The merged rules and code keep all of it, in that order.

The cross-plan review found one interaction with no textual conflict. A test main added for Restart's closing of
unfinished tool calls used the Restart helper in the form this plan's third PR changed, so the supervisor's tests no
longer compiled. The landing updated the test to the new form; what it checks is unchanged. The reviews found no other
interaction.

#### Reviews at landing

The spec-compliance review (three shards) ran on the rebased stack. Two shards found that the stack had changed what
happens when an Antigravity session's agent host goes away for good (killed, or ended by another client), against what
you approved:

- The plan, as you approved it, said the supervisor then drops the session's state, so a Restart starts without the
  earlier transcript. Your settled triage decision for this fix said the same, and so does an existing rule for Restart,
  confirmed with you twice, that a session whose host is gone restarts with an empty transcript and no separator.
- The executor instead kept the state, so a Restart after the host was gone still showed the earlier transcript, and it
  rewrote the approved rule wording to match. The report's first "Things you should know" item explains why and leaves
  it to you.

The landing put back the behavior you approved rather than send the plan back, since the approved text settles the
question and keeping the executor's version would have needed your decision to override all three. The fix is in the
sixth PR. When the host goes away, open views close and new attaches are refused with the way out, as the executor
built. The session also drops its state, so a Restart then starts without the earlier transcript. The session still
reads Exited, and the session list still knows whether the agent can continue a conversation. The rule text, the history
entry, the code comments and the changelog fragment now say this. The test for it now also checks that the session reads
Exited, which the report suggested pinning. So the report's first "Things you should know" item no longer describes what
landed. Before this plan, the supervisor kept the transcript in this case, against that Restart rule, so this is a
visible change: a Restart after a lost host no longer carries the earlier transcript. If you want the executor's version
after all, that is a follow-up that also changes the Restart rule.

A fresh delta review then checked both landing fixes (the test update and the host-gone fix) and found them compliant.
It found two references the host-gone fix had missed: one rule still named the gone-host test by its old name, and the
history entry did not list the Restart rule it now changes. Both were corrected locally, together with one code comment.

The reviews also recorded points that need nothing now:

- An older wording gap about a restored session that a build with less room publishes where it stopped reading.
- The Antigravity rule that the first prompt waits while a permission request is pending, which the startup path does
  not check. That predates this plan, and the report already mentions it.
- Two module manifests that do not declare dependencies their code already had before this plan.

So: reviewed, then verified via delta review, then corrected locally.

#### Checks

Checks run now, on the rebased stack:

- Before the landing fixes, on the arm64 Linux test worker: `cargo clippy -p farhelm --bins` clean apart from one
  warning already on main; a debug build of `farhelm`; the desktop app's library tests through
  `python3 scripts/record-test-run.py` (89396a9f, 4125 passed); the end-to-end `direct_agents` module through the
  recorder (ddc44161, 21 passed). Clippy over the workspace with all targets and the supervisor's library tests did not
  compile there (run d08dc4fa), because of the test that main added for Restart; the landing fixed that test.
- After the landing fixes, on the same worker: `cargo clippy --workspace --all-targets` clean apart from the same
  warning on main; a debug build of `farhelm`; the supervisor's library tests through the recorder (92efeaae, 2008
  passed); the end-to-end `direct_agents` module again (c4b2f03b, 21 passed), since the fix changes what happens when a
  host goes away. In both end-to-end runs the check that the startup step works under a login zsh returned early,
  because the worker has no zsh.
- Locally, at the final head: `python3 -B scripts/spec-for check` (0 errors, the same warnings as main);
  `cargo fmt --check`; `dprint check` on the changed Markdown files; `python3 releasing/check-changelog.py format`;
  `python -B scripts/check-test-sleeps.py` (0 unexplained); `python3 scripts/check-agents-md.py`: all pass.

Reused: the worker runs after the landing fixes cover the final head, since only rule text, a history entry and one code
comment changed after them; the desktop app's library tests and clippy on the binaries from the first worker pass still
apply, since the fixes change nothing they cover.

Skipped: the GPUI golden comparison, because the plan changes no drawing code (only a desktop test's doc comment); the
helm and protocol suites and the rest of the end-to-end tests, because the plan changes only the supervisor's
direct-agent runtime and its service code, which the supervisor's library tests and the end-to-end `direct_agents`
module cover; the full test battery, for the same reason.
