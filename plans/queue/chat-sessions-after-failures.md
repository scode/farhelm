# Don't lose or duplicate chat sessions after a failure

## Goal

Two rare failures mislead Farhelm about a chat session. If the program running the agent dies while Farhelm reconnects
to it, a Replace of several sessions can delete a chat whose last output was never read. If the database was restored
from a backup and its launch record is damaged, repeating a create can start a second agent in the same conversation.
After this plan Farhelm refuses, or shows the existing session, whenever it can't be sure.

The maintainer asked for these fixes in triage, then on 2026-12-28: "I want to move straight into the to-do planning
flow to execute the decisions", and agreed to group these outcomes in one plan. Each outcome below is quoted from
`TRIAGE_OUTCOMES.md`; its Decision and Completion criteria are requirements. The planning notes are the planner's
proposals: keep to them unless the code shows a better way within the same criteria.

## Outline

PR 1 sets the existing unread mark on two more failure paths, and in the sibling path the same outcome depends on. PR 2
asks the existing reader of launch records (`RecordedLaunches`) for launches later than the first, both before a
repeated create relaunches and before a refused repeat deletes. No schema, message or file format changes. The PRs share
only a test file; PR 1 goes first.

## PR 1: trailing-bulk-replace-unread-during-pinning.md

Bookmark `plan/chat-sessions-after-failures/01-unread-after-lost-host`, title type `fix`.

### Outcome as recorded

- Outcome: `fix code`
- Assessment: Farhelm reconnects to a chat agent that has just started, the first reply arrives in a gap of
  milliseconds, and the agent's host process dies right then. Bulk Replace should refuse a session with unread output,
  but Farhelm has forgotten there was any and deletes the session with its attachments and unsent prompt. Confirmed.
  Very rare, and no message sent through Farhelm had been answered yet. Checked on main (`18aa078e2`) by reading the
  code (`crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `serve` returns early after `pin_child`), not
  reproduced. The detail of R-M429Y already requires the refusal. Bucket: `highest`.
- Decision: One question settled 5 findings: "Which very rare failures that can cost a session, an agent or a recipe are
  worth guarding against?" The maintainer chose "Fix items 22, 24, 26, accept 23 and 25" on 2026-12-28. For this finding
  that means `fix code`.
- Completion criteria: When Farhelm loses the agent before finishing its check of the process, bulk Replace leaves the
  session alone unless all output is known to have been read. A test: the first answer is caught up, the second reports
  more output, the check fails and the host dies.
- Execution: pending

### Planning notes: the code today

`crates/farhelm-supervisor/src/direct_agent/runtime.rs`, `serve` (about 6271):

1. 6288-6291 assigns `state.unread = core.is_none_or(|core| core.offset() < info.end)` from the connection's first
   `Info`.
2. 6310 calls `pin_child(&mut connection)` (`hosts/terminal.rs`, about 2976), which asks for `Info` at least twice more.
3. `Child::Unpinned` returns `Ended::Lost`, and `Err` returns `Ended::request_failed`. Both leave before 6349, where
   `state.unread |= ... < info.end` would take in the newest answer.
4. `run_connections` (5544) reconnects, gets `ConnectError::Gone`, and calls `retire(Link::Gone)` (5693). Its
   `core.leaves_unread()` uses the old `replay_end`, so the flag stays false.
5. `reading().unread` (5214) is false, so `check_bulk_replace` (`service/core.rs` 15865-16010, unread check 15995)
   passes.

It needs an already published core that was caught up to the first answer. With no core, `is_none_or` already gives
true.

### Planning notes: the change

In `serve`, on the two failure exits of the pin only, before returning:

    state.unread |= core.is_none_or(|core| core.exit.is_none());

- A core that has already read its exit has read everything that matters: output after the exit is passed over (doc of
  `output_is_over`). With the first answer caught up, that is "known to have been read". Every other case is not known,
  because even the last answer received says nothing about output written after it.
- A false positive clears itself: the next successful connection assigns the flag again rather than or-ing it.
- Only bulk Replace reads the flag (R-05KGH). An individual Replace, Delete and Restart are unaffected. `known_run()`
  already carries the flag across a supervisor's reopen of the run.
- Update the `SharedState::unread` doc (about 4249-4258), which now has a second reason to be true.

Size: about 10 lines with comments, plus tests.

Ruled out:

- Returning the partial `Info` from `pin_child`. It is shared with terminal hosts, Delete and Restart, and would still
  miss output written after the last answer.
- Setting the flag before every pin. It would briefly be true on healthy connections.
- Remembering only the largest `end` seen. It does not meet "unless all output is known to have been read".

Sibling gap, asked for by the queued finding though not by the completion criteria: `follow` polls `Info` for inherited
input (about 6636-6650) and passes it to `Core::settle_inherited` (3004), which ignores `info.end`. R-BEYC2 allows
stream records after an `Info` reply to lie below its `end`, so a host that dies right there loses the same knowledge.
Fix it here too: a `known_end` field on `Core`, raised in `settle_inherited` and used by `leaves_unread` as
`offset < replay_end.max(known_end)`. `replay_end` itself cannot be reused because it controls `reads_live`. About 10
more lines and one pure test. `leaves_unread` also holds back `driver_deadline_ms`, so a deadline now waits for output
the poll said exists. That is the rule the function already applies to replay; say so in the docs of both. A sticky
`state.unread |= ...` in the poll would be smaller but wrong: nothing clears it on a healthy connection.

Fix the sibling gap described above (the poll for inherited input) in this PR too. It loses the same knowledge in the
same way.

### Tests

- `direct_agent/runtime/tests.rs`: add a mode to `StandInAgentHost` / `OnRead` (13618, 13633), following `lost_mid_read`
  (14590) and `nameless_run_lost_mid_read` (about 14640). First connection: adopt, publish a nameless core, drop. Second
  connection: `Info` 1 caught up, `Info` 2 (the pin's first) with a later `end`, then remove the socket and hang up at
  `Info` 3. The connection setup consumes `Info` 1, so `DieAtSecondInfo` does not cover this unchanged. Assert link
  Gone, no conversation, `reading().unread` and `known_run().unread`.
- A core that has read its exit, on a host that reports the exit: the host goes at the second connection's `Info` 2, the
  pin's first. Stays false. `Info` 3 would not do: the pin returns as soon as an answer reports the exit. So the mode
  takes the request at which it hangs up as a parameter.
- Beside `a_host_lost_while_its_output_waits_leaves_it_unread` (14693): the inherited-input case.
- `service/core/tests/direct_agents.rs`, beside `bulk_replace_refuses_a_run_whose_output_was_never_all_read` (about
  7745): the same loss makes a marked Replace refuse with the existing words, and the session stays.

No reference images change. No new wording.

## PR 2: trailing-retry-after-unsettled-restore.md

Bookmark `plan/chat-sessions-after-failures/02-later-launch-evidence`, title type `fix`.

### Outcome as recorded

- Outcome: `fix code`
- Assessment: After restoring a backup taken while a session was being created, with its records unreadable or unsavable
  at that startup, a script that repeats the original create request starts a second agent in the session. It repeats
  the prompt, and a restarted agent may keep running unseen. Partly correct: this is established for chat sessions, the
  loss of the session is not. The app never repeats requests this way. Checked on main (`18aa078e2`) by reading the code
  (`service/core.rs`, `service/core/direct_agents.rs`, `store.rs` in the supervisor), not reproduced. Bucket: `high`
  suggested.
- Decision: One question settled 5 findings: "Which very rare failures that can cost a session, an agent or a recipe are
  worth guarding against?" The maintainer chose "Fix items 22, 24, 26, accept 23 and 25" on 2026-12-28. For this finding
  that means `fix code`.
- Completion criteria: Before a repeated create request starts an agent, a later launch of that session, recorded or
  unreadable, counts as already started or as not yet known. The clean-up of a refused retry uses the same check. A test
  covers an unreadable later launch with a failed settlement. The same check should also fix
  `trailing-direct-retry-overlapping-agent.md`, which is still undecided: say in the PR whether it does.
- Execution: pending

### Planning notes: the code today

`crates/farhelm-supervisor/src/service/core.rs`:

- `resolve_reservation` (11818), Pending case, asks `reserved_launch_evidence` (12010). That checks the row, then the
  scope and sentinel of generation 0, then `direct_launch_evidence` (`core/direct_agents.rs` 2457) or
  `host_launch_evidence` (`core/host_launch.rs` 1112).
- `direct_launch_evidence` counts a published runtime, else only generation 0's record. After a restored database, the
  row can say generation 0 while the launch folder holds an unreadable record of launch 1. No runtime is published for
  that chat, so the answer is `Absent`.
- `Absent` gives `Resolution::Relaunch`. `launch_reserved` uses `SessionStore::restart_pending_launch` (`store.rs`
  4938), which checks only the row, and a second agent starts with the prompt.
- Startup normally prevents this by settling the reservation (about 8480 and 7770), but a failed settlement is only
  logged, and a failed listing gives it nothing to settle.
- Clean-up: `record_refused_create` (12268), `Reserved::Retry` arm, calls `store.delete_untouched_retry` (`store.rs`
  7356), again a row-only check, so a refused retry can delete the session whose later launch is on disk.

Terminal sessions are mostly masked: their unavailable placeholder in `entry.terminal` counts as `Present`, even when
the folder merely could not be listed. That is the queued, undecided
`trailing-terminal-retry-missing-launch-records.md`. This plan does not fix it: leave that item in the queue. Skipping
the placeholder here would be wrong, because a later host known only from its socket would then read as `Absent` and a
second agent would start.

### Planning notes: the change

Reuse `RecordedLaunches::read(state_dir)` and `.of(id)` (`core/host_handover.rs`). It works from file names, so a
damaged record still counts. It returns `None` for an incomplete listing, and treats a missing folder as no launches.
One helper on `Supervisor`:

    later_launch_evidence(id): listing incomplete -> Unresolved
                               any generation > 0 -> Present
                               otherwise          -> Absent

Call sites:

1. `reserved_launch_evidence`, after the generation-0 scope and sentinel reads and before the terminal or agent-host
   probe, because that probe can fence the first stage. `Present` returns at once, which replays the existing session
   and settles the reservation. An incomplete listing is held to the end, exactly as `unasked` is: the probe still runs,
   and only a final `Absent` becomes `Unresolved`. A retry whose chat is already running, or whose host still answers,
   then replays as it does today. `Unresolved` gives the existing "cannot tell whether this intent key's create ever
   launched..." refusal and leaves it pending. The read-only approval inspection (about 10358) gets the check too.
2. `record_refused_create`, `Reserved::Retry` arm, before `delete_untouched_retry`. On `Present`, return the same
   `unrecorded_outcome` as the existing `Ok(false)` branch. On `Unresolved`, return `unrecorded_outcome` with the cause
   "the launch records could not be listed", never that the session ran. In both cases the row, entry and launch files
   stay.

Update the "Four independent sources" doc (about 11960), citing R-FHJE0 for the order rather than restating it. In
`store.rs`, the doc of `delete_untouched_retry` says that the row has no sign of a launch (R-DS43B). Add: "The store
sees only the row's signs. The caller checks the launch records first (R-DS43B)." Add launch records to the separate
evidence that the doc of `shows_no_launch` lists, and update the comment on R-DS43B in `record_refused_create`.
`recover_unconfirmed_direct_launch` needs no change. It adopts nothing while the entry's recovery is unreadable (tests 1
and 2). When every later launch's host was found gone, it may still adopt launch 0's verified host, as a reload does
(R-HQJ57). Size: about 40-45 lines plus tests.

Ruled out:

- In-memory `RunCells::recovery`: taken when the sessions were loaded. A listing taken at retry time is better evidence.
- Checking inside the SQLite transaction: the records are files.
- `later_direct_launch`: it contacts hosts, and gives `None` for a gone host or another kind.
- Making settlement failure stop startup: larger, and does not cover a failed listing.

**Does it also fix trailing-direct-retry-overlapping-agent.md? Yes**, for the reported case. The listing is taken at
retry time, so once access to the folder is back, launch 1's record makes the retry replay; until then it is refused as
unknown. Say so in the PR and remove that item too. Residual (inferred): if launch 1's record is already gone, because
its host was confirmed ended or a reboot cleared it (R-CKFZJ), there is no evidence left. No earlier agent is then
running, so nothing overlaps, but the prompt can be sent again.

This PR also fixes the untriaged finding `trailing-direct-retry-overlapping-agent.md`. Once its second test below
passes, remove that feedback file and its index entry too, and say so in the PR.

### Tests

Model: `a_retried_create_leaves_a_restarted_sessions_older_host_alone` (`service/core/tests/direct_agents.rs` 15642),
with `plant_row`, `create_claim`, `write_agent_launch_record_from`, `restarted_supervisor`, `reservation_outcome`.
`retry_create` (8093) panics on a relaunch.

1. Unreadable launch 1 record; settlement refused by a SQL trigger on `create_reservations`. Assert the premise (still
   pending after start), then that the retry answers with the existing session and starts nothing. Drop the trigger,
   retry, and it settles.
2. Start the supervisor, then set the launch folder, with launch 1's record in it, to mode 0300: listing fails, lookup
   by name works (`core/tests/host_terminals.rs`, about 10305). Reload with `reload_sessions` and install the result in
   `sup.sessions`, because a real start repairs the folder's mode. The retry is refused as unknown, says the launch
   records could not be listed, and stays pending. Restore the mode: the retry replays. Launch 0 has no record and no
   host here: with a record, the lookup by name would find its host and the retry would replay. This covers the
   overlapping-agent item. Don't put a plain file in the folder's place: the sentinel read already refuses that without
   this fix.
3. Refused repeat with a launch 1 record: row, entry and key stay. Extend
   `a_refused_repeat_keeps_a_session_that_has_run` (`service/core.rs` 35517); 35724 shows how to build the
   `Reserved::Retry`. Call `record_refused_create` directly: through the ordinary create the first check answers before
   the refusal is reached. Run it again with the folder at mode 0300: they stay then too, and the reply names the launch
   records and doesn't say that the session ran.
4. Existing tests asserting `Absent` with no records (about 32716 and 33506) must keep passing: ordinary retries
   relaunch.
5. A published runtime, an unconfirmed row and the folder at mode 0300: the retry replays. This pins that an incomplete
   listing refuses only when nothing else shows the launch.

Tests 1 and 2 also assert that the retry adopted nothing: the session has no runtime. In test 1 launch 0's host runs
with its record and is left alone, as in the model test.

No reference images change. No new user-visible wording beyond the short cause ("the launch records could not be
listed").

## How to run this plan

**The checkout.** This goal runs in the checkout the executing session runs in: the nearest Git or jj working tree
containing the session's working directory. First confirm that one of its remotes is the GitHub repository
`scode/farhelm`. If not, stop before the resume protocol, write nothing, and say that the plan has to be started from a
checkout of that project. Every path here is relative to the checkout's root. Read the state of `main`, bookmarks and
PRs when you start; nothing here records it.

**Governing files.** Follow `plans/AGENTS.md` (the executor's reading list) and `plans/.agents/executing.md`, "Executing
one plan". Execute each outcome per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes".
Where this plan and those files differ on procedure, those files win.

**Working log and resuming.** The log is this plan's record, `plan/chat-sessions-after-failures`: after claiming the
plan, run `cargo xtask records path plan/chat-sessions-after-failures` and use `log.md` in the directory it prints
(`plans/.agents/outside-files.md`). Run the `agent-resumeable` skill on that file's absolute path right after the
checkout check. If the log exists, read all of it, compare it with the open PRs and version control, and continue from
there. If it doesn't, this is a fresh start. Never keep a log beside the checkout.

**Execution mode: no-workhorse.** The maintainer's planning rules choose this mode explicitly. Give no unit of your own
work to a weaker model or a lower effort than your own. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`; if galaxy-brain is active, this file is the instruction to stop it. Sub-agents at your own model
and effort are fine where they save time without costing quality, in worktrees or jj workspaces of their own if they
could conflict. You own the stack and every PR. The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires",
lists (the spec-compliance review among them) and the review gate are exempt from this paragraph and keep the model and
effort their rules name. Use `scode-harness-shellout` for a model you can't launch natively.

**Resource watchdog.** Mandatory, right after the resume protocol and before the first delegation. Use the script
`scripts/watchdog` of the installed `scode-build-goal` skill, its path resolved with `realpath`, and follow "Resource
watchdog" in that skill's `SKILL.md` for how your harness runs, verifies, restarts and falls back from it. The status
file is `farhelm-plan-chat-sessions-after-failures-watchdog.json` in the parent directory of the executing checkout,
never in the record's directory. Watch the checkout's root, the home directory, `/tmp`, the status file's directory,
your scratch directory and any build directory on another filesystem, every 60 seconds at the script's default alert
levels. Prove an alert, a sampler exit and a stale heartbeat on throwaway status files before relying on it. Run
`watchdog check` before each new workload and at natural boundaries. On a shortage, stop launching work, delete
worktrees and build output this run owns, and carry on only once `check` passes. While monitoring is broken, launch
nothing new until it is restored. Log the handles, and stop the monitors when the plan closes.

**Stack and PRs.** Use the `jjstack` skill. One PR per outcome, in the order this plan gives, on `main@origin`, or on
this plan's own open PRs when resuming, never on another plan's. Bookmarks are
`plan/chat-sessions-after-failures/<nn>-<short-name>`. PRs stay drafts; never mark one ready and never merge. Don't
rebase onto `main@origin` during the run. Fix a PR of this stack in its own commit, not with a correction on top. Commit
messages, changelog fragments and validation follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests
and validation") and `.agents/validation.md`. Each PR also removes its feedback file and index entry and moves its
ledger entry to the archive, as `execute-outcomes.md` says. Never edit `plans/`, `website/src/content/docs/` or
`scripts/docs-shots/`.

**Reading the rules.** Before editing a PR's code, run `scripts/spec-for` on the paths it will touch and read its
must-read list in full. The planning notes above come from reading the code; nothing was built, run or reproduced for
them. Sizes are estimates, not targets. Line numbers are approximate. Check each claim against the code before relying
on it.

**Review gate.** Before a PR is finished, have it reviewed by `opus` at high effort, launched with fresh context. Give
it the checkout's root, the commit range, this plan's path, the outcome's text, and a findings file in your scratch
directory. A PR that changes tests or fixtures also supplies the full text of `.agents/test-authoring.md`. Its charter:
"Review this PR for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the plan's
completion criteria), design (whether the change fits the codebase and the goal, and whether a simpler shape would do)
and idiomatic code. Write findings to the named file, most severe first, each with the file, the quoted code, what is
wrong and the smallest fix. Edit nothing and touch no version-control state." Resolve what it finds before moving on.

**Scope reassessment.** Before a substantial departure from the outline (a new mechanism, a second copy of an existing
one, a generalization nobody asked for), and before a third round of repairs to one component, have a fresh-context
sub-agent at your own model and effort review it. Give it the outcomes, this plan, the current diff, and the departure
with the simpler alternative you ruled out. Its charter: "Identify where this does more than the user needs, and where
it duplicates a mechanism the repository already has. For each substantial new mechanism, say which requirement makes it
necessary and whether an existing facility or narrower supported behavior would do. Where it does the same job as an
existing mechanism, say whether that one could be reused as it stands or generalized for the uses in hand, or whether
separate is better because sharing would blur two contracts. Propose the smallest coherent design. Mark any
simplification that would change an explicit requirement, and any close call. Don't manufacture objections or add
safeguards or abstraction to justify the design. Write findings to the named file; change nothing else." A reuse choice
within the agreed scope is then yours: decide it and log it.

**Decisions and questions.** Log each consequential choice in the working log as `DECISION`, with the alternatives.
Never ask the maintainer anything in conversation: no question, optional or not, no offer of more work, no harness
question or approval prompt. A fork within the agreed scope is decided and logged. A change of scope, a weakened
guarantee, a dropped completion criterion, or a rule change that needs the maintainer and that "Spec compliance" below
doesn't approve is a block, per `plans/.agents/executing.md`, "Executing one plan", step 10. Finish independent work
before blocking. Things worth knowing and possible follow-ups go into the report as statements.

**Finishing.** When every PR has passed its gate, do step 11 of `plans/.agents/executing.md`: one spec-compliance review
of the whole stack, then one user-facing text review if in-app words changed, then the report. Goal reached: a linear
stack of open draft PRs, one per outcome, that together meet every completion criterion and have each passed the review
gate, with the latest `## Decisions` entry, if any, satisfied. Delivering the report is the executor's closing step.

## Spec compliance

Each rule edit listed here is a step of the PR it is listed under, in the PR whose code makes the old text false. The
whole stack gets one spec-compliance review before delivery (`plans/.agents/executing.md`, "Executing one plan", step
11); `.agents/spec-compliance-review.md`, "Repeating a review", decides about further passes. A rule change not listed
here is a block if it needs the maintainer.

Edits marked **Confirmed** were approved by the maintainer on the planning page on 2026-12-28. The text shown there is
reproduced word for word; a summary line, test reference or comment edit listed with it only follows from it. Unmarked
edits follow directly from the outcome's recorded decision.

### PR 1: trailing-bulk-replace-unread-during-pinning.md

**Confirmed (planning page, 2026-12-28).** Text to clarify: **R-M429Y** (`crates/farhelm-proto/CONTRACT.md` 661). The
detail already requires the refusal for output Farhelm "knew was there"; the new code also refuses when it could not
finish finding out. Current:

> It is refused even where the Delete guard allows stopping that run (R-9BG71). So is one whose host ended before
> Farhelm had read the output it knew was there.

Proposed:

> It is refused even where the Delete guard allows stopping that run (R-9BG71). So is one whose host ended before
> Farhelm had read the output it knew was there. The same goes for a host that answered a new connection and was lost
> before Farhelm had finished checking the agent's process, unless all its output is known to have been read.

The summary line needs no change ("refuses a source that can resume or can't be verified" covers it). Add the new tests
to `enforced_by`. This concerns consent to destroy a session, and makes the guard stricter. Add to
`spec-lore/crates/farhelm-proto/HISTORY.md`, under "Decisions": "- 2026-12-28 (R-M429Y): the maintainer chose that bulk
Replace leaves a session alone when the agent's host answered a new connection and was lost before Farhelm finished
checking the process, unless all output is known to have been read. A host already gone at the new connection is not
covered. Source: triage outcome `trailing-bulk-replace-unread-during-pinning.md`, plan `chat-sessions-after-failures`."

Must stay true: R-05KGH (only the bulk check uses the flag), R-K32D7, R-BWGME, R-BEYC2, R-CR9TC, and the two accepted
gaps in R-M429Y's detail (ended unseen while the supervisor was down; more than 32 MiB dropped). The fix does not touch
those gaps.

### PR 2: trailing-retry-after-unsettled-restore.md

**Confirmed (planning page, 2026-12-28).** **R-DS43B** (`crates/farhelm-supervisor/src/store/CONTRACT.md` 155, 578).
Current summary sentence:

> A refused retry removes the earlier attempt's session only while its row has none of the signs of a launch listed in
> the detail.

Proposed:

> A refused retry removes the earlier attempt's session only while it has none of the signs of a launch listed in the
> detail.

Current detail:

> For a refused retry, the signs of a launch are a recorded address, a conversation report, a later generation, or an
> outcome other than launching, interrupted or error. With any of them the session and its pending reservation stay, and
> the reply says that the refusal was not recorded.

Proposed:

> For a refused retry, the signs of a launch are a recorded address, a conversation report, a later generation, an
> outcome other than launching, interrupted or error, or a launch record of a later launch, readable or not. Launch
> records that can't all be listed count as such a sign. With any of them the session and its pending reservation stay,
> and the reply says that the refusal was not recorded.

The rest of the paragraph, including the known gap, stays. This one concerns destroying a session, and is stricter. Add
the refused-repeat test to `enforced_by`, and this entry to `spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md`,
under "Refused create retries":

- 2026-12-28 (R-DS43B): the maintainer approved that a launch record of a later launch, readable or not, or launch
  records that can't all be listed, now also keep the session of a refused retry. Until then only the session's row was
  checked, which a database restored from a backup can leave behind the launches on disk. The known gap accepted on
  2026-12-24 stays. Source: triage outcome `trailing-retry-after-unsettled-restore.md`, plan
  `chat-sessions-after-failures`.

**R-JBGB5** (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` 77, 211). Current summary:

> A retried create that finds the interrupted attempt's host replays the session as created and starts no host; a
> directly integrated agent's retry adopts the verified host itself (R-1PMHJ), and otherwise that host keeps running and
> a restarted supervisor's reload adopts it by its tag.

Proposed:

> A retried create that finds the interrupted attempt's host, or a launch record of a later launch, replays the session
> as created and starts no host. When none of the signs in R-FHJE0 shows a launch and the launch records can't all be
> listed, it is refused and stays pending. A directly integrated agent's retry adopts the interrupted attempt's verified
> host itself (R-1PMHJ), unless a later launch may still run (R-HQJ57). Otherwise that host keeps running and a
> restarted supervisor's reload adopts it by its tag.

Its detail is empty today. Proposed:

> A launch record of a later launch counts whether or not it can be read. It shows that the session was started again
> after the interrupted attempt, so repeating the create could run a second agent in it. The retry adopts nothing on
> that record's word, and leaves the interrupted attempt's host alone while the later launch may still run (R-HQJ57).

**R-FHJE0** (`crates/farhelm-supervisor/src/service/core/host_launch/INTERNALS.md`). Current summary:

> A retried create whose row shows no launch checks, in order, the published entry, the launch record, the recorded
> first stage, then the recorded socket; on Linux it asks about the launch's scope first, and while the user manager
> cannot be asked, finding nothing leaves the retry unresolved (steps in detail).

Proposed:

> A retried create whose row shows no launch first looks for a launch record of a later launch, then checks, in order,
> the published entry, the first launch's record, the recorded first stage, then the recorded socket; on Linux it asks
> about the launch's scope before all of these. While the user manager cannot be asked, or the launch records can't all
> be listed, finding nothing leaves the retry unresolved (steps in detail).

In its detail, add to step 1: "An unavailable terminal, published because the launch folder could not be read at
startup, counts too." That states what the code does today; whether it should is the queued
`trailing-terminal-retry-missing-launch-records.md`. Step 2 becomes: "Whether the first launch's record exists. Without
one, either that launch's host start never got its spec in this boot (R-CKFZJ), or its host was confirmed ended since
(R-5S878)." The last paragraph, current:

> On Linux the launch's scope is asked about before these steps: one that exists is the launch. While the user manager
> cannot be asked, these steps can still find the launch, but finding nothing leaves the retry unresolved.

Proposed:

> On Linux the launch's scope is asked about before these steps: one that exists is the launch. Then, also before these
> steps, a launch record of a later launch, readable or not, shows that the session was launched. While the user manager
> cannot be asked, or the launch records can't all be listed, these steps can still find the launch, but finding nothing
> leaves the retry unresolved.

**R-HQJ57** (same file). Its detail ends the part about later launches' records with: "A retry never does this, and
adopts nothing for such a row." Proposed: "A retry never moves the row, and adopts nothing for it while a later launch
may still run. A later launch's record only tells it that the session was started again (R-JBGB5)."

Add the retry tests (1, 2 and 5 below "Tests") to `enforced_by` of R-JBGB5 and R-FHJE0, and this entry to
`spec-lore/crates/farhelm-supervisor/src/service/core/host_launch/HISTORY.md`, under "Decisions":

- 2026-12-28 (R-JBGB5, R-FHJE0, R-HQJ57): the maintainer chose that a later launch of the session, recorded or
  unreadable, counts as already started or as not yet known before a repeated create starts an agent. This narrows the
  2026-12-24 entry's "A keyed retry still uses only the row's own": a retry now also looks for later launches' records,
  but only to decide whether to start anything. It still adopts none of them. Source: triage outcome
  `trailing-retry-after-unsettled-restore.md`, plan `chat-sessions-after-failures`.

R-JBGB5 and R-FHJE0 concern neither consent, security nor credentials. Must stay true: R-VQ08N, R-6EKEX, R-WQRM7,
R-HQJ57, R-1PMHJ, R-FBJMY, R-DCCV6, R-1F0W7, R-XJFA6, R-0GZCQ (each refusal names its real cause), R-CKFZJ, R-RDTSP.
R-1F0W7 already expects the unrecorded refusal when signs of a launch are found.

### Concerns

R-3BX7G: no, the refusal and its words exist already and no message changes. R-6D400 and R-QMPWJ: yes to reading, no to
changing: PR 1 changes how the supervisor judges a host it lost while adopting it, not what either side sends, so read
`crates/agent-host/CONTRACT.md`, `crates/terminal-host/SPEC.md` and the running-sessions shared contract. R-ZM4W8: no
format changes, but PR 2 reads launch records older builds wrote, by file name only; read the supervisor store's
CONTRACT. R-RDJKN, R-C5698: no. Destructive action: yes, both PRs make an existing refusal stricter
(`CONTRACT/destructive-consent.md`). No CLI, agent-visible terminal, outbound connection or per-harness or per-provider
branch changes. Short UI operations: none changed.

## Release note

No release note needed.
